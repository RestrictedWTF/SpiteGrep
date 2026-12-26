use engine::{Backend, Query, Strategy};
use std::io::{self, Read};

const L: &str = "ERROR|WARN";
const R: &str = "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}";

struct Pieces<'a>(&'a [u8], usize);
impl Read for Pieces<'_> {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        let n = dst.len().min(self.1);
        self.0.read(&mut dst[..n])
    }
}

fn oracle(pattern: &str, src: &[u8]) -> Vec<Vec<u8>> {
    let re = regex::bytes::Regex::new(pattern).unwrap();
    src.split_inclusive(|&b| b == b'\n')
        .filter_map(|s| {
            let line = s.strip_suffix(b"\n").unwrap_or(s);
            re.is_match(line).then(|| line.to_vec())
        })
        .collect()
}

fn check(pattern: &str, src: &[u8], widths: &[usize]) {
    let expected = oracle(pattern, src);
    for backend in ["scalar", "archmage", "ispc", "highway"] {
        let Some(be) = Backend::select(backend) else {
            continue;
        };
        for st in [
            Strategy::Auto,
            Strategy::First,
            Strategy::Trigram,
            Strategy::Sparse,
            Strategy::Fused,
            Strategy::Filtered,
            Strategy::Reference,
        ] {
            let q = Query::new(pattern, be, st).unwrap();
            if st == Strategy::Sparse && pattern == L {
                assert_eq!(q.kind(), "literals");
            }
            if st == Strategy::Sparse && pattern == R {
                assert_eq!(q.kind(), "ordered");
            }
            if !expected.is_empty() {
                assert!(engine::Signature::build(src).candidate(&q));
            }
            for &width in widths {
                assert_eq!(q.count(src).unwrap() as usize, expected.len());
                let mut lines = Vec::new();
                let emit = |line: &[u8]| {
                    lines.push(line.to_vec());
                    Ok(())
                };
                let count = if width == 0 {
                    q.search(src, emit)
                } else {
                    q.stream(Pieces(src, width), emit)
                }
                .unwrap();
                assert_eq!(
                    count,
                    expected.len() as u64,
                    "{backend} {st:?} {width} {pattern}"
                );
                assert_eq!(lines, expected, "{backend} {st:?} {width} {pattern}");
            }
        }
    }
}

#[test]
fn edges() {
    let data=b"\nER WA ERROR ERROR WARN\r\nWARN\0\nER\nROR\nsvc-10 ms=800 svc-00 ms=911\nms=999 svc-00 ms=8 bad ms=877\nsvc-00\xc3\xa9ms=997\nsvc-01\xffms=980\nsvc-15ms=900\nsvc-16 ms=810\nms=820 svc-02\nsvc-11ms=8000\nWARNING";
    for p in [
        L,
        R,
        "",
        "^$",
        "(?i)warn",
        "ERR|WA",
        "[0-9]+",
        "(?:aa|bb).*z[12]",
        "svc-.*ms=[89]?",
        "foo.*bar[23]",
        "(?-u:\\xFF)",
    ] {
        check(p, data, &[0, 1, 2, 7, 31, 64, 255]);
        check(p, b"", &[0, 1]);
    }
}

#[test]
fn boundaries() {
    let mut input = vec![];
    for i in 0..64 {
        let len = input.len() + 32768 - input.len() % 32768;
        input.resize(len - 32 + i, b'.');
        input.extend_from_slice(b"ERROR WARN svc-07 ms=8x svc-10 ms=898\n");
    }
    input.extend_from_slice(&b"ER ERROR WA WARN svc-11 ms=999 ".repeat(25000));
    for p in [L, R] {
        check(p, &input, &[0, 65535, 262144]);
    }
}

#[test]
fn held_out() {
    let mut data = vec![];
    for i in 0..7000 {
        let first = if i % 3 == 0 { "limit=899" } else { "lim=340" };
        let key = if i % 2 == 0 { "client-A" } else { "client-B" };
        let end = if i % 7 == 0 {
            "limit=8no limit=800"
        } else {
            "limit=530"
        };
        data.extend_from_slice(format!("{first} {key}{} {end} BEGINNING END\n", i % 10).as_bytes());
    }
    for p in [
        "BEGIN|END",
        "BEGINNING|END",
        "BEGIN[A-Z]+",
        "BEGINNING",
        "(?:abc|client)-[AB][0-9] limit=",
        "limit=[0-9]+ BEGINNING",
        "BEGINS|END",
        "client-(A[1-5]|B[3-8]).*limit=[78][0-9]{2}",
        "client-[A-Z][0-9].*limit=[56][0-9]{2}",
    ] {
        check(p, &data, &[0, 1023]);
    }
}

#[test]
fn adaptive_literals() {
    let mut data = b"PPP Py PyErr_ PyErr_SetStuff PyErr_Formatter\n".repeat(1200);
    for len in 0..=70 {
        data.extend(vec![b'a'; len]);
        data.extend_from_slice(b"PyErr_SetString PyErr_Format\nalpha_xyz alpha_extra\n");
    }
    data.extend_from_slice(b"PyErr_Format");
    for p in [
        "PyErr_SetString|PyErr_Format",
        "alpha_xyz|alpha_extra",
        "PyErr_|PyErr_Format",
        "aaaaZ|PQP",
        "aa|aaaaa",
    ] {
        check(p, &data, &[0, 511, 512, 513, 1024, 4093]);
    }
}

#[test]
fn mandatory_trigrams() {
    let mut src = vec![];
    for i in 0..132 {
        src.extend(vec![b'a'; i]);
        src.extend_from_slice(b"\xffabcxyz abcxyz\nabc09x\nz\xc3\xa9a\n");
    }
    src.extend_from_slice(b"abcxyz");
    for p in [
        "abcxyz",
        "abc[0-9]+x$",
        "abc",
        "absent",
        "a{3}abc",
        "éa",
        "aaa",
        "(?:abcxyz)?xyz",
        "(?i)ABc",
        "aa\\nbb",
    ] {
        check(p, &src, &[0, 31, 129]);
    }
    check(&"a".repeat(65), &src, &[0, 17]);
    let query = Query::new("abcdef", Backend::default(), Strategy::Auto).unwrap();
    assert!(!engine::Signature::build(b"").candidate(&query));
}

#[test]
fn exact_count_long_and_dense() {
    let mut data = b"abc abc abc\n\nabc-X \xc3\xa9\n".to_vec();
    data.extend(b"abc".repeat(10000));
    data.extend_from_slice(b"\nabc-X abc\r\nabc X");
    for p in [
        "abc", "abc-X", "abc X", r"abc.X", r"abc\W", "^abc", "abc|xyz",
    ] {
        check(p, &data, &[0, 256, 4096]);
    }
}

#[test]
fn simple_alternatives_verify_after_false_prefixes() {
    for n in [2, 3, 8, 32, 33, 256, 257] {
        let a = "a".repeat(n);
        let b = "b".repeat(n);
        let source = format!("aa!bb!{b}\r\naa!bb!{a}\n{a}{b}\naa!bb!\n{a}");
        check(&format!("{a}|{b}"), source.as_bytes(), &[0, 17, 257]);
    }
    for p in [
        "aa|ba",
        "aaa|aaa",
        "aa|ab|bb",
        "a|bbb",
        "aa|",
        "|bb",
        "aa|b+",
        r"aa\|bb",
        "(?i)aa|bb",
        "aa|b.b",
        "ab-c|de f",
    ] {
        check(p, b"ab-c\nAA\nabbaa\xff\nxaabb\nbxb\naa|bb\nde f", &[0, 6]);
    }
}
