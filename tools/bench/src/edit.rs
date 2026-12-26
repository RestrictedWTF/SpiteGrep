use super::{Lab, now, search::header};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    process::{Child, ChildStdout, Command, Stdio},
};

const ROOT: &str = r"target\b8\python";
const EDIT: &str = r"Objects\listobject.c";
const ARMS: [&str; 13] = [
    "reload",
    "files",
    "bytes",
    "scan",
    "rpc_auto",
    "rpc_hint",
    "memo",
    "memo_auto",
    "memo_hint",
    "cli_auto",
    "cli_hint",
    "cli_memo",
    "once",
];

struct Case {
    id: char,
    version: usize,
    pattern: String,
    counts: Vec<u8>,
    lines: Vec<u8>,
    n: u64,
}

impl Case {
    fn load(id: char, version: usize) -> io::Result<Self> {
        let path = format!("target/b8/{id}{version}");
        let lines = fs::read(format!("{path}.lines"))?;
        let n = lines.iter().filter(|&&v| v == 10).count() as u64;
        Ok(Self {
            id,
            version,
            lines,
            n,
            pattern: fs::read_to_string(format!("{path}.pattern"))?,
            counts: fs::read(format!("{path}.count"))?,
        })
    }
}

struct Agent {
    arm: &'static str,
    name: String,
    child: Child,
    reader: BufReader<ChildStdout>,
}

fn require(ok: bool) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::other("edit benchmark validation failed"))
    }
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Agent {
    fn open(lab: &Lab, arm: &'static str, exe: &str) -> io::Result<Self> {
        let name = format!("b8-{}-{arm}", std::process::id());
        let mut cmd = Command::new(exe);
        cmd.arg(format!("-j{}", lab.cpu.count_ones()));
        if arm.contains("memo") {
            cmd.arg("--cache-counts");
        }
        if arm.contains('_') {
            cmd.arg(format!("--serve={name}")).stdin(Stdio::null());
        } else {
            cmd.args(["--session", "--tree"]).stdin(Stdio::piped());
            if arm == "files" {
                cmd.arg("--schedule=files");
            }
        }
        let (_, mut child) = lab.spawn(cmd.arg(ROOT))?;
        let reader = BufReader::new(child.stdout.take().unwrap());
        let mut agent = Self {
            arm,
            name,
            child,
            reader,
        };
        require(header(&mut agent.reader)? == "ready\n")?;
        if matches!(arm, "files" | "bytes") {
            let layout = agent.control("layout")?;
            eprintln!("{arm} {}", layout.trim());
        }
        Ok(agent)
    }

    fn control(&mut self, request: &str) -> io::Result<String> {
        writeln!(self.child.stdin.as_mut().unwrap(), "{request}")?;
        header(&mut self.reader)
    }

    fn close(mut self) -> io::Result<()> {
        if let Some(mut input) = self.child.stdin.take() {
            input.write_all(b"quit\n")?;
        } else {
            require(ipc::request(&self.name, "stop", io::sink())? == 0)?;
        }
        require(self.reader.fill_buf()?.is_empty())?;
        require(self.child.wait()?.success())?;
        let mut errors = vec![];
        self.child.stderr.take().unwrap().read_to_end(&mut errors)?;
        require(errors.is_empty())
    }

    fn query(&mut self, request: &str, output: &mut Vec<u8>) -> io::Result<u64> {
        if self.arm.contains('_') {
            return ipc::request(&self.name, request, output);
        }
        let mut response = self.control(request)?;
        while let Some(n) = response.strip_prefix("data\t") {
            let len = n.trim().parse::<usize>().map_err(io::Error::other)?;
            require((1..=131072).contains(&len))?;
            let pos = output.len();
            output.resize(pos + len, 0);
            self.reader.read_exact(&mut output[pos..])?;
            response = header(&mut self.reader)?;
        }
        response
            .strip_prefix("ok\t")
            .ok_or_else(|| io::Error::other(response.clone()))?
            .trim()
            .parse()
            .map_err(io::Error::other)
    }

    fn sample(&mut self, case: &Case, bytes: usize) -> io::Result<[i64; 4]> {
        let count = format!("count\t{}", case.pattern);
        let lines = format!("lines\t{}", case.pattern);
        let first = match self.arm {
            "rpc_auto" | "memo_auto" => format!("auto\t{count}"),
            "rpc_hint" | "memo_hint" => format!("changed\t{EDIT}\t{count}"),
            _ => count.clone(),
        };
        let mut output = Vec::with_capacity(case.lines.len());
        let start = now();
        let reply = match self.arm {
            "reload" => Some(self.control("reload")?),
            "files" | "bytes" | "memo" => Some(self.control("refresh\tObjects\\listobject.c")?),
            "scan" => Some(self.control("refresh")?),
            _ => None,
        };
        let refreshed = if reply.is_some() { now() } else { start };
        let n = self.query(&first, &mut output)?;
        let end = now();
        if let Some(reply) = reply {
            if self.arm == "reload" {
                require(reply == "ready\n")?;
            } else if reply != format!("refreshed\t1\t0\t{bytes}\n") {
                return Err(io::Error::other(format!(
                    "{} unexpected refresh {reply}",
                    self.arm
                )));
            }
        }
        require(n == case.n && output == case.counts)?;
        let mut warm = [0; 2];
        for (i, req, expected) in [(0, &count, &case.counts), (1, &lines, &case.lines)] {
            output.clear();
            let t = now();
            let n = self.query(req, &mut output)?;
            warm[i] = now() - t;
            require(n == case.n && output == *expected)?;
        }
        Ok([refreshed - start, end - start, warm[0], warm[1]])
    }
}

fn trials(lab: &mut Lab, b7: &str, b8: &str, path: &str, files: &[Vec<u8>; 2]) -> io::Result<()> {
    let cases = [
        Case::load('L', 0)?,
        Case::load('L', 1)?,
        Case::load('R', 0)?,
        Case::load('R', 1)?,
    ];
    let mut agents = vec![];
    for &arm in &ARMS[..ARMS.len() - 1] {
        agents.push(Agent::open(
            lab,
            arm,
            if arm == "reload" { b7 } else { b8 },
        )?);
    }
    println!(
        "round,slot,arm,query,version,matched,refresh_ns,first_ns,warm_count_ns,warm_lines_ns"
    );
    let mut order: Vec<_> = (0..ARMS.len()).collect();
    for round in -5..lab.rounds {
        lab.shuffle(&mut order);
        let v = round.rem_euclid(2) as usize;
        let case = &cases[round.div_euclid(2).rem_euclid(2) as usize * 2 + v];
        fs::write(path, &files[v])?;
        for (slot, i) in order.iter().copied().enumerate() {
            let arm = ARMS[i];
            let times = if arm.starts_with("cli_") || arm == "once" {
                let mut cmd = Command::new(b8);
                if arm == "once" {
                    cmd.arg(format!("-j{}", lab.cpu.count_ones())).args([
                        "-c",
                        &case.pattern,
                        ROOT,
                    ]);
                } else {
                    cmd.arg(format!("--connect={}", agents[i].name));
                    if matches!(arm, "cli_hint" | "cli_memo") {
                        cmd.arg(format!("--changed={EDIT}"));
                    }
                    cmd.args(["-c", &case.pattern]);
                }
                let (start, end, out) = lab.once(&mut cmd)?;
                require(out.stdout == case.counts && out.stderr.is_empty())?;
                [0, end - start, 0, 0]
            } else {
                agents[i].sample(case, files[v].len())?
            };
            let [refresh, total, count, lines] = times.map(|v| lab.ns(v));
            println!(
                "{round},{slot},{arm},{},{},{},{refresh},{total},{count},{lines}",
                case.id, case.version, case.n
            );
        }
    }
    for agent in agents {
        agent.close()?;
    }
    Ok(())
}

pub fn run(lab: &mut Lab, b7: Option<&str>, b8: &str) -> io::Result<()> {
    let path = format!("{ROOT}\\{EDIT}");
    let files = [fs::read("target/b8/file0")?, fs::read("target/b8/file1")?];
    require(
        files[0] != files[1] && files[0].len() == files[1].len() && fs::read(&path)? == files[0],
    )?;
    let result = match b7 {
        Some(b7) => trials(lab, b7, b8, &path, &files),
        None => burst(lab, b8, &path, &files),
    };
    fs::write(&path, &files[0])?;
    result
}

fn burst(lab: &Lab, b8: &str, path: &str, files: &[Vec<u8>; 2]) -> io::Result<()> {
    let cases = [
        Case::load('L', 0)?,
        Case::load('L', 1)?,
        Case::load('R', 0)?,
        Case::load('R', 1)?,
    ];
    let mut service = Agent::open(lab, "memo_hint", b8)?;
    let mut output = Vec::with_capacity(512 * 1024);
    println!("round,query,version,matched,write_ns,first_ns,repeat_ns,other_ns,lines_ns");
    for round in -5..lab.rounds {
        let v = round.rem_euclid(2) as usize;
        let i = round.div_euclid(2).rem_euclid(2) as usize;
        let case = &cases[2 * i + v];
        let other = &cases[2 * (1 - i) + v];
        let first = format!("changed\t{EDIT}\tcount\t{}", case.pattern);
        let next = [
            format!("count\t{}", case.pattern),
            format!("count\t{}", other.pattern),
            format!("lines\t{}", case.pattern),
        ];
        output.clear();
        let begin = now();
        fs::write(path, &files[v])?;
        let saved = now();
        let n = service.query(&first, &mut output)?;
        let end = now();
        require(n == case.n && output == case.counts)?;
        let mut times = [0; 3];
        for (slot, (expected, count)) in [
            (&case.counts, case.n),
            (&other.counts, other.n),
            (&case.lines, case.n),
        ]
        .into_iter()
        .enumerate()
        {
            output.clear();
            let t = now();
            let n = service.query(&next[slot], &mut output)?;
            times[slot] = lab.ns(now() - t);
            require(n == count && output == *expected)?;
        }
        let [repeat, alternate, lines] = times;
        println!(
            "{round},{},{v},{},{},{},{repeat},{alternate},{lines}",
            case.id,
            case.n,
            lab.ns(saved - begin),
            lab.ns(end - saved)
        );
    }
    service.close()
}
