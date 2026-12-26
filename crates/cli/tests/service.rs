use std::{
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Output, Stdio},
};

const EXE: &str = env!("CARGO_BIN_EXE_spitegrep");

struct Server {
    name: String,
    child: Child,
    path: PathBuf,
}

impl Server {
    fn start() -> Self {
        Self::with_options("base", &[])
    }

    fn with_options(tag: &str, options: &[&str]) -> Self {
        let name = format!("b9-{tag}-{}", std::process::id());
        let path = std::env::temp_dir().join(&name);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("a"), b"a\n").unwrap();
        let mut child = Command::new(EXE)
            .args([&format!("--serve={name}"), "--cache-counts", "-j4"])
            .args(options)
            .arg(&path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut ready = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut ready)
            .unwrap();
        assert_eq!(ready, "ready\n");
        Self { name, child, path }
    }

    fn invoke(&self, args: &[&str]) -> Output {
        Command::new(EXE)
            .arg(format!("--connect={}", self.name))
            .args(args)
            .output()
            .unwrap()
    }

    fn check(&self, args: &[&str], status: i32, expected: &[u8]) {
        let out = self.invoke(args);
        assert_eq!(out.status.code(), Some(status), "{:?}", out.stderr);
        assert_eq!(out.stderr.is_empty(), status != 2);
        assert!(out.stdout == expected);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        for file in ["a", "b"] {
            let _ = fs::remove_file(self.path.join(file));
        }
        let _ = fs::remove_dir(&self.path);
    }
}

#[test]
fn independent_clients_share_one_snapshot() {
    let mut server = Server::start();
    let a = server.path.join("a");
    let b = server.path.join("b");
    let count = format!("{}:1\n", a.display());
    server.check(&["-c", "a"], 0, count.as_bytes());
    fs::write(&a, b"b\n").unwrap();
    server.check(&["--cached", "-c", "a"], 0, count.as_bytes());
    server.check(&["--changed=a", "-c", "a"], 1, b"");
    server.check(&["-c", "b"], 0, count.as_bytes());
    server.check(&["-c", "("], 2, b"");
    server.check(&["--changed=..\\a", "-c", "b"], 2, b"");
    server.check(&["--changed=absent", "-c", "b"], 2, b"");
    server.check(&["--cached", "--changed=a", "b"], 2, b"");
    fs::write(&b, b"b\nb\n").unwrap();
    server.check(
        &["-c", "b"],
        0,
        format!("{count}{}:2\n", b.display()).as_bytes(),
    );
    fs::remove_file(&b).unwrap();
    server.check(&["-c", "b"], 0, count.as_bytes());
    for i in 0..12 {
        server.check(&["--cached", "-c", &format!("bad{i}")], 1, b"");
    }
    server.check(&["--cached", "-c", "b"], 0, count.as_bytes());
    let mut data = vec![b'b'; 275000];
    data.extend_from_slice(b"\xff\0");
    fs::write(&a, &data).unwrap();
    let mut expected = format!("{}:", a.display()).into_bytes();
    expected.extend_from_slice(&data);
    expected.push(10);
    server.check(&["b"], 0, &expected);
    let second = Command::new(EXE)
        .arg(format!("--serve={}", server.name))
        .arg(&server.path)
        .output()
        .unwrap();
    assert_eq!(second.status.code(), Some(2));
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| server.check(&["--cached", "-c", "b"], 0, count.as_bytes()));
        }
    });
    server.check(&["--stop"], 0, b"");
    assert!(server.child.wait().unwrap().success());
    server.check(&["-c", "b"], 2, b"");
}

#[test]
fn invalid_service_flags() {
    for args in [
        vec!["--connect=bad/name", "x"],
        vec!["--cached", "x"],
        vec!["--cache-lines", "x"],
        vec!["--watch", "x"],
        vec!["--session", "--tree", "--mmap", "--watch", "."],
        vec!["--serve=test", "--cache-lines", "--cache-mib=0", "."],
        vec!["--serve=test", "--cache-mib=12", "."],
        vec!["--cache-counts", "x"],
        vec!["--schedule=bytes", "x"],
        vec!["--serve=test", "--mmap", "."],
        vec!["--serve=test", "--session", "."],
    ] {
        let out = Command::new(EXE).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn watch_tracks_contents_membership_and_retries() {
    use std::os::windows::fs::OpenOptionsExt;
    let server = Server::with_options("events", &["--cache-lines"]);
    let a = server.path.join("a");
    let b = server.path.join("b");
    let nested = server.path.join("sub");
    let c = nested.join("c");
    let ask = |request: &str, expected: &[(&PathBuf, &str)]| {
        let mut out = vec![];
        let n = ipc::request(&server.name, request, &mut out).unwrap();
        let bytes = expected
            .iter()
            .map(|(p, text)| format!("{}:{text}\n", p.display()))
            .collect::<String>();
        assert_eq!(out, bytes.as_bytes());
        assert_eq!(n, expected.len() as u64);
    };
    let lines = "auto\tlines\t[axy]";
    ask(lines, &[(&a, "a")]);
    let stamp = fs::metadata(&a).unwrap().modified().unwrap();
    fs::write(&a, b"x\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&a)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    ask("lines\t[axy]", &[(&a, "a")]);
    ask(lines, &[(&a, "x")]);
    ask("auto\tcount\tx", &[(&a, "1")]);
    fs::write(&b, b"y\n").unwrap();
    fs::rename(&b, &a).unwrap();
    ask(lines, &[(&a, "y")]);
    ask("auto\tcount\tx", &[]);
    fs::create_dir(&nested).unwrap();
    fs::write(&c, b"ax\n").unwrap();
    fs::write(&b, b"b\n").unwrap();
    ask(lines, &[(&a, "y"), (&c, "ax")]);
    fs::write(&a, b"z").unwrap();
    fs::write(&b, b"xxy\n").unwrap();
    ask(lines, &[(&b, "xxy"), (&c, "ax")]);
    fs::write(&a, b"ay\n").unwrap();
    let guard = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&a)
        .unwrap();
    assert!(ipc::request(&server.name, lines, Vec::new()).is_err());
    ask("lines\t[axy]", &[(&b, "xxy"), (&c, "ax")]);
    drop(guard);
    ask(lines, &[(&a, "ay"), (&b, "xxy"), (&c, "ax")]);
    fs::remove_file(&b).unwrap();
    fs::rename(&c, &b).unwrap();
    fs::remove_dir(&nested).unwrap();
    ask(lines, &[(&a, "ay"), (&b, "ax")]);
    fs::remove_file(&a).unwrap();
    fs::remove_file(&b).unwrap();
    ask(lines, &[]);
}

#[test]
fn oversized_lines_remain_complete() {
    let server = Server::with_options("large", &["--cache-lines", "--cache-mib=1"]);
    let path = server.path.join("a");
    for size in [5, 1_100_000, 1_100_000, 7] {
        let bytes = vec![b'a'; size];
        fs::write(&path, &bytes).unwrap();
        let mut expected = format!("{}:", path.display()).into_bytes();
        expected.extend(bytes);
        expected.push(10);
        for _ in 0..2 {
            let mut data = vec![];
            assert_eq!(
                ipc::request(&server.name, "auto\tlines\ta", &mut data).unwrap(),
                1
            );
            assert_eq!(data.len(), expected.len());
            assert!(data == expected);
        }
    }
}
