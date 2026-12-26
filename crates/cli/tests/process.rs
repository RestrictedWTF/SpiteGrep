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
    let lines = invoke(&["--strategy=fused", "ERROR|WARN", "-"], bytes);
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
