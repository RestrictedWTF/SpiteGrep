use super::{Lab, now, search::header};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    os::windows::io::AsRawHandle,
    process::{Command, Stdio},
};

#[derive(Default)]
#[repr(C)]
struct Memory {
    size: u32,
    faults: u32,
    sizes: [usize; 8],
}

unsafe extern "system" {
    fn K32GetProcessMemoryInfo(process: isize, info: &mut Memory, cb: u32) -> i32;
    fn GetProcessHandleCount(process: isize, n: &mut u32) -> i32;
}

fn resources(process: isize) -> (usize, u32) {
    let size = size_of::<Memory>() as u32;
    let mut mem = Memory {
        size,
        ..Default::default()
    };
    let mut handles = 0;
    assert_ne!(
        unsafe { K32GetProcessMemoryInfo(process, &mut mem, size) },
        0
    );
    assert_ne!(unsafe { GetProcessHandleCount(process, &mut handles) }, 0);
    (mem.sizes[1], handles)
}

struct Case {
    id: char,
    pattern: String,
    counts: Vec<u8>,
    lines: Vec<u8>,
    status: String,
}

impl Case {
    fn load(name: &str, id: char) -> io::Result<Self> {
        let base = format!("target/b7/{name}{id}");
        let lines = fs::read(format!("{base}.lines"))?;
        let total = lines.iter().filter(|&&v| v == b'\n').count();
        Ok(Self {
            id,
            pattern: fs::read_to_string(format!("{base}.pattern"))?,
            counts: fs::read(format!("{base}.count"))?,
            lines,
            status: format!("ok\t{total}\n"),
        })
    }

    fn expected(&self, mode: &str) -> &[u8] {
        if mode == "count" {
            &self.counts
        } else {
            &self.lines
        }
    }
}

struct Trial<'a> {
    label: String,
    cmd: Command,
    path: &'a str,
}

impl Trial<'_> {
    fn session(
        mut self,
        lab: &mut Lab,
        cases: &[Case; 2],
        first: usize,
        mapped: bool,
    ) -> io::Result<()> {
        let tag = &self.label;
        self.cmd.args(["--session", "--tree"]).stdin(Stdio::piped());
        if mapped {
            self.cmd.arg("--mmap");
        }
        let mut warm = [(0, "count"), (1, "count"), (0, "lines"), (1, "lines")];
        lab.shuffle(&mut warm);
        let (start, mut child) = lab.spawn(self.cmd.arg(self.path))?;
        let mut input = child.stdin.take().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let ready = header(&mut reader)?;
        let opened = now();
        assert_eq!(ready, "ready\n");
        let mut data = Vec::new();
        let mut samples = Vec::new();
        let mut milestones = [0; 2];
        for (index, (i, mode)) in [(first, "count"), (1 - first, "count")]
            .into_iter()
            .chain(warm)
            .enumerate()
        {
            let case = &cases[i];
            let req = format!("{mode}\t{}\n", case.pattern);
            let expected = case.expected(mode);
            data.clear();
            let begin = now();
            input.write_all(req.as_bytes())?;
            let reply = loop {
                let h = header(&mut reader)?;
                let Some(n) = h.strip_prefix("data\t") else {
                    break h;
                };
                let size = n.trim_end().parse::<usize>().unwrap();
                assert!(size > 0 && size <= expected.len() - data.len());
                let offset = data.len();
                data.resize(offset + size, 0);
                reader.read_exact(&mut data[offset..])?;
            };
            let end = now();
            assert_eq!(reply, case.status);
            assert!(
                data == expected,
                "session mismatch {tag} {} {mode}",
                case.id
            );
            if index < 2 {
                milestones[index] = end - start;
            }
            let phase = match index {
                0 => "first",
                1 => "second",
                _ => "warm",
            };
            samples.push((case.id, mode, phase, lab.ns(end - begin)));
        }
        let (rss, handles) = resources(child.as_raw_handle() as isize);
        let close = now();
        input.write_all(b"quit\n")?;
        drop(input);
        assert!(reader.fill_buf()?.is_empty());
        let result = child.wait_with_output()?;
        let closed = now();
        assert!(result.status.success() && result.stderr.is_empty());
        println!("{tag},-,-,ready,{},{rss},{handles}", lab.ns(opened - start));
        for (id, mode, phase, ns) in samples {
            println!("{tag},{id},{mode},{phase},{ns},,");
        }
        for (n, t) in milestones.into_iter().enumerate() {
            println!(
                "{tag},{},count,total{},{},,",
                cases[first].id,
                n + 1,
                lab.ns(t)
            );
        }
        println!("{tag},-,-,close,{},,", lab.ns(closed - close));
        Ok(())
    }
}

pub fn run(lab: &mut Lab, exe: &str, name: &str) -> io::Result<()> {
    assert!(matches!(name, "python" | "rust" | "cpp"));
    let cases = [Case::load(name, 'L')?, Case::load(name, 'R')?];
    let path = format!("target\\b5\\trees\\{name}");
    let workers = lab.cpu.count_ones();
    println!("round,slot,tree,workers,arm,query,mode,phase,ns,warm_ws_bytes,warm_handles");
    for round in -5..lab.rounds {
        let mut jobs = [
            ("once", 0, "count"),
            ("once", 1, "count"),
            ("once", 0, "lines"),
            ("once", 1, "lines"),
            ("snapshot", 0, ""),
            ("mapped", 0, ""),
        ];
        lab.shuffle(&mut jobs);
        for (slot, (arm, i, mode)) in jobs.into_iter().enumerate() {
            let label = format!("{round},{slot},{name},{workers},{arm}");
            let mut cmd = Command::new(exe);
            cmd.args(["--no-config", "--color=never", "--no-ignore", "-a"])
                .arg(format!("-j{workers}"));
            if arm == "once" {
                let case = &cases[i];
                if mode == "count" {
                    cmd.arg("-c");
                }
                let (start, end, out) = lab.once(cmd.arg(&case.pattern).arg(&path))?;
                assert!(
                    out.stderr.is_empty() && out.stdout == case.expected(mode),
                    "one shot mismatch {label} {} {mode}",
                    case.id
                );
                println!("{label},{},{mode},once,{},,", case.id, lab.ns(end - start));
            } else {
                Trial {
                    label,
                    cmd,
                    path: &path,
                }
                .session(
                    lab,
                    &cases,
                    round.rem_euclid(2) as usize,
                    arm == "mapped",
                )?;
            }
        }
    }
    Ok(())
}
