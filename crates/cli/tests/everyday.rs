use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Output, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "spite-b23-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn put(&self, path: &str, data: impl AsRef<[u8]>) {
        let p = self.0.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, data).unwrap();
    }

    fn run(&self, args: &[&str], data: &[u8]) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_spitegrep"))
            .args(args)
            .current_dir(&self.0)
            .env_remove("RIPGREP_CONFIG_PATH")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        if !data.is_empty() {
            child.stdin.take().unwrap().write_all(data).unwrap();
        }
        child.wait_with_output().unwrap()
    }

    fn check(&self, args: &[&str], data: &[u8], expected: impl AsRef<[u8]>) {
        let r = self.run(args, data);
        assert_eq!(
            r.status.code(),
            Some(0),
            "{args:?}: {}",
            String::from_utf8_lossy(&r.stderr)
        );
        assert!(r.stderr.is_empty());
        assert_eq!(r.stdout, expected.as_ref(), "{args:?}");
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn layered_rules_and_overrides() {
    let f = Fixture::new();
    f.put(".git/info/exclude", b"excluded\n");
    f.put(".gitignore", b"*.log\nignored/\n");
    f.put(".ignore", b"one.rs\n");
    f.put(".rgignore", b"two.rs\n");
    f.put("src/.gitignore", b"!unignored.log\n");
    for name in [
        "excluded",
        "src/gone.log",
        "src/unignored.log",
        "src/one.rs",
        "src/two.rs",
        "src/ok.rs",
        "src/.private",
        "ignored/skip.rs",
        "src/ok.C",
    ] {
        f.put(name, b"hit\n");
    }
    f.check(
        &["--files"],
        b"",
        b"src\\ok.C\nsrc\\ok.rs\nsrc\\unignored.log\n",
    );
    f.check(
        &["-g", "*.rs", "-g", "!one.rs", "hit", "src"],
        b"",
        b"src\\ok.rs:hit\nsrc\\two.rs:hit\n",
    );
    f.check(&["--iglob=*.c", "--files", "src"], b"", b"src\\ok.C\n");
    f.check(&["-t", "rust", "hit", "src"], b"", b"src\\ok.rs:hit\n");
    f.check(
        &["--files", "--hidden", "-g", "*.private", "src"],
        b"",
        b"src\\.private\n",
    );
    f.check(
        &["-u", "--files", "-trust", "src"],
        b"",
        b"src\\ok.rs\nsrc\\one.rs\nsrc\\two.rs\n",
    );
    f.check(&["hit", "src/one.rs"], b"", b"hit\n");
}

#[test]
fn configured_filters() {
    let f = Fixture::new();
    f.put("d/a.dat", b"x\n");
    f.put("d/b.dat", b"xyz\n");
    f.put("d/sub/c.dat", b"x");
    f.put("omit", b"b.dat\n");
    f.check(
        &["--files", "--ignore-file", "omit", "--max-depth=1", "d"],
        b"",
        b"d\\a.dat\n",
    );
    f.check(
        &[
            "--files",
            "--max-filesize",
            "2",
            "--path-separator",
            "/",
            "-0",
            "d",
        ],
        b"",
        b"d/a.dat\0d/sub/c.dat\0",
    );
    f.check(
        &["--type-add", "data:*.dat", "-tdata", "-l", "xyz", "d"],
        b"",
        b"d\\b.dat\n",
    );
}

#[test]
fn explicit_and_discovered_nul() {
    let f = Fixture::new();
    f.put("d/bin", b"hit\nabc\0hit");
    f.put("d/text", b"hit");
    for jobs in ["-j1", "-j4"] {
        f.check(&[jobs, "hit", "d"], b"", b"d\\text:hit\n");
        f.check(
            &[jobs, "--binary", "hit", "d"],
            b"",
            b"d\\bin: binary file matches (found \"\\0\" byte around offset 7)\nd\\text:hit\n",
        );
        f.check(&[jobs, "-a", "hit", "d/bin"], b"", b"hit\nabc\0hit\n");
    }
    f.check(
        &["--mmap", "hit", "d/bin"],
        b"",
        b"binary file matches (found \"\\0\" byte around offset 7)\n",
    );
    f.check(
        &["-nH", "hit", "-"],
        b"hit\nabc\0hit",
        b"<stdin>: binary file matches (found \"\\0\" byte around offset 7)\n",
    );
    f.check(&["-c", "hit"], b"hit\0hit", b"2\n");
    f.check(&["--null-data", "hit"], b"hit\0hit", b"hit\0hit\0");
    f.check(&["-a", "-n", "hit"], b"\xef\xbb\xbfhit\n", b"1:hit\n");
}

#[test]
fn smart_case_and_regex_modes() {
    let f = Fixture::new();
    let text = "λ\nΛ\nword λ\nß\nFoo\nfOo\nfoo\n";
    f.check(&["-iwn", "Λ"], text.as_bytes(), "1:λ\n2:Λ\n3:word λ\n");
    f.check(&["-Sc", "foo"], text.as_bytes(), b"3\n");
    f.check(&["-Sc", "Foo"], text.as_bytes(), b"1\n");
    f.check(&["-Fi", "a.b"], b"A.B\naxb\n", b"A.B\n");
    f.check(&["-i", "K"], "K\nK\nk\n".as_bytes(), "K\nK\nk\n");
    f.check(
        &["-i", "--no-unicode", "K"],
        "K\nK\nk\n".as_bytes(),
        b"K\nk\n",
    );
    f.check(&["-i", "-s", "Foo"], text.as_bytes(), b"Foo\n");
    f.check(&["--crlf", "foo$"], b"foo\r\n", b"foo\r\n");
    f.check(&["-U", "foo\\nbar"], b"foo\nbar\n", b"foo\nbar\n");
}

#[test]
fn formatted_records() {
    let f = Fixture::new();
    f.put("a", b"miss\nhi hi\nlast\n");
    f.put("b", b"hi\n");
    f.check(&["-no", "--column", "hi", "a"], b"", b"2:1:hi\n2:4:hi\n");
    f.check(&["-bno", "hi", "a"], b"", b"2:5:hi\n2:8:hi\n");
    f.check(&["--count-matches", "hi", "a"], b"", b"2\n");
    f.check(&["-Hn0", "hi", "a"], b"", b"a\x002:hi hi\n");
    f.check(
        &["-nC1", "hi", "a", "b"],
        b"",
        b"a-1-miss\na:2:hi hi\na-3-last\n--\nb:1:hi\n",
    );
    f.check(&["--heading", "hi", "a", "b"], b"", b"a\nhi hi\n\nb\nhi\n");
    f.check(
        &["-vm1", "-C1", "-n", "hi"],
        b"hi\nmiss\nmiss\nlast\n",
        b"1-hi\n2:miss\n3-miss\n",
    );
    f.check(&["-r", "<$1>", "(hi)", "a"], b"", b"<hi> <hi>\n");
    f.check(&["--files-without-match", "miss", "a", "b"], b"", b"b\n");
    f.check(&["-l0", "-e", "hi", "-e", "miss", "a", "b"], b"", b"a\0b\0");
    f.check(&["-q", "hi", "a"], b"", b"");
    f.put("patterns", b"miss\nlast\n");
    f.check(&["-f", "patterns", "a"], b"", b"miss\nlast\n");
}

#[test]
fn json_and_errors() {
    let f = Fixture::new();
    let result = f.run(&["--json", "hi"], b"hi hi\nmiss\n");
    let records: Vec<serde_json::Value> = String::from_utf8(result.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(records.len(), 4);
    assert_eq!(records[1]["data"]["submatches"][1]["start"], 3);
    assert_eq!(records[3]["data"]["stats"]["matches"], 2);
    for args in [
        &["--glob"][..],
        &["--type", "unknown___test", "hi"],
        &["--glob", "[", "test"],
        &["-j", "100", "hi"],
        &["--session", "-i", "."],
    ] {
        assert_eq!(f.run(args, b"").status.code(), Some(2), "{args:?}");
    }
    let no = f.run(&["--include-zero", "-c", "hi"], b"miss\n");
    assert_eq!(no.status.code(), Some(1));
    assert_eq!(no.stdout, b"0\n");
}

#[test]
fn scheduler_equivalence() {
    let f = Fixture::new();
    f.put("src/.ignore", b"*.tmp\n");
    for path in [
        "src/a.rs",
        "src/a.tmp",
        "src/b.txt",
        "src/c/x.rs",
        "src/c/a.tmp",
        "src/c/y.txt",
        "src/d.rs",
    ] {
        f.put(path, b"aa\nhit\nhit\n");
    }
    for mode in ["static", "queue", "walk", "feed"] {
        for threads in ["-j1", "-j4"] {
            let schedule = format!("--schedule={mode}");
            f.check(
                &[&schedule, threads, "-g", "*.rs", "-c", "hit", "src"],
                b"",
                b"src\\a.rs:2\nsrc\\c\\x.rs:2\nsrc\\d.rs:2\n",
            );
            f.check(
                &[&schedule, threads, "--files", "src"],
                b"",
                b"src\\a.rs\nsrc\\b.txt\nsrc\\c\\x.rs\nsrc\\c\\y.txt\nsrc\\d.rs\n",
            );
            f.check(&[&schedule, threads, "-q", "hit", "src"], b"", b"");
        }
    }
}

#[test]
fn library_walk_sees_files_and_rules_change() {
    use spitegrep::PathOptions;
    let f = Fixture::new();
    f.put("lib/.ignore", b"*.txt\n");
    f.put("lib/code/a.rs", "α\nKilo\n".as_bytes());
    f.put("lib/b.txt", b"Kilo\n");
    f.put("lib/.secret", b"Kilo\n");
    let root = f.0.join("lib");
    let file = root.join("code").join("a.rs");
    let mut p = PathOptions::default();
    p.ignore_case = true;
    p.numbered = true;
    let mut buf = vec![];
    assert!(p.search(&root, "kilo", &mut buf).unwrap());
    assert_eq!(buf, format!("{}:2:Kilo\n", file.display()).as_bytes());
    f.put("lib/code/a.rs", b"changed\n");
    buf.clear();
    assert!(!p.search(&root, "kilo", &mut buf).unwrap());
    assert!(buf.is_empty());
    f.put("lib/.ignore", b"");
    p.count = true;
    assert!(p.search(&root, "kilo", &mut buf).unwrap());
    assert_eq!(
        buf,
        format!("{}:1\n", root.join("b.txt").display()).as_bytes()
    );
    p.globs = vec!["/code/*.rs".into()];
    buf.clear();
    assert!(p.search(&root, "changed", &mut buf).unwrap());
    assert_eq!(buf, format!("{}:1\n", file.display()).as_bytes());
    assert!(p.search("-", "", &mut buf).is_err());
    assert!(p.search(&root, "[", &mut buf).is_err());
    p.workers = 65;
    assert!(p.search(&root, "ok", &mut buf).is_err());
}
