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
