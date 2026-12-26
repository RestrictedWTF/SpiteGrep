use super::{Lab, now, search::header};
use std::{
    fs,
    io::{self, BufReader},
    path::{Component, PathBuf},
    process::{Command, Stdio},
};

struct Edit {
    relative: String,
    path: PathBuf,
    contents: [Vec<u8>; 2],
}

struct Answer {
    bytes: Vec<u8>,
    total: u64,
}

struct Work {
    commands: Vec<String>,
    answers: Vec<Vec<Answer>>,
    edits: Vec<Edit>,
}

fn require(valid: bool) -> io::Result<()> {
    if valid {
        Ok(())
    } else {
        Err(io::Error::other("delivery fixture or reply mismatch"))
    }
}

impl Work {
    fn load(tree: &str, width: usize) -> io::Result<Self> {
        require(matches!(tree, "python" | "cpython" | "blood"))?;
        let root = PathBuf::from("target/b10");
        let oracle = root.join(format!("{tree}-oracle"));
        let mut edits = vec![];
        for (i, p) in fs::read_to_string(oracle.join("paths"))?
            .lines()
            .enumerate()
        {
            let relative = std::path::Path::new(p);
            require(
                relative
                    .components()
                    .all(|c| matches!(c, Component::Normal(_))),
            )?;
            let path = root.join(tree).join(relative);
            let original = fs::read(&path)?;
            let modified = fs::read(oracle.join(format!("file{i}")))?;
            require(original != modified && original.len() == modified.len())?;
            edits.push(Edit {
                relative: p.to_owned(),
                path,
                contents: [original, modified],
            });
        }
        let mut commands = vec![];
        let mut answers = vec![];
        for (i, pattern) in fs::read_to_string(oracle.join("patterns"))?
            .lines()
            .take(width)
            .enumerate()
        {
            commands.push(format!("auto\tlines\t{pattern}"));
            let mut states = vec![];
            for mask in 0..16 {
                let bytes = fs::read(oracle.join(format!("{i}-{mask}")))?;
                let total = bytes.iter().filter(|&&b| b == 10).count() as u64;
                states.push(Answer { bytes, total });
            }
            answers.push(states);
        }
        require(commands.len() == width && edits.len() == 4)?;
        Ok(Self {
            commands,
            answers,
            edits,
        })
    }

    fn write(&self, bits: usize, state: usize) -> io::Result<usize> {
        let mut size = 0;
        for (i, edit) in self.edits.iter().enumerate() {
            if bits & (1 << i) != 0 {
                let bytes = &edit.contents[(state >> i) & 1];
                fs::write(&edit.path, bytes)?;
                size += bytes.len();
            }
        }
        Ok(size)
    }
}

struct Client<'a> {
    name: &'a str,
    channel: Option<ipc::Channel>,
    embedded: Option<spitegrep::Searcher>,
    updates: Option<std::collections::HashMap<String, ipc::Lines>>,
    contiguous: bool,
    transferred: usize,
    overlap: bool,
    adaptive: bool,
    work: (usize, usize, u32, u32),
    mapped: bool,
    split: bool,
    output: Vec<u8>,
}

impl Client<'_> {
    fn check(&mut self, query: &str, answer: &Answer, start: i64) -> io::Result<(i64, i64)> {
        self.output.clear();
        let (ready, owned) = if let Some(updates) = &mut self.updates {
            let pattern = query.strip_prefix("auto\tlines\t").unwrap();
            let dest = updates.entry(pattern.to_owned()).or_insert_with(|| {
                if self.contiguous {
                    ipc::Lines::contiguous()
                } else if self.adaptive {
                    ipc::Lines::adaptive()
                } else {
                    ipc::Lines::default()
                }
            });
            let channel = self.channel.as_mut().unwrap();
            let (n, ready, owned) = if self.overlap {
                let copy = channel.stage_copy(pattern, dest, std::mem::take(&mut self.output))?;
                let ready = now();
                let cpu = unsafe { super::GetCurrentProcessorNumber() };
                let n = copy.matches();
                let result = copy.finish();
                self.output = result.bytes;
                let owned = now();
                self.work = (result.staged, result.retained, cpu, unsafe {
                    super::GetCurrentProcessorNumber()
                });
                (n, ready, owned)
            } else {
                let n = if self.contiguous {
                    channel.update_lines(pattern, dest)?
                } else {
                    channel.update_for_copy(pattern, dest, &mut self.output)?
                };
                let ready = now();
                dest.copy_into(&mut self.output);
                (n, ready, now())
            };
            self.transferred = dest.transferred();
            require(n == answer.total && dest.len() == answer.bytes.len())?;
            if self.contiguous {
                require(dest.as_bytes() == Some(answer.bytes.as_slice()))?;
            }
            let mut rest = answer.bytes.as_slice();
            for part in dest.slices() {
                rest = rest
                    .strip_prefix(part)
                    .ok_or_else(|| io::Error::other("incorrect owned lines"))?;
            }
            require(rest.is_empty())?;
            (ready, owned)
        } else if let Some(search) = &mut self.embedded {
            let n = search.lines_into(
                query.strip_prefix("auto\tlines\t").unwrap(),
                &mut self.output,
            )?;
            let owned = now();
            require(n == answer.total)?;
            (owned, owned)
        } else if let Some(channel) = &mut self.channel {
            let response = channel.request_parts(query)?;
            let ready = now();
            if response.mapped {
                if self.split {
                    response.copy_into(&mut self.output);
                } else {
                    self.output.extend_from_slice(response.slices[0]);
                }
            }
            let owned = if response.mapped { now() } else { ready };
            require(
                response.mapped == self.mapped
                    && response.matches == answer.total
                    && answer.bytes.split_at_checked(response.slices[0].len())
                        == Some((response.slices[0], response.slices[1])),
            )?;
            (ready, owned)
        } else {
            let n = ipc::request(self.name, query, &mut self.output)?;
            let ready = now();
            require(n == answer.total)?;
            (ready, ready)
        };
        if self.mapped || self.channel.is_none() {
            require(self.output == answer.bytes)?;
        }
        Ok((ready - start, owned - start))
    }
}

fn schedule(lab: &mut Lab, case: &str) -> Vec<(usize, usize)> {
    let mut jobs = vec![];
    match case {
        "hot" => {
            for q in 0..3 {
                jobs.extend([(q, 1); 4]);
            }
        }
        "mixed" | "resize" => {
            for q in 0..3 {
                for i in 0..4 {
                    jobs.push((q, 1 << i));
                }
            }
        }
        "batch" => {
            for q in 0..3 {
                for bits in [3, 6, 12, 9] {
                    jobs.push((q, bits));
                }
            }
        }
        _ => {
            let mut queries = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
            lab.shuffle(&mut queries);
            for (i, q) in queries.into_iter().enumerate() {
                jobs.push((q, 1 << (i % 4)));
            }
            return jobs;
        }
    }
    lab.shuffle(&mut jobs);
    jobs
}

fn difference(old: &[u8], new: &[u8]) -> Vec<ipc::Edit> {
    let common = old.len().min(new.len());
    let mut edits = vec![];
    for (i, (a, b)) in old[..common]
        .chunks(1024)
        .zip(new[..common].chunks(1024))
        .enumerate()
    {
        if a == b {
            continue;
        }
        let first = a.iter().zip(b).position(|(x, y)| x != y).unwrap();
        let end = a.iter().zip(b).rposition(|(x, y)| x != y).unwrap() + 1;
        edits.push(ipc::Edit {
            offset: i * 1024 + first,
            remove: end - first,
            insert: b[first..end].to_vec(),
        });
    }
    if old.len() != new.len() {
        edits.push(ipc::Edit {
            offset: common,
            remove: old.len() - common,
            insert: new[common..].to_vec(),
        });
    }
    edits
}

pub(super) fn run(lab: &mut Lab, exe: &str, tree: &str, arm: &str, case: &str) -> io::Result<()> {
    require(
        matches!(
            arm,
            "b9" | "pipe"
                | "stream"
                | "shared"
                | "mailbox"
                | "idle"
                | "idle-shared"
                | "park"
                | "adaptive"
                | "idle-adaptive"
                | "idle-park"
                | "idle-local"
                | "idle-split-burst"
                | "idle-split-pages"
                | "idle-split-flat"
                | "idle-split-retain"
                | "idle-split-eager"
                | "idle-split"
                | "idle-split-disk"
                | "idle-split-editor"
                | "idle-editor"
                | "idle-diff"
                | "page"
                | "indexed"
                | "trigram"
        ) && matches!(
            case,
            "hot" | "mixed" | "batch" | "cold" | "churn" | "wide" | "resize"
        ),
    )?;
    require(
        lab.cpu != 0
            || matches!(
                arm,
                "idle-split-burst" | "idle-split-pages" | "idle-split-flat"
            ),
    )?;
    let rotating = matches!(case, "cold" | "churn" | "wide");
    let mut work = Work::load(tree, if rotating { 12 } else { 3 })?;
    if case == "resize" {
        for (i, edit) in work.edits.iter_mut().enumerate() {
            edit.contents[1].extend_from_slice(&[b'\n'; 4][..=i]);
        }
    }
    let split = arm.starts_with("idle-split");
    let editor = matches!(arm, "idle-editor" | "idle-diff" | "idle-split-editor");
    if editor {
        require(matches!(case, "hot" | "mixed" | "resize"))?;
        for query in &mut work.commands {
            *query = query.strip_prefix("auto\t").unwrap().to_string();
        }
    }
    if arm == "idle-local" {
        require(matches!(case, "hot" | "mixed" | "resize"))?;
        let mut options = spitegrep::Options::default();
        options.retain_handles = true;
        options.workers = lab.cpu.count_ones() as usize;
        let start = now();
        let state = spitegrep::Searcher::with_options(format!(r"target\b10\{tree}"), options)?;
        let setup = lab.ns(now() - start);
        let mut client = Client {
            name: "",
            channel: None,
            embedded: Some(state),
            updates: None,
            contiguous: false,
            transferred: 0,
            overlap: false,
            adaptive: false,
            work: Default::default(),
            mapped: false,
            split: false,
            output: Vec::with_capacity(4 * 1024 * 1024),
        };
        let result = exercise(lab, &work, &mut client, (tree, arm, case), lab.seed, setup);
        drop(client);
        work.write(15, 0)?;
        return result;
    }
    let name = format!("b10-{}", std::process::id());
    let mut cmd = Command::new(exe);
    cmd.arg(format!("--serve={name}"))
        .arg(format!("-j{}", lab.cpu.count_ones().max(1)))
        .arg("--cache-lines")
        .stdin(Stdio::null());
    if editor {
        cmd.arg("--editor");
    }
    match arm {
        "idle-split-retain" => {
            cmd.arg("--retain");
        }
        "idle-split-eager" | "idle-split-burst" | "idle-split-pages" | "idle-split-flat" => {
            cmd.arg("--eager");
        }
        "idle-split" => {
            cmd.args(["--eager", "--boost"]);
        }
        _ => {}
    }
    if arm == "indexed" {
        cmd.arg("--trigram-index");
    }
    if arm == "trigram" {
        cmd.arg("--strategy=trigram");
    }
    if case == "wide" {
        cmd.arg("--cache-queries=16");
    }
    cmd.arg(format!(r"target\b10\{tree}"));
    let (launch, mut child) = lab.spawn(&mut cmd)?;
    let seed = lab.seed;
    let result = (|| -> io::Result<()> {
        require(header(&mut BufReader::new(child.stdout.take().unwrap()))? == "ready\n")?;
        let start = now();
        if std::env::var_os("SPITE_REPORT_LOAD").is_some() {
            eprintln!("{}", lab.ns(start - launch));
        }
        let mapped = split
            || editor
            || matches!(
                arm,
                "park"
                    | "adaptive"
                    | "idle-adaptive"
                    | "idle-park"
                    | "idle-shared"
                    | "idle"
                    | "mailbox"
                    | "shared"
                    | "page"
                    | "indexed"
                    | "trigram"
            );
        let channel = if arm == "idle-split-burst" {
            Some(ipc::Channel::burst(&name)?)
        } else if split {
            Some(ipc::Channel::segmented(&name)?)
        } else if matches!(arm, "adaptive" | "idle-adaptive") {
            Some(ipc::Channel::adaptive(&name)?)
        } else if editor || matches!(arm, "park" | "idle-park") {
            Some(ipc::Channel::parked(&name)?)
        } else if matches!(arm, "idle" | "mailbox") {
            Some(ipc::Channel::mailbox(&name)?)
        } else if mapped || arm == "stream" {
            Some(ipc::Channel::connect(&name, mapped)?)
        } else {
            None
        };
        let setup = if channel.is_some() {
            lab.ns(now() - start)
        } else {
            0
        };
        let mut client = Client {
            embedded: None,
            updates: matches!(
                arm,
                "idle-split-burst" | "idle-split-pages" | "idle-split-flat"
            )
            .then(Default::default),
            contiguous: !matches!(arm, "idle-split-burst" | "idle-split-pages"),
            transferred: 0,
            adaptive: arm == "idle-split-burst"
                && std::env::var("SPITE_OVERLAP").as_deref() == Ok("adaptive"),
            overlap: arm == "idle-split-burst" && std::env::var_os("SPITE_OVERLAP").is_some(),
            work: Default::default(),
            split,
            name: &name,
            channel,
            mapped,
            output: Vec::with_capacity(4 * 1024 * 1024),
        };
        exercise(lab, &work, &mut client, (tree, arm, case), seed, setup)?;
        drop(client);
        ipc::request(&name, "stop", io::sink())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = child.kill();
    }
    let output = child.wait_with_output();
    work.write(15, 0)?;
    let output = output?;
    if !output.stderr.is_empty() {
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
    }
    result?;
    require(output.stderr.is_empty() && output.status.success())
}

fn exercise(
    lab: &mut Lab,
    work: &Work,
    client: &mut Client<'_>,
    (tree, arm, case): (&str, &str, &str),
    seed: u64,
    setup: i64,
) -> io::Result<()> {
    let editor = matches!(arm, "idle-editor" | "idle-diff" | "idle-split-editor");
    let rotating = matches!(case, "cold" | "churn" | "wide");
    let rearm = std::env::var_os("SPITE_REARM").is_some();
    let sweep = std::env::var_os("SPITE_IDLE_SWEEP").is_some();
    let single = std::env::var_os("SPITE_NO_REPEAT").is_some();
    let delay_all = std::env::var_os("SPITE_IDLE_ALL").is_some();
    let delay = std::env::var("SPITE_LARGE_IDLE_MS")
        .map_or(Ok(2u64), |v| v.parse().map_err(io::Error::other))?;
    require((1..=60000).contains(&delay))?;
    let deltas = if editor && arm != "idle-diff" {
        work.edits
            .iter()
            .map(|e| {
                [
                    difference(&e.contents[1], &e.contents[0]),
                    difference(&e.contents[0], &e.contents[1]),
                ]
            })
            .collect::<Vec<_>>()
    } else {
        vec![]
    };

    let mut jobs = schedule(lab, case);
    let mut state = 0;
    let profile = std::env::var_os("SPITE_PHASES").is_some();
    let observe = std::env::var_os("SPITE_OBSERVE_PARK").is_some();
    require(!rearm || (single && client.embedded.is_some()))?;
    let cpus = if lab.cpu == 0 {
        super::unrestricted(unsafe { super::GetCurrentProcess() })
    } else {
        0
    };
    let placement = if cpus != 0 {
        ",allowed,cpu_before,cpu_after"
    } else {
        ""
    };
    let traffic = if client.updates.is_some() {
        ",payload_bytes"
    } else {
        ""
    };
    let maintenance = if rearm { ",rearm_ns" } else { "" };
    let fields = if observe { ",pause_ns,sleeping" } else { "" };
    let staging = if client.overlap {
        ",staged,retained,cpu_ready,cpu_owned"
    } else {
        ""
    };
    let suffix = if profile { ",close_qpc,frequency" } else { "" };
    println!(
        "tree,arm,case,seed,round,query,edit,mask,input_bytes,matches,bytes,setup_ns,write_ns,ready_ns,owned_ns,repeat_ns{suffix}{fields}{maintenance}{traffic}{placement}{staging}"
    );
    for round in -12..lab.rounds {
        let pos = round.rem_euclid(12) as usize;
        if round >= 0 && pos == 0 {
            if rotating {
                for (_, bits) in &mut jobs {
                    *bits = (*bits << 1) % 15;
                }
            } else {
                lab.shuffle(&mut jobs);
            }
        }
        let (q, bits) = jobs[pos];
        let bits = if case == "cold" { 0 } else { bits };
        state ^= bits;
        let query = &work.commands[q];
        let answer = &work.answers[q][state];
        let pause = if observe { now() } else { 0 };
        if arm.starts_with("idle") {
            std::thread::sleep(std::time::Duration::from_millis(
                if (delay_all || q == 0) && round >= 0 && !sweep {
                    delay
                } else if sweep && q == 0 && round >= 0 {
                    match (round / 12) % 10 {
                        9 => 250,
                        i if i % 2 == 1 => 50,
                        _ => 10,
                    }
                } else {
                    2
                },
            ));
        }
        let sleeping = observe
            && client
                .channel
                .as_ref()
                .is_some_and(ipc::Channel::server_sleeping);
        let cpu = if cpus != 0 {
            unsafe { super::GetCurrentProcessorNumber() }
        } else {
            0
        };
        let before = now();
        let size = work.write(bits, state)?;
        let close = now();
        let command;
        let first = if editor {
            let slot = bits.trailing_zeros() as usize;
            let side = (state >> slot) & 1;
            let edit = &work.edits[slot];
            let computed;
            let batch = if arm == "idle-diff" {
                computed = difference(&edit.contents[1 - side], &edit.contents[side]);
                &computed
            } else {
                &deltas[slot][side]
            };
            command = ipc::edit_lines(
                (round + 12) as u64,
                &edit.relative,
                batch,
                query.strip_prefix("lines\t").unwrap(),
            )?;
            &command
        } else {
            query
        };
        let (ready, owned) = client.check(first, answer, close)?;
        let location = if cpus != 0 {
            format!(",{cpus},{cpu},{}", unsafe {
                super::GetCurrentProcessorNumber()
            })
        } else {
            String::new()
        };
        let accounting = if client.overlap {
            let (staged, retained, c1, c2) = client.work;
            format!(",{staged},{retained},{c1},{c2}")
        } else {
            String::new()
        };
        let transfer = if client.updates.is_some() {
            format!(",{}", client.transferred)
        } else {
            String::new()
        };
        let repeat = if single {
            0
        } else {
            client.check(query, answer, now())?.0
        };
        let refill = if rearm {
            let start = now();
            client.embedded.as_mut().unwrap().rearm()?;
            format!(",{}", lab.ns(now() - start))
        } else {
            String::new()
        };
        let parking = if observe {
            format!(",{},{}", lab.ns(before - pause), u8::from(sleeping))
        } else {
            String::new()
        };
        let extra = if profile {
            format!(",{close},{}", lab.freq)
        } else {
            String::new()
        };
        println!(
            "{tree},{arm},{case},{seed},{round},{q},{bits},{state},{size},{},{},{setup},{},{},{},{}{extra}{parking}{refill}{transfer}{location}{accounting}",
            answer.total,
            answer.bytes.len(),
            lab.ns(close - before),
            lab.ns(ready),
            lab.ns(owned),
            lab.ns(repeat)
        );
    }
    for (q, query) in work.commands.iter().enumerate() {
        client.check(query, &work.answers[q][state], now())?;
    }

    Ok(())
}
