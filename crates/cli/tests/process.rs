use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_spitegrep"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if !input.is_empty() {
        child.stdin.take().unwrap().write_all(input).unwrap();
    }
    child.wait_with_output().unwrap()
}

#[test]
fn matching_lines() {
    let bytes = b"WARN ERROR\r\nER\nWARN\0";
    let lines = invoke(&["-a", "--strategy=fused", "ERROR|WARN", "-"], bytes);
    assert!(lines.status.success());
    assert!(lines.stderr.is_empty());
    assert_eq!(lines.stdout, b"WARN ERROR\r\nWARN\0\n");
    let count = invoke(&["-c", "--backend=scalar", "ERROR|WARN"], bytes);
    assert!(count.status.success());
    assert_eq!(count.stdout, b"2\n");
    let dash = invoke(&["--", "-x"], b"-x\n");
    assert_eq!(dash.stdout, b"-x\n");
}

#[test]
fn no_match_and_errors() {
    let none = invoke(&["-c", "missing"], b"hello\n");
    assert_eq!(none.status.code(), Some(1));
    assert!(none.stdout.is_empty() && none.stderr.is_empty());
    for args in [["--backend=missing", "x"], ["--", "("], ["--unknown", "x"]] {
        let error = invoke(&args, b"");
        assert_eq!(error.status.code(), Some(2));
        assert!(error.stdout.is_empty() && !error.stderr.is_empty());
    }
}

#[test]
fn splits_and_tree_order() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("spitegrep-test-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let nested = root.join("sub");
    fs::create_dir(&nested).unwrap();
    let first = root.join("a.txt");
    let second = nested.join("b.txt");
    let mut data = b"miss\nWARN ERROR\n".repeat(5000);
    data.extend(vec![b'x'; 300000]);
    data.extend_from_slice(b"ERROR\nWARN");
    fs::write(&first, &data).unwrap();
    fs::write(&second, b"WARN").unwrap();
    fs::write(root.join(".hidden"), b"ERROR").unwrap();
    fs::write(root.join("empty"), b"").unwrap();
    let file = first.to_str().unwrap();
    let baseline = invoke(&["--strategy=regex", "ERROR|WARN", file], b"");
    assert!(baseline.status.success());
    for option in ["-j2", "-j4", "-j16", "--mmap", "--buffer-kib=1"] {
        let lines = invoke(&[option, "ERROR|WARN", file], b"");
        assert!(lines.status.success());
        assert_eq!(lines.stdout, baseline.stdout);
        let count = invoke(&[option, "-c", "ERROR|WARN", file], b"");
        assert_eq!(count.stdout, b"5002\n");
    }
    for workers in ["-j1", "-j4"] {
        let tree = root.to_str().unwrap();
        let counts = invoke(&[workers, "-c", "ERROR|WARN", tree], b"");
        assert_eq!(
            counts.stdout,
            format!("{file}:5002\n{}:1\n", second.display()).as_bytes()
        );
        let lines = invoke(&[workers, "^WARN$", tree], b"");
        assert_eq!(
            lines.stdout,
            format!("{file}:WARN\n{}:WARN\n", second.display()).as_bytes()
        );
    }
    for path in [first, second, root.join(".hidden"), root.join("empty")] {
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(nested).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn queue_matches_serial_order() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("spitegrep-many-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let tree = root.to_str().unwrap();
    assert_eq!(invoke(&["-j8", "abc", tree], b"").status.code(), Some(1));
    let mut paths = Vec::new();
    for i in (0..63).rev() {
        let path = root.join(format!("test-{i}-é.txt"));
        let text = match i % 4 {
            0 => b"ERROR x WARN\n".repeat(i * 124),
            1 => b"nothing\n".to_vec(),
            2 => b"WARN".to_vec(),
            _ => b"ERROR\0\n\n".to_vec(),
        };
        fs::write(&path, text).unwrap();
        paths.push(path);
    }
    for flag in ["-a", "-c"] {
        let expected = invoke(&["-j1", flag, "ERROR|WARN", tree], b"");
        assert!(expected.status.success());
        assert_eq!(
            expected.stdout,
            invoke(&[flag, "ERROR|WARN", tree], b"").stdout
        );
        for schedule in ["--schedule=queue", "--schedule=static"] {
            for jobs in ["-j2", "-j4", "-j8"] {
                let found = invoke(&[jobs, schedule, flag, "ERROR|WARN", tree], b"");
                assert!(found.status.success());
                assert_eq!(expected.stdout, found.stdout);
            }
        }
    }
    for path in paths {
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(root).unwrap();
}

#[test]
fn automatic_file_and_active_writer() {
    use std::fs;
    let path = std::env::temp_dir().join(format!("spite-big-{}", std::process::id()));
    let name = path.to_str().unwrap();
    let mut data = b"long lines\n".repeat(900000);
    data.extend_from_slice(b"abc\nabcDEF abc\nabc");
    fs::write(&path, data).unwrap();
    assert_eq!(
        invoke(&["abc", name], b"").stdout,
        b"abc\nabcDEF abc\nabc\n"
    );
    let handle = fs::File::options().write(true).open(&path).unwrap();
    assert_eq!(invoke(&["-c", "abc", name], b"").stdout, b"3\n");
    drop(handle);
    fs::remove_file(&path).unwrap();
    assert_eq!(
        invoke(&["--trigram-index", "abc"], b"").status.code(),
        Some(2)
    );
}

#[test]
fn numbered_lines() {
    let mut data = b"\nabc\r\nabc abc\n".to_vec();
    data.extend(vec![b'x'; 3000]);
    data.extend_from_slice(b"\n\nabc");
    let r = invoke(&["--buffer-kib=1", "-n", "abc"], &data);
    assert_eq!(r.stdout, b"2:abc\r\n3:abc abc\n6:abc\n");
    assert_eq!(invoke(&["--line-number", "^$"], &data).stdout, b"1:\n5:\n");
    assert_eq!(invoke(&["-n", "-c", "abc"], &data).stdout, b"3\n");
    let root = std::env::temp_dir().join(format!("spite-n-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    std::fs::write(&a, b"\nabc").unwrap();
    std::fs::write(&b, b"abc\n").unwrap();
    let r = invoke(&["-n", "-j2", "abc", root.to_str().unwrap()], b"");
    assert_eq!(
        r.stdout,
        format!("{}:2:abc\n{}:1:abc\n", a.display(), b.display()).as_bytes()
    );
    assert_eq!(
        invoke(&["-n", "--mmap", "abc", a.to_str().unwrap()], b"").stdout,
        b"2:abc\n"
    );
    for p in [a, b] {
        std::fs::remove_file(p).unwrap();
    }
    std::fs::remove_dir(root).unwrap();
}
