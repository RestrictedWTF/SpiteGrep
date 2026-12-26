use engine::{Backend, Query, Strategy};
use std::{hint::black_box, time::Instant};

fn run(q: &Query, src: &[u8], times: u64) -> u64 {
    let start = Instant::now();
    for _ in 0..times {
        black_box(q.search(black_box(src), |_| Ok(())).unwrap());
    }
    start.elapsed().as_nanos() as u64
}

fn main() {
    let src = std::fs::read("target/log50m.txt").unwrap();
    let mut seed = 20261226_u64;
    println!("query,round,slot,arm,iterations,ns");
    for (id, p, count) in [
        ("L", "ERROR|WARN", 50029),
        ("R", "svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}", 28166),
    ] {
        let mut arms = vec![];
        let reference = Query::new(p, Backend::Scalar, Strategy::Reference).unwrap();
        let mut expected = vec![];
        assert_eq!(
            reference
                .search(&src, |s| {
                    expected.push(s.to_vec());
                    Ok(())
                })
                .unwrap(),
            count
        );
        for (name, st, label) in [
            ("archmage", Strategy::Sparse, "archmage"),
            ("archmage", Strategy::Fused, "fused"),
            ("ispc", Strategy::Sparse, "ispc"),
            ("highway", Strategy::Sparse, "highway"),
            ("archmage", Strategy::Filtered, "filtered"),
            ("archmage", Strategy::Reference, "regex"),
            ("archmage", Strategy::Sparse, "control"),
        ] {
            let query = Query::new(
                p,
                Backend::select(name).expect("build with --features native"),
                st,
            )
            .unwrap();
            let mut it = expected.iter();
            assert_eq!(
                query
                    .search(&src, |s| {
                        assert_eq!(s, it.next().unwrap());
                        Ok(())
                    })
                    .unwrap(),
                count
            );
            assert!(it.next().is_none());
            if st == Strategy::Sparse {
                assert_eq!(query.kind(), if id == "R" { "ordered" } else { "literals" });
            }
            let ns = run(&query, &src, 3);
            arms.push((label, query, 75_000_000_u64.div_ceil(ns)));
        }
        for round in -5..30 {
            for i in (1..arms.len()).rev() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                arms.swap(i, seed as usize % (i + 1));
            }
            for (slot, (label, q, reps)) in arms.iter().enumerate() {
                let ns = run(q, &src, *reps);
                println!("{id},{round},{slot},{label},{reps},{ns}");
            }
        }
    }
}
