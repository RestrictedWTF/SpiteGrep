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
        Self::spawn(
            path,
            &[
                if mapped { "--mmap" } else { "--no-mmap" },
                "--buffer-kib=1",
            ],
        )
    }

    fn spawn(path: PathBuf, args: &[&str]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_spitegrep"))
            .arg("--session")
            .args(args)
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
        vec!["--tree", "Cargo.toml"],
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

impl Client {
    fn check_tree(&mut self, request: &str, n: u64, expected: &[u8]) {
        let mut reply = self.send(request);
        let mut bytes = vec![];
        while let Some(size) = reply.strip_prefix("data\t") {
            let len = size.trim().parse::<usize>().unwrap();
            assert!((1..=128 * 1024).contains(&len));
            let pos = bytes.len();
            bytes.resize(pos + len, 0);
            self.reader.read_exact(&mut bytes[pos..]).unwrap();
            reply = self.line();
        }
        assert_eq!(reply, format!("ok\t{n}\n"));
        assert!(expected == bytes);
    }
}

#[test]
fn ordered_tree_sessions() {
    for (mode, workers) in [
        ("--no-mmap", "-j1"),
        ("--no-mmap", "-j4"),
        ("--mmap", "-j4"),
    ] {
        let root = std::env::temp_dir().join(format!(
            "spite-tree-{}-{mode}-{workers}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        let nested = root.join("a");
        fs::create_dir(&nested).unwrap();
        let first = nested.join("z.txt");
        let second = root.join("b.txt");
        let empty = root.join("empty");
        let hidden = root.join(".hidden");
        fs::write(&hidden, b"hit\n").unwrap();
        let mut c = Client::spawn(root.clone(), &["--tree", mode, workers]);
        c.check_tree("count\thit", 0, b"");
        fs::write(&first, b"hit\r\nmiss\nhit").unwrap();
        fs::write(&empty, []).unwrap();
        let long = format!("hit{}", "X".repeat(150000));
        fs::write(&second, &long).unwrap();
        c.check_tree("lines\thit", 0, b"");
        assert_eq!(c.send("reload"), "ready\n");
        let a = first.display();
        let b = second.display();
        let counts = format!("{a}:2\n{b}:1\n");
        let lines = format!("{a}:hit\r\n{a}:hit\n{b}:{long}\n");
        for _ in 0..2 {
            c.check_tree("count\thit", 3, counts.as_bytes());
            c.check_tree("lines\thit", 3, lines.as_bytes());
            c.check_tree("count\tnone", 0, b"");
        }
        if mode == "--mmap" {
            assert_eq!(
                fs::write(&first, b"x").unwrap_err().raw_os_error(),
                Some(32)
            );
        } else {
            fs::write(&first, b"x").unwrap();
            c.check_tree("count\thit", 3, counts.as_bytes());
        }
        assert_eq!(c.send("release"), "released\n");
        assert_eq!(c.send("count\thit"), "error\treload required\n");
        fs::remove_file(&first).unwrap();
        fs::remove_file(&empty).unwrap();
        fs::remove_file(&hidden).unwrap();
        fs::remove_dir(&nested).unwrap();
        assert_eq!(c.send("reload"), "ready\n");
        c.check_tree("count\thit", 1, format!("{b}:1\n").as_bytes());
        c.finish(true);
        fs::remove_file(&second).unwrap();
        fs::remove_dir(root).unwrap();
    }
}

#[test]
fn failed_tree_reload_drops_every_view() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = std::env::temp_dir().join(format!("spite-tree-fail-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    fs::write(&a, b"match").unwrap();
    fs::write(&b, b"match").unwrap();
    let mut c = Client::spawn(root.clone(), &["--tree", "--mmap", "-j2"]);
    assert_eq!(c.send("release"), "released\n");
    let locked = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&b)
        .unwrap();
    assert!(c.send("reload").starts_with("error\t"));
    assert_eq!(c.send("count\tmatch"), "error\treload required\n");
    fs::write(&a, b"changed").unwrap();
    drop(locked);
    assert_eq!(c.send("reload"), "ready\n");
    c.check_tree("count\tmatch", 1, format!("{}:1\n", b.display()).as_bytes());
    c.finish(false);
    fs::remove_file(a).unwrap();
    fs::remove_file(b).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn incremental_tree_refresh() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = std::env::temp_dir().join(format!("spite-incremental-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    let c = root.join("c");
    let mut client = Client::spawn(root.clone(), &["--tree", "-j4"]);
    assert_eq!(client.send("refresh"), "refreshed\t0\t0\t0\n");
    fs::write(&a, b"old").unwrap();
    fs::write(&b, b"unchanged").unwrap();
    assert_eq!(client.send("refresh"), "refreshed\t2\t0\t12\n");
    client.check_tree("count\told", 1, format!("{}:1\n", a.display()).as_bytes());
    let time = fs::metadata(&a).unwrap().modified().unwrap();
    fs::write(&a, b"new").unwrap();
    fs::File::options()
        .write(true)
        .open(&a)
        .unwrap()
        .set_modified(time)
        .unwrap();
    let guard = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&b)
        .unwrap();
    assert_eq!(client.send("refresh\ta"), "refreshed\t1\t0\t3\n");
    client.check_tree("count\tnew", 1, format!("{}:1\n", a.display()).as_bytes());
    assert!(client.send("refresh\t..\\a").starts_with("error\t"));
    assert!(client.send("refresh\tmissing").starts_with("error\t"));
    fs::write(&a, b"updated").unwrap();
    assert_eq!(client.send("refresh"), "refreshed\t1\t0\t7\n");
    assert_eq!(client.send("refresh"), "refreshed\t0\t0\t0\n");
    drop(guard);
    fs::rename(&b, &c).unwrap();
    fs::write(&a, b"other").unwrap();
    let guard = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&c)
        .unwrap();
    assert!(client.send("refresh").starts_with("error\t"));
    client.check_tree(
        "count\tupdated",
        1,
        format!("{}:1\n", a.display()).as_bytes(),
    );
    client.check_tree(
        "count\tunchanged",
        1,
        format!("{}:1\n", b.display()).as_bytes(),
    );
    drop(guard);
    assert_eq!(client.send("refresh"), "refreshed\t2\t1\t14\n");
    assert_eq!(client.send("layout"), "layout\t1:5\t1:9\n");
    client.check_tree(
        "lines\tother|unchanged",
        2,
        format!("{}:other\n{}:unchanged\n", a.display(), c.display()).as_bytes(),
    );
    fs::remove_file(&a).unwrap();
    fs::remove_file(&c).unwrap();
    assert_eq!(client.send("refresh"), "refreshed\t0\t2\t0\n");
    client.check_tree("count\t.", 0, b"");
    client.finish(true);
    fs::remove_dir(root).unwrap();
}

#[test]
fn byte_partition_preserves_output() {
    let root = std::env::temp_dir().join(format!("spite-partition-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (name, n) in [("a", 20), ("b", 2), ("c", 8), ("d", 9)] {
        fs::write(root.join(name), vec![b'x'; n]).unwrap();
    }
    let mut client = Client::spawn(root.clone(), &["--tree", "-j2"]);
    let mut control = Client::spawn(root.clone(), &["--tree", "-j2", "--schedule=files"]);
    assert_eq!(client.send("layout"), "layout\t1:20\t3:19\n");
    assert_eq!(control.send("layout"), "layout\t2:22\t2:17\n");
    fs::write(root.join("a"), b"x").unwrap();
    assert_eq!(client.send("refresh\ta"), "refreshed\t1\t0\t1\n");
    assert_eq!(client.send("layout"), "layout\t3:11\t1:9\n");
    let expected = ["a", "b", "c", "d"]
        .map(|n| format!("{}:1\n", root.join(n).display()))
        .concat();
    for mut c in [client, control] {
        c.check_tree("count\tx", 4, expected.as_bytes());
        c.finish(false);
    }
    let mut mapped = Client::spawn(root.clone(), &["--tree", "--mmap"]);
    assert!(mapped.send("refresh").starts_with("error\t"));
    mapped.check_tree("count\tx", 4, expected.as_bytes());
    mapped.finish(false);
    for n in ["a", "b", "c", "d"] {
        fs::remove_file(root.join(n)).unwrap();
    }
    fs::remove_dir(root).unwrap();
}

#[test]
fn index_tracks_replaced_files() {
    let root = std::env::temp_dir().join(format!("spite-index-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("sample");
    fs::write(&path, b"before").unwrap();
    let mut c = Client::spawn(
        root.clone(),
        &["--tree", "--trigram-index", "--cache-lines"],
    );
    c.check_tree("lines\tafter", 0, b"");
    fs::write(&path, b"after").unwrap();
    assert_eq!(c.send("refresh\tsample"), "refreshed\t1\t0\t5\n");
    let result = format!("{}:after\n", path.display());
    c.check_tree("lines\tafter", 1, result.as_bytes());
    c.check_tree("lines\t^after$", 1, result.as_bytes());
    c.check_tree("lines\tbefore", 0, b"");
    c.finish(false);
    fs::remove_file(path).unwrap();
    fs::remove_dir(root).unwrap();
}
