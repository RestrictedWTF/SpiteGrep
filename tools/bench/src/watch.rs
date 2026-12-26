use super::{Lab, now, search::header};
use std::{
    fs,
    io::{self, BufReader},
    path::Path,
    process::{Command, Stdio},
};

struct Query {
    key: char,
    mode: &'static str,
    command: String,
    expected: [Vec<u8>; 2],
    totals: [u64; 2],
}

impl Query {
    fn load(base: &str, key: char, mode: &'static str) -> io::Result<Self> {
        let read = |v, ext| fs::read(format!("{base}.{key}{v}.{ext}"));
        let pattern = fs::read_to_string(format!("{base}.{key}0.pattern"))?;
        let totals =
            [0, 1].map(|v| read(v, "lines").map(|b| b.iter().filter(|&&c| c == 10).count() as u64));
        let [a, b] = totals;
        Ok(Self {
            key,
            mode,
            command: format!("auto\t{mode}\t{pattern}"),
            expected: [read(0, mode)?, read(1, mode)?],
            totals: [a?, b?],
        })
    }

    fn check(&self, name: &str, v: usize, out: &mut Vec<u8>, start: i64) -> io::Result<i64> {
        let n = ipc::request(name, &self.command, &mut *out)?;
        let elapsed = now() - start;
        if n != self.totals[v] || *out != self.expected[v] {
            return Err(io::Error::other(format!(
                "{} {} version {} got {n} matches, {} bytes, expected {} matches, {} bytes",
                self.key,
                self.mode,
                v,
                out.len(),
                self.totals[v],
                self.expected[v].len()
            )));
        }
        out.clear();
        Ok(elapsed)
    }
}

pub(super) fn run(lab: &mut Lab, exe: &str, tree: &str, arm: &str) -> io::Result<()> {
    let edit = match tree {
        "python" | "cpython" => r"Objects\listobject.c",
        "blood" => r"compiler\asm\lower_x64_tests.blood",
        _ => return Err(io::Error::other("unknown tree")),
    };
    let base = format!(r"target\b9\{tree}");
    let path = Path::new(&base).join(edit);
    let files = [
        fs::read(format!("{base}.file0"))?,
        fs::read(format!("{base}.file1"))?,
    ];
    if fs::read(&path)? != files[0] || files[0] == files[1] || files[0].len() != files[1].len() {
        return Err(io::Error::other("unexpected fixture"));
    }
    let temporary = path.with_extension(format!("b9-{}.tmp", std::process::id()));
    let mut queries = vec![];
    for key in ['L', 'R', 'S'] {
        for mode in ["count", "lines"] {
            queries.push(Query::load(&base, key, mode)?);
        }
    }
    let mut out = Vec::with_capacity(
        queries
            .iter()
            .flat_map(|q| &q.expected)
            .map(Vec::len)
            .max()
            .unwrap(),
    );
    let name = format!("b9-{}", std::process::id());
    let mut cmd = Command::new(exe);
    cmd.arg(format!("--serve={name}"))
        .arg(format!("-j{}", lab.cpu.count_ones()))
        .arg("--cache-counts")
        .stdin(Stdio::null());
    match arm {
        "b8" | "scan" => (),
        "watch" | "replace" => {
            cmd.arg("--cache-lines");
        }
        "meta" => {
            cmd.args(["--cache-lines", "--no-watch"]);
        }
        _ => return Err(io::Error::other("unknown arm")),
    }
    let (_, mut child) = lab.spawn(cmd.arg(&base))?;
    let seed = lab.seed;
    let result = (|| -> io::Result<()> {
        if header(&mut BufReader::new(child.stdout.take().unwrap()))? != "ready\n" {
            return Err(io::Error::other("service unavailable"));
        }
        for q in &queries {
            q.check(&name, 0, &mut out, now())?;
        }
        let mut order = [0, 1, 2, 3, 4, 5];
        println!(
            "tree,arm,seed,round,query,mode,version,matches,bytes,write_ns,first_ns,repeat_ns"
        );
        for round in -12..lab.rounds {
            let pos = round.rem_euclid(12) as usize;
            if pos == 0 {
                lab.shuffle(&mut order);
            }
            let idx = order[pos / 2];
            let q = &queries[idx];
            let v = 1 - pos % 2;
            let before = now();
            if arm == "replace" {
                use std::io::Write;
                fs::File::create_new(&temporary)?.write_all(&files[v])?;
                fs::rename(&temporary, &path)?;
            } else {
                fs::write(&path, &files[v])?;
            }
            let close = now();
            let first = q.check(&name, v, &mut out, close)?;
            let repeat = q.check(&name, v, &mut out, now())?;
            queries[idx ^ 1].check(&name, v, &mut out, now())?;
            println!(
                "{tree},{arm},{seed},{round},{},{},{v},{},{},{},{},{}",
                q.key,
                q.mode,
                q.totals[v],
                q.expected[v].len(),
                lab.ns(close - before),
                lab.ns(first),
                lab.ns(repeat)
            );
        }
        ipc::request(&name, "stop", io::sink())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = child.kill();
    }
    let output = child.wait_with_output();
    fs::write(&path, &files[0])?;
    let output = output?;
    if !output.stderr.is_empty() || !output.status.success() {
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        result?;
        return Err(io::Error::other("service failed"));
    }
    result
}
