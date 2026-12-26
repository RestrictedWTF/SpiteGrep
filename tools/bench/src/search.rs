use super::{Lab, now};
use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    process::{ChildStdout, Command, Stdio},
};

const LOG: &str = "target/log50m.txt";

struct Case {
    id: &'static str,
    pattern: &'static str,
    lines: Vec<u8>,
    count: String,
}

impl Case {
    fn load(id: &'static str, pattern: &'static str) -> io::Result<Self> {
        let lines = fs::read(format!("target/b6/{id}.expected"))?;
        let count = format!("{}\n", lines.iter().filter(|&&b| b == b'\n').count());
        Ok(Self {
            id,
            pattern,
            lines,
            count,
        })
    }

    fn check(&self, lines: bool, actual: &[u8]) {
        let expected = if lines {
            self.lines.as_slice()
        } else {
            self.count.as_bytes()
        };
        assert!(
            expected == actual,
            "{} output mismatch, {} vs {} bytes",
            self.id,
            expected.len(),
            actual.len()
        );
    }
}

pub(super) fn header(reader: &mut BufReader<ChildStdout>) -> io::Result<String> {
    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Err(io::Error::other("unexpected EOF"));
    }
    Ok(line)
}

struct Trial<'a> {
    round: i32,
    slot: usize,
    arm: &'a str,
    exe: &'a str,
}

impl Trial<'_> {
    fn record(&self, id: &str, mode: &str, phase: &str, ns: i64) {
        println!(
            "{},{},{},{id},{mode},{phase},{ns}",
            self.round, self.slot, self.arm
        );
    }

    fn command(&self) -> Command {
        let mapped = self.arm == "reuse";
        let mut cmd = Command::new(self.exe);
        cmd.arg("--session")
            .arg(if mapped { "--mmap" } else { "--no-mmap" })
            .arg(LOG)
            .stdin(Stdio::piped());
        cmd
    }

    fn session(&self, lab: &mut Lab, cases: &[Case; 2]) -> io::Result<()> {
        let mapped = self.arm == "reuse";
        let (start, mut child) = lab.spawn(&mut self.command())?;
        let mut input = child.stdin.take().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let ready = header(&mut reader)?;
        let opened = now();
        assert_eq!(ready, "ready\n");
        self.record("-", "-", "ready", lab.ns(opened - start));
        let first = self.round.rem_euclid(2) as usize;
        let mut tasks = vec![];
        for i in 0..2 {
            for lines in [false, true] {
                tasks.push((i, lines, "warm"));
                if mapped {
                    tasks.push((i, lines, "remap"));
                }
            }
        }
        lab.shuffle(&mut tasks);
        let mut data = Vec::new();
        for (i, lines, phase) in [(first, false, "first"), (1 - first, false, "second")]
            .into_iter()
            .chain(tasks)
        {
            let case = &cases[i];
            let mode = if lines { "lines" } else { "count" };
            let request = format!("{mode}\t{}\n", case.pattern);
            data.clear();
            let begin = now();
            if phase == "remap" {
                input.write_all(b"reload\n")?;
                assert_eq!(header(&mut reader)?, "ready\n");
            }
            input.write_all(request.as_bytes())?;
            let response = loop {
                let h = header(&mut reader)?;
                let Some(n) = h.strip_prefix("data\t") else {
                    break h;
                };
                let pos = data.len();
                let len = n.trim_end().parse::<usize>().unwrap();
                assert!(lines && len > 0 && pos + len <= case.lines.len());
                data.resize(pos + len, 0);
                reader.read_exact(&mut data[pos..])?;
            };
            let end = now();
            assert_eq!(response, format!("ok\t{}", case.count));
            if lines {
                case.check(true, &data);
            }
            self.record(case.id, mode, phase, lab.ns(end - begin));
        }
        input.write_all(b"quit\n")?;
        drop(input);
        assert!(reader.fill_buf()?.is_empty());
        let result = child.wait_with_output()?;
        assert!(result.status.success() && result.stderr.is_empty());
        Ok(())
    }
}

fn fixtures() -> io::Result<[Case; 2]> {
    Ok([
        Case::load("L", "ERROR|WARN")?,
        Case::load("R", "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}")?,
    ])
}

pub fn run(lab: &mut Lab, b5: &str, b6: &str, bg: &str, rg: &str) -> io::Result<()> {
    let cases = fixtures()?;
    println!("round,slot,arm,query,mode,phase,ns");
    for round in -5..lab.rounds {
        let mut order = vec![("reuse", b6, None), ("live", b6, None)];
        for (arm, exe) in [
            ("b5", b5),
            ("b6", b6),
            ("map", b6),
            ("bgrep", bg),
            ("rg", rg),
        ] {
            for case in &cases {
                for lines in [false, true] {
                    order.push((arm, exe, Some((case, lines))));
                }
            }
        }
        lab.shuffle(&mut order);
        for (slot, (arm, exe, job)) in order.into_iter().enumerate() {
            let trial = Trial {
                round,
                slot,
                arm,
                exe,
            };
            if let Some((case, lines)) = job {
                let mut cmd = Command::new(exe);
                cmd.args(["--no-config", "--color=never", "-j1"]);
                if arm == "map" {
                    cmd.arg("--mmap");
                }
                if !lines {
                    cmd.arg("-c");
                }
                let (start, end, result) = lab.once(cmd.arg(case.pattern).arg(LOG))?;
                assert!(result.stderr.is_empty());
                case.check(lines, &result.stdout);
                trial.record(
                    case.id,
                    if lines { "lines" } else { "count" },
                    "once",
                    lab.ns(end - start),
                );
            } else {
                trial.session(lab, &cases)?;
            }
        }
    }
    Ok(())
}

pub fn series(lab: &mut Lab, exe: &str) -> io::Result<()> {
    let cases = fixtures()?;
    let requests = cases.each_ref().map(|c| format!("count\t{}\n", c.pattern));
    let replies = cases.each_ref().map(|c| format!("ok\t{}", c.count));
    println!("round,slot,arm,first,queries,elapsed_ns");
    for round in -5..lab.rounds {
        let first = round.rem_euclid(2) as usize;
        let mut arms = ["live", "reuse"];
        lab.shuffle(&mut arms);
        for (slot, arm) in arms.into_iter().enumerate() {
            let trial = Trial {
                round,
                slot,
                arm,
                exe,
            };
            let mut elapsed = [0; 6];
            let (start, mut child) = lab.spawn(&mut trial.command())?;
            let mut input = child.stdin.take().unwrap();
            let mut reader = BufReader::new(child.stdout.take().unwrap());
            assert_eq!(header(&mut reader)?, "ready\n");
            for (step, time) in elapsed.iter_mut().enumerate() {
                let i = (first + step) % 2;
                input.write_all(requests[i].as_bytes())?;
                let reply = header(&mut reader)?;
                *time = now() - start;
                assert_eq!(reply, replies[i]);
            }
            input.write_all(b"quit\n")?;
            drop(input);
            assert!(reader.fill_buf()?.is_empty());
            let result = child.wait_with_output()?;
            assert!(result.status.success() && result.stderr.is_empty());
            for (step, ticks) in elapsed.into_iter().enumerate() {
                println!(
                    "{round},{slot},{arm},{},{},{}",
                    cases[first].id,
                    step + 1,
                    lab.ns(ticks)
                );
            }
        }
    }
    Ok(())
}
