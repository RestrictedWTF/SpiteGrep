use engine::{Backend, Query, Strategy};
use scan::Probe;
use std::{path::Path, time::Instant};

fn collect(path: &Path, files: &mut Vec<Vec<u8>>) {
    if path.is_dir() {
        let mut entries: Vec<_> = path
            .read_dir()
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for p in entries {
            collect(&p, files);
        }
    } else {
        files.push(std::fs::read(path).unwrap());
    }
}

fn main() {
    let be = Backend::select("archmage").unwrap();
    let Backend::Archmage(token) = be else {
        unreachable!()
    };
    let root = Path::new("target/b4/trees");
    println!("case,arm,round,ns,lines,candidates,first_chunks,paired_chunks,shared_chunks");
    for (case, pattern, path, expected) in [
        (
            "pythonL",
            "PyErr_SetString|PyErr_Format",
            root.join("python"),
            4898,
        ),
        ("cppL", "HWY_API|HWY_INLINE", root.join("cpp"), 9798),
        ("rustL", "Result|Option", root.join("rust"), 1110),
        ("L", "ERROR|WARN", "target/log50m.txt".into(), 50029),
    ] {
        let mut files = vec![];
        collect(&path, &mut files);
        let mut buf = vec![0; 256 * 1024];
        let (a, b) = pattern.split_once('|').unwrap();
        let (a, b) = (a.as_bytes(), b.as_bytes());
        let mut arms = vec![];
        for (label, strategy) in [("auto", Strategy::Auto), ("first", Strategy::First)] {
            let q = Query::new(pattern, be, strategy).unwrap();
            assert_eq!(q.kind(), "literals");
            let mut candidates = 0u64;
            let mut modes = [0u64; 3];
            let mut lines = 0;
            for file in &files {
                let mut data = file.as_slice();
                while !data.is_empty() {
                    let len = data.len().min(buf.len());
                    let end = memchr::memrchr(10, &data[..len]).map_or(len, |p| p + 1);
                    assert!(end == data.len() || data[end - 1] == 10);
                    let part = &data[..end];
                    let probe = if strategy == Strategy::First {
                        Probe::First([a[0], b[0]])
                    } else {
                        Probe::choose(part, a, b)
                    };
                    let index = match probe {
                        Probe::First(_) => 0,
                        Probe::Pair(_, _, key) if key[..2] == key[2..] => 2,
                        _ => 1,
                    };
                    modes[index] += 1;
                    probe
                        .visit(token, part, |_| {
                            candidates += 1;
                            Ok::<_, ()>(())
                        })
                        .unwrap();
                    lines += q.count(part).unwrap();
                    data = &data[end..];
                }
            }
            assert_eq!(lines, expected);
            arms.push((label, q, candidates, modes));
        }
        for r in -5..30i32 {
            if r % 2 == 0 {
                arms.reverse();
            }
            for (label, q, candidates, [first, paired, shared]) in &arms {
                let start = Instant::now();
                let mut count = 0;
                for file in &files {
                    count += q
                        .buffered::<true>(file.as_slice(), &mut buf, |_| Ok(()))
                        .unwrap();
                }
                let ns = start.elapsed().as_nanos();
                assert_eq!(count, expected);
                assert_eq!(buf.len(), 256 * 1024);
                println!("{case},{label},{r},{ns},{count},{candidates},{first},{paired},{shared}");
            }
        }
    }
}
