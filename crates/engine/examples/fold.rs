use engine::{Backend, Query, Strategy};
use std::{env, fs, hint::black_box, time::Instant};

fn main() {
    let path = env::args().nth(1).unwrap();
    let rounds: i32 = env::args().nth(2).unwrap().parse().unwrap();
    let log = fs::read(path).unwrap();
    let dense = b"aaaaAaaaaaAAAAAAAAAAAaaaAaaaaAaaaAaAaaaaaaaAaaaAAaaAaaA\n".repeat(65536);
    let reject = b"abcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabcabc\n".repeat(65536);
    let unicode = "Ski slope: Kilo and ſki\n".repeat(131072);
    println!("case,arm,round,bytes,hits,ns");
    for (name, input, pattern) in [
        ("fold", &log[..], "(?i)error"),
        ("absent", &log, "(?i)not-in-this-log"),
        ("long", &log, "(?i)level=error svc"),
        ("frequent", &log, "(?i)info"),
        ("fold_two", &log, "(?i)ms"),
        ("literal", &log, "ERROR"),
        ("short", &log, "ms"),
        ("two", &log, "zz"),
        ("one", &log, "q"),
        ("dense", &dense, "(?i)aa"),
        ("repeat", &dense, "(?i)aaaaaaaa"),
        ("reject", &reject, "(?i)acaba"),
        ("unicode", unicode.as_bytes(), "(?i)ski"),
    ] {
        let a = Query::new(pattern, Backend::default(), Strategy::Auto).unwrap();
        let b = Query::new(pattern, Backend::Scalar, Strategy::Auto).unwrap();
        let r = Query::new(pattern, Backend::Scalar, Strategy::Reference).unwrap();
        let n = r.count(input).unwrap();
        let mut pairs = [("auto", &a), ("control", &b)];
        for (_, q) in pairs {
            assert_eq!(q.count(input).unwrap(), n, "{name}");
        }
        for i in -3..rounds {
            pairs.reverse();
            for (arm, q) in pairs {
                let start = Instant::now();
                let got = q.count(black_box(input)).unwrap();
                let ns = start.elapsed().as_nanos();
                assert_eq!(got, n);
                println!("{name},{arm},{i},{},{n},{ns}", input.len());
            }
        }
    }
}
