use engine::{Backend, Query, Signature, Strategy};
use std::io;

fn lines(q: &Query, bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut got = vec![];
    let n = q
        .search(bytes, |line| {
            got.push(line.to_vec());
            Ok(())
        })
        .unwrap();
    assert_eq!(got.len() as u64, n);
    assert_eq!(q.count(bytes).unwrap(), n);
    got
}

#[test]
fn mixed_alphabets_and_boundaries() {
    let patterns = [
        "a",
        "ab",
        "Aa",
        "(?i)as",
        "(?i)kilo",
        "(?i)ms",
        "(?i)@a",
        "(?i)a:b",
        "(?i)ABC",
        "(?i)foo_bar",
        "(?i)level=error svc",
        "(?i)ö",
        "(?i)err.r",
        "(?i)ß",
        "(?i)ä|bb",
    ];
    let mut buf = Vec::new();
    for i in 0..70 {
        buf.extend(std::iter::repeat_n(b'a', i));
        buf.extend_from_slice(b"ab\nAS ms A:b Kilo FOO_bar ERROR sVc LEVEL=error SVC\nABC\n@A\n");
    }
    for suffix in [&b"abc"[..], b"ab\xff\n", "maſs aſ Kilo Ö ß ẞ\nä".as_bytes()] {
        let mut bytes = buf.clone();
        bytes.extend_from_slice(suffix);
        let sig = Signature::build(&bytes);
        for pat in patterns {
            let r = Query::new(pat, Backend::Scalar, Strategy::Reference).unwrap();
            let auto = Query::new(pat, Backend::default(), Strategy::Auto).unwrap();
            for input in [
                &bytes[..],
                &bytes[bytes.len() - 280..],
                &bytes[..0],
                &bytes[..1],
            ] {
                let expected = lines(&r, input);
                assert_eq!(lines(&auto, input), expected, "{pat:?}");
                if !expected.is_empty() {
                    assert!(sig.candidate(&auto));
                }
            }
        }
    }
}

#[test]
fn fold_stops_on_write_error() {
    let q = Query::new("(?i)error", Backend::default(), Strategy::Auto).unwrap();
    let mut seen = 0;
    let e = q
        .search(b"ERROR ERROR\nerror\n", |_| {
            seen += 1;
            Err(io::ErrorKind::BrokenPipe.into())
        })
        .unwrap_err();
    assert_eq!(seen, 1);
    assert_eq!(e.kind(), io::ErrorKind::BrokenPipe);
}
