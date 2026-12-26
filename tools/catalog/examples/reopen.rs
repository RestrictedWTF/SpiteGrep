use catalog::Mapping;
use engine::{Backend, Query, Strategy};
use std::{env, fs, io, path::Path, time::Instant};

fn main() -> io::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let root = Path::new(&args[1]);
    let source = root.join("index.sgx");
    let saved = root.join("index.sgp");
    let rounds = args[2].parse::<usize>().unwrap();
    let q = Query::new(&args[3], Backend::default(), Strategy::Auto).unwrap();
    let docs = catalog::read(&root.join("src"))?;
    let mut expected = vec![];
    let mut hits = 0;
    for doc in &docs {
        for line in doc.data.split(|&c| c == 10) {
            if args[3]
                .split('|')
                .any(|p| memchr::memmem::find(line, p.as_bytes()).is_some())
            {
                hits += 1;
                expected.extend_from_slice(doc.name.as_bytes());
                expected.push(b':');
                expected.extend_from_slice(line);
                expected.push(10);
            }
        }
    }
    assert!(hits > 0);
    drop(docs);
    println!(
        "round,arm,source_ns,attach_ns,first_ns,total_ns,heap,terms,hits,bytes,archive,sidecar"
    );
    for i in 0..rounds {
        for j in 0..2 {
            let mapped = (i + j) % 2 == 0;
            let t = Instant::now();
            let a = Mapping::open(&source)?;
            let cat = a.validate()?;
            let source_ns = t.elapsed().as_nanos();
            let file;
            let mut words = if mapped {
                file = Mapping::open(&saved)?;
                file.postings(&cat)?
            } else {
                cat.words()?
            };
            let attach = t.elapsed().as_nanos();
            let mut out = Vec::new();
            let n = words.lines_into(&cat.snapshot(), &q, &mut out)?;
            let total = t.elapsed().as_nanos();
            assert_eq!(n, hits);
            assert!(out == expected);
            println!(
                "{i},{},{source_ns},{},{},{total},{},{},{hits},{},{},{}",
                if mapped { "mapped" } else { "rebuilt" },
                attach - source_ns,
                total - attach,
                words.allocated_bytes(),
                words.term_count(),
                out.len(),
                fs::metadata(&source)?.len(),
                fs::metadata(&saved)?.len()
            );
        }
    }
    Ok(())
}
