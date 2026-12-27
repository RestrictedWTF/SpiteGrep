use catalog::Mapping;
use engine::{Backend, Query, Strategy};
use std::{
    env, fs, io,
    io::{BufRead, BufReader, Read, Write},
    path::{Component, Path, PathBuf},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[cfg(feature = "phases")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcessorNumber() -> u32;
}

struct Fixture {
    path: PathBuf,
    original: Vec<u8>,
    other: Vec<u8>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::write(&self.path, &self.original).expect("restore fixture");
    }
}

fn answer(file: &Path, prefix: &[u8]) -> io::Result<Vec<u8>> {
    let raw = fs::read(file)?;
    let mut rows = raw
        .split_inclusive(|&c| c == 10)
        .map(|r| {
            let row = r.strip_prefix(prefix).expect("prefix");
            let i = memchr::memchr(b':', row).unwrap();
            (&row[..i], row)
        })
        .collect::<Vec<_>>();
    rows.sort_by_key(|pair| pair.0);
    Ok(rows
        .into_iter()
        .flat_map(|(_, line)| line.iter().copied())
        .collect())
}

struct Remote {
    name: String,
    child: Child,
    channel: Option<ipc::Channel>,
    lines: [ipc::Lines; 3],
    traffic: [usize; 3],
    window: bool,
    owned: Option<ipc::CompletedWindow>,
    #[cfg(feature = "phases")]
    timing: [u64; 3],
}

impl Remote {
    fn start(dir: &Path, mode: &str) -> io::Result<Self> {
        let name = format!("sg32-{}", std::process::id());
        let host = env::current_exe()?
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("catalog.exe");
        let child = Command::new(host)
            .arg("serve")
            .arg(dir.join("index.sgx"))
            .arg(dir.join("index.sgp"))
            .arg(dir.join("src"))
            .arg(&name)
            .args(
                (mode != "strict").then_some(if matches!(mode, "signal" | "prime") {
                    mode
                } else {
                    "retain"
                }),
            )
            .stdout(Stdio::piped())
            .spawn()?;
        let mut remote = Self {
            name,
            child,
            channel: None,
            lines: Default::default(),
            traffic: [0; 3],
            window: matches!(mode, "window" | "signal" | "prime"),
            owned: None,
            #[cfg(feature = "phases")]
            timing: [0; 3],
        };
        let mut buf = String::new();
        BufReader::new(remote.child.stdout.take().unwrap()).read_line(&mut buf)?;
        assert_eq!(buf, "ready\n");
        remote.channel = Some(
            if matches!(mode, "overlap" | "window" | "signal" | "prime" | "strict") {
                ipc::Channel::overlap(&remote.name)?
            } else if mode == "adaptive" {
                ipc::Channel::adaptive(&remote.name)?
            } else {
                ipc::Channel::burst(&remote.name)?
            },
        );
        Ok(remote)
    }
    fn search(
        &mut self,
        q: usize,
        queries: &[(String, Query)],
        out: &mut Vec<u8>,
    ) -> io::Result<u64> {
        if self.window {
            let storage = self
                .owned
                .take()
                .map_or_else(|| std::mem::take(out), ipc::CompletedWindow::recycle);
            let stage = self.channel.as_mut().unwrap().stage_window(
                &queries[q].0,
                &mut self.lines[q],
                storage,
            )?;
            #[cfg(feature = "phases")]
            {
                self.timing[0] += 1;
                self.timing[1] = catalog::timeline::now();
                self.timing[2] = catalog::timeline::cycles();
            }
            let n = stage.matches();
            let done = stage.finish();
            self.traffic = [self.lines[q].transferred(), done.staged, done.retained];
            self.owned = Some(done);
            return Ok(n);
        }
        let stage = self.channel.as_mut().unwrap().stage_copy(
            &queries[q].0,
            &mut self.lines[q],
            std::mem::take(out),
        )?;
        #[cfg(feature = "phases")]
        {
            self.timing[0] += 1;
            self.timing[1] = catalog::timeline::now();
            self.timing[2] = catalog::timeline::cycles();
        }
        let n = stage.matches();
        let done = stage.finish();
        self.traffic = [self.lines[q].transferred(), done.staged, done.retained];
        *out = done.bytes;
        Ok(n)
    }
    fn finish(mut self) -> io::Result<()> {
        self.channel.take();
        ipc::request(&self.name, "stop", io::sink())?;
        assert!(self.child.wait()?.success());
        Ok(())
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

struct Pipe {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    header: String,
    frames: Vec<Vec<u8>>,
}

impl Pipe {
    fn start(dir: &Path, queries: &[(String, Query)]) -> io::Result<Self> {
        let host = env::current_exe()?
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("catalog.exe");
        let mut child = Command::new(host)
            .arg("watch-session")
            .arg(dir.join("index.sgx"))
            .arg(dir.join("index.sgp"))
            .arg(dir.join("src"))
            .arg("retain")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let mut host = Self {
            input: child.stdin.take().unwrap(),
            output: BufReader::new(child.stdout.take().unwrap()),
            child,
            header: String::new(),
            frames: vec![],
        };
        assert_eq!(host.line()?, "ready\n");
        for (i, (p, _)) in queries.iter().enumerate() {
            host.input.write_all(format!("track\t{p}\n").as_bytes())?;
            assert_eq!(host.line()?, format!("tracked\t{i}\n"));
            host.frames.push(format!("lines\t{p}\n").into_bytes());
        }
        Ok(host)
    }

    fn line(&mut self) -> io::Result<&str> {
        self.header.clear();
        self.output.read_line(&mut self.header)?;
        Ok(&self.header)
    }

    fn search(&mut self, q: usize, out: &mut Vec<u8>) -> io::Result<u64> {
        self.input.write_all(&self.frames[q])?;
        let (hits, size) = self.line()?.trim_end().split_once('\t').expect("reply");
        let n = hits.parse().unwrap();
        out.resize(size.parse().unwrap(), 0);
        self.output.read_exact(out)?;
        Ok(n)
    }

    fn finish(mut self) -> io::Result<()> {
        self.input.write_all(b"quit\n")?;
        assert!(self.child.wait()?.success());
        Ok(())
    }
}

fn result<'a>(remote: &'a Option<Remote>, out: &'a [u8]) -> &'a [u8] {
    remote
        .as_ref()
        .and_then(|client| client.owned.as_ref())
        .map_or(out, ipc::CompletedWindow::bytes)
}

fn main() -> io::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let tree = args[1].as_str();
    assert!(matches!(tree, "python" | "cpython" | "blood"));
    let arm = args[2].as_str();
    assert!(matches!(
        arm,
        "tracked"
            | "direct"
            | "retained"
            | "pipe"
            | "stream"
            | "shared"
            | "adaptive"
            | "overlap"
            | "window"
            | "signal"
            | "prime"
            | "strict"
    ));
    #[cfg(feature = "phases")]
    let mixed = args[3] == "mixed";
    #[cfg(feature = "phases")]
    let pause = if mixed {
        0
    } else {
        args[3].parse::<u64>().unwrap()
    };
    #[cfg(not(feature = "phases"))]
    let pause = args[3].parse::<u64>().unwrap();
    let limit = args
        .get(4)
        .map(|v| v.parse::<i32>().unwrap())
        .unwrap_or(120);
    assert!((12..=120).contains(&limit) && limit % 12 == 0);
    let schedule = fs::read_to_string("docs/research/b21/burst/edits.csv")?;
    let dir = Path::new("target/b32").join(tree);
    let root = dir.join("src");
    let oracle = Path::new("target/b10").join(format!("{tree}-oracle"));
    let base = Path::new("target/b10").join(tree);
    let mut sources = vec![];
    for (i, path) in fs::read_to_string(oracle.join("paths"))?
        .lines()
        .enumerate()
    {
        assert!(
            Path::new(path)
                .components()
                .all(|x| matches!(x, Component::Normal(_)))
        );
        let original = fs::read(base.join(path))?;
        let other = fs::read(oracle.join(format!("file{i}")))?;
        assert_eq!(fs::read(root.join(path))?, original);
        assert!(original.len() == other.len() && original != other);
        sources.push(Fixture {
            path: root.join(path),
            original,
            other,
        });
    }
    assert_eq!(sources.len(), 4);
    let prefix = format!("target\\b10\\{tree}\\");
    let mut answers = vec![];
    let mut queries = vec![];
    for (i, p) in fs::read_to_string(oracle.join("patterns"))?
        .lines()
        .take(3)
        .enumerate()
    {
        let mut states = vec![];
        for mask in 0..16 {
            let out = answer(&oracle.join(format!("{i}-{mask}")), prefix.as_bytes())?;
            states.push((memchr::memchr_iter(10, &out).count() as u64, out));
        }
        answers.push(states);
        queries.push((
            p.to_string(),
            Query::new(p, Backend::default(), Strategy::Auto).unwrap(),
        ));
    }
    let a;
    let b;
    let mut pipe = None;
    let mut engine = None;
    let mut remote = None;
    if matches!(
        arm,
        "shared" | "adaptive" | "overlap" | "window" | "signal" | "prime" | "strict"
    ) {
        remote = Some(Remote::start(&dir, arm)?);
    } else if arm == "pipe" {
        pipe = Some(Pipe::start(&dir, &queries)?);
    } else {
        a = Mapping::open(&dir.join("index.sgx"))?;
        b = Mapping::open(&dir.join("index.sgp"))?;
        let index = a.validate()?;
        let words = b.postings(&index)?;
        let mut live = words.watch(&root)?;
        live.retain_handles(matches!(arm, "retained" | "stream"));
        live.stream_copies(arm == "stream");
        assert_eq!(live.unindexed(), 0);
        engine = Some(live);
    }
    let mut out = Vec::new();
    for (i, (p, q)) in queries.iter().enumerate() {
        let n = if let Some(live) = &mut engine {
            if arm != "direct" {
                assert_eq!(live.track(p)?, i);
            }
            live.lines_into(q, &mut out)?
        } else if let Some(client) = &mut remote {
            client.search(i, &queries, &mut out)?
        } else {
            pipe.as_mut().unwrap().search(i, &mut out)?
        };
        assert_eq!(n, answers[i][0].0);
        assert!(
            result(&remote, &out) == answers[i][0].1,
            "initial {tree} {i}"
        );
    }
    #[cfg(feature = "phases")]
    assert!(pipe.is_none());
    #[cfg(feature = "phases")]
    let profile = remote
        .as_ref()
        .map(|_| catalog::timeline::Profile::start())
        .transpose()?;
    let mut state = 0;
    let mut bytes = Vec::new();
    write!(
        bytes,
        "tree,arm,case,seed,round,query,edit,mask,input,hits,bytes,idle_ns,watch_ns,full_ns"
    )?;
    #[cfg(not(feature = "phases"))]
    write!(bytes, ",write_close_ns,transaction_ns")?;
    #[cfg(feature = "phases")]
    if remote.is_some() {
        write!(
            bytes,
            ",serial,saving,closed,applied,finished,client_start,client_end,submit,swapped,sleeping,sent,stage_end,observed,client_waited,client_cycles,finish_cycles,client_switches,cached,requested_ms"
        )?;
    } else {
        write!(
            bytes,
            ",save_ns,drain_ns,read_ns,transfer_ns,copy_ns,cpu_before,cpu_after"
        )?;
    }
    if remote.is_some() {
        write!(bytes, ",payload,staged,kept")?;
    }
    writeln!(bytes)?;
    for row in schedule.lines().skip(1) {
        let mut parts = row.split(',');
        if parts.next() != Some(tree) {
            continue;
        }
        let fields = row.split(',').take(10).collect::<Vec<_>>();
        let case = fields[2];
        let seed = fields[3];
        let round = fields[4].parse::<i32>().unwrap();
        if round >= limit {
            continue;
        }
        let q = fields[5].parse::<usize>().unwrap();
        let edit = fields[6].parse::<usize>().unwrap();
        let mask = fields[7].parse::<usize>().unwrap();
        let which = edit.trailing_zeros() as usize;
        assert_eq!(state ^ edit, mask);
        state = mask;
        let src = &sources[which];
        let mut changed;
        let data = if state & edit == 0 {
            &src.original
        } else if case == "resize" {
            changed = src.other.clone();
            changed.extend_from_slice(&[10; 4][..=which]);
            &changed
        } else {
            &src.other
        };
        assert_eq!(data.len(), fields[8].parse::<usize>().unwrap());
        let before = engine.as_ref().map_or(0, |live| live.revision());
        out.clear();
        #[cfg(feature = "phases")]
        let pause = if mixed {
            let cycle = [0, 2, 0, 8, 0, 32, 0, 64, 0, 250, 0, 0];
            cycle[(round + 12) as usize % cycle.len()]
        } else {
            pause
        };
        let sleep = Instant::now();
        if pause != 0 {
            thread::sleep(Duration::from_millis(pause));
        }
        let idle = sleep.elapsed().as_nanos();
        if pause != 0
            && let Some(client) = &remote
        {
            assert!(client.channel.as_ref().unwrap().server_sleeping());
        }
        #[cfg(feature = "phases")]
        let cpu = unsafe { GetCurrentProcessorNumber() };
        let saving = Instant::now();
        #[cfg(feature = "phases")]
        let began = catalog::timeline::now();
        fs::write(&src.path, data)?;
        let start = Instant::now();
        #[cfg(feature = "phases")]
        let closed = catalog::timeline::now();
        #[cfg(feature = "phases")]
        let initial = profile.as_ref().map(|p| p.snapshot()).transpose()?;
        let (count, watch, refresh) = if let Some(live) = &mut engine {
            let mut batch = live.batch()?;
            let watch = start.elapsed().as_nanos();
            let count = if arm != "direct" {
                batch.tracked(q, Some(&mut out))?
            } else {
                batch.lines_into(&queries[q].1, &mut out)?
            };
            (count, Some(watch), batch.refresh)
        } else if let Some(client) = &mut remote {
            (
                client.search(q, &queries, &mut out)?,
                None,
                Default::default(),
            )
        } else {
            (
                pipe.as_mut().unwrap().search(q, &mut out)?,
                None,
                Default::default(),
            )
        };
        let end = Instant::now();
        let full = end.duration_since(start).as_nanos();
        #[cfg(feature = "phases")]
        let after = unsafe { GetCurrentProcessorNumber() };
        #[cfg(feature = "phases")]
        let endpoint = remote.as_ref().map(|r| {
            (
                r.timing,
                catalog::timeline::now(),
                ipc::timing::submission(),
                #[cfg(feature = "experimental-staging")]
                r.channel.as_ref().unwrap().window_cached(),
                #[cfg(not(feature = "experimental-staging"))]
                false,
            )
        });
        #[cfg(feature = "phases")]
        let last = profile.as_ref().map(|p| p.snapshot()).transpose()?;
        if let Some(live) = &engine {
            assert!(
                live.revision() > before && !refresh.rescanned,
                "missed {row}"
            );
        }
        let watch = watch.map(|v| v.to_string()).unwrap_or_default();
        let expected = &answers[q][mask];
        assert!(
            count == expected.0 && result(&remote, &out) == expected.1,
            "mismatch {row}"
        );
        let reply_bytes = result(&remote, &out).len();
        let traffic = remote.as_ref().map(|client| client.traffic);
        if round == limit - 1 {
            for src in &sources {
                fs::write(&src.path, &src.original)?;
            }
            if let Some(live) = &mut engine {
                live.refresh()?;
                assert_eq!(live.unindexed(), 0);
            } else {
                for (i, expected) in answers.iter().enumerate() {
                    let n = if let Some(client) = &mut remote {
                        client.search(i, &queries, &mut out)?
                    } else {
                        pipe.as_mut().unwrap().search(i, &mut out)?
                    };
                    assert!(n == expected[0].0 && result(&remote, &out) == expected[0].1);
                }
            }
            state = 0;
        }
        write!(
            bytes,
            "{tree},{arm},{case},{seed},{round},{q},{edit},{mask},{},{count},{},{idle},{watch},{full}",
            data.len(),
            reply_bytes
        )?;
        #[cfg(not(feature = "phases"))]
        write!(
            bytes,
            ",{},{}",
            start.duration_since(saving).as_nanos(),
            end.duration_since(saving).as_nanos()
        )?;
        #[cfg(feature = "phases")]
        if let Some(([serial, applied, staged_cycles], finished, push, cached)) = endpoint {
            let initial = initial.unwrap();
            let last = last.unwrap();
            write!(
                bytes,
                ",{serial},{began},{closed},{applied},{finished},{cpu},{after},{},{},{},{},{},{},{},{},{},{},{},{pause}",
                push.begin,
                push.end,
                u8::from(push.sleeping),
                push.sent,
                push.prepared,
                push.observed,
                u8::from(push.parked),
                last.cycles - initial.cycles,
                last.cycles - staged_cycles,
                last.switches.wrapping_sub(initial.switches),
                u8::from(cached)
            )?;
        } else {
            write!(
                bytes,
                ",{},{},{},{},{},{cpu},{after}",
                start.duration_since(saving).as_nanos(),
                refresh.drain_ns,
                refresh.read_ns,
                refresh.transfer_ns,
                refresh.copy_ns
            )?;
        }
        if let Some([payload, staged, kept]) = traffic {
            writeln!(bytes, ",{payload},{staged},{kept}")?;
        } else {
            writeln!(bytes)?;
        }
    }
    assert_eq!(state, 0);
    if let Some(host) = remote {
        host.finish()?;
    }
    if let Some(host) = pipe {
        host.finish()?;
    }
    io::stdout().write_all(&bytes)
}
