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
        let name = format!("b8-test-{}", std::process::id());
        let path = std::env::temp_dir().join(&name);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("a"), b"a\n").unwrap();
        let mut child = Command::new(EXE)
            .args([&format!("--serve={name}"), "--cache-counts", "-j4"])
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
