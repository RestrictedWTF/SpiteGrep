use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, ChildStdout, Command, Stdio},
};

struct Client {
    path: PathBuf,
    child: Child,
    reader: BufReader<ChildStdout>,
}

impl Client {
    fn start(name: &str, bytes: &[u8], mapped: bool) -> Self {
        let path = std::env::temp_dir().join(format!("spite-{}-{name}.txt", std::process::id()));
        fs::write(&path, bytes).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_spitegrep"))
            .args([
                "--session",
                if mapped { "--mmap" } else { "--no-mmap" },
                "--buffer-kib=1",
            ])
            .arg(&path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let reader = BufReader::new(child.stdout.take().unwrap());
        let mut client = Self {
            path,
            child,
            reader,
        };
        assert_eq!(client.line(), "ready\n");
        client
    }

    fn line(&mut self) -> String {
        let mut s = String::new();
        assert!(self.reader.read_line(&mut s).unwrap() > 0);
        s
    }

    fn send(&mut self, request: &str) -> String {
        writeln!(self.child.stdin.as_mut().unwrap(), "{request}").unwrap();
        self.line()
    }

    fn finish(&mut self, quit: bool) {
        if quit {
            self.child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(b"quit\n")
                .unwrap();
        }
        drop(self.child.stdin.take());
        assert!(self.reader.fill_buf().unwrap().is_empty());
        assert!(self.child.wait().unwrap().success());
        let mut errors = Vec::new();
        self.child
            .stderr
            .take()
            .unwrap()
            .read_to_end(&mut errors)
            .unwrap();
        assert!(errors.is_empty());
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_file(&self.path);
    }
}

#[test]
fn lifecycle() {
    let mut c = Client::start("reload", b"old\nold\n", true);
    assert_eq!(c.send("count\told"), "ok\t2\n");
    assert_eq!(
        fs::write(&c.path, b"new").unwrap_err().raw_os_error(),
        Some(32)
    );
    assert_eq!(c.send("release"), "released\n");
    fs::remove_file(&c.path).unwrap();
    assert!(c.send("reload").starts_with("error\t"));
    assert_eq!(c.send("count\told"), "error\treload required\n");
    fs::write(&c.path, b"").unwrap();
    assert_eq!(c.send("reload"), "ready\n");
    assert_eq!(c.send("lines\t."), "ok\t0\n");
    assert_eq!(c.send("release"), "released\n");
    fs::write(&c.path, b"new").unwrap();
    assert_eq!(c.send("reload"), "ready\n");
    assert_eq!(c.send("count\told"), "ok\t0\n");
    assert_eq!(c.send("count\tnew"), "ok\t1\n");
    c.finish(true);
}

#[test]
fn live_reads_and_errors() {
    let mut c = Client::start("live", b"apple", false);
    assert_eq!(c.send("count\ta"), "ok\t1\n");
    assert_eq!(c.send("lines\t("), "error\tinvalid regex\n");
    assert_eq!(c.send("count"), "error\tunknown command\n");
    fs::write(&c.path, b"apple\nbanana").unwrap();
    for i in 0..12 {
        assert_eq!(c.send(&format!("count\t{i}")), "ok\t0\n");
    }
    assert_eq!(c.send("count\ta"), "ok\t2\n");
    c.finish(false);
}

#[test]
fn frames_preserve_bytes() {
    let mut input = vec![b'a'; 150_000];
    input.extend_from_slice(b"\nok\t0\ndata\t1\n\xff\0\r\nend");
    for mapped in [true, false] {
        let mut c = Client::start("chunks", &input, mapped);
        let mut result = Vec::new();
        let mut line = c.send("lines\t(?-u:.)");
        let mut chunks = 0;
        while let Some(n) = line.strip_prefix("data\t") {
            let start = result.len();
            result.resize(start + n.trim_end().parse::<usize>().unwrap(), 0);
            c.reader.read_exact(&mut result[start..]).unwrap();
            chunks += 1;
            line = c.line();
        }
        assert!(chunks >= 2);
        assert_eq!(line, "ok\t5\n");
        assert_eq!(result.strip_suffix(b"\n"), Some(input.as_slice()));
        assert_eq!(c.send("count\tend"), "ok\t1\n");
        c.finish(true);
    }
}

#[test]
fn invalid_arguments() {
    for args in [
        vec!["-"],
        vec!["-c", "Cargo.toml"],
        vec!["-j2", "Cargo.toml"],
        vec!["."],
        vec!["Cargo.toml", "x"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_spitegrep"))
            .arg("--session")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
    }
}
