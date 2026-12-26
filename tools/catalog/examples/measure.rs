use catalog::{Document, Mapping, View};
use engine::{Backend, Query, Signature, Strategy};
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
    time::Instant,
};

fn verify(docs: &[Document], pattern: &str) -> io::Result<(u64, Vec<u8>)> {
    let q = Query::new(pattern, Backend::Scalar, Strategy::Reference).unwrap();
    let mut out = vec![];
    let mut total = 0;
    for d in docs {
        total += q.search(&d.data, |line| {
            out.extend_from_slice(d.name.as_bytes());
            out.push(b':');
            out.extend_from_slice(line);
            out.push(b'\n');
            Ok(())
        })?;
    }
    Ok((total, out))
}

fn compare(
    docs: &[Document],
    sigs: &[Signature],
    view: &View,
    query: &Query,
    mode: usize,
    ids: &mut Vec<usize>,
) -> io::Result<(u64, u128, u128)> {
    let begin = Instant::now();
    match mode {
        0 => {
            ids.clear();
            ids.extend(0..docs.len());
        }
        1 => {
            ids.clear();
            ids.extend(
                sigs.iter()
                    .enumerate()
                    .filter_map(|(i, s)| s.candidate(query).then_some(i)),
            );
        }
        _ => view.candidates(query, ids),
    }
    let filter_ns = begin.elapsed().as_nanos();
    let clock = Instant::now();
    let count = if mode < 2 {
        let mut total = 0;
        for (i, doc) in docs.iter().enumerate() {
            if mode == 0 || sigs[i].candidate(query) {
                total += query.count(&doc.data)?;
            }
        }
        total
    } else {
        view.count(query, ids)?
    };
    Ok((count, filter_ns, clock.elapsed().as_nanos()))
}

fn lines(
    docs: &[Document],
    sigs: &[Signature],
    view: &View,
    query: &Query,
    mode: usize,
    ids: &mut Vec<usize>,
    buf: &mut Vec<u8>,
) -> io::Result<u64> {
    buf.clear();
    if mode >= 2 {
        return view.lines(query, ids, buf);
    }
    let mut total = 0;
    for (i, d) in docs.iter().enumerate() {
        if mode == 1 && !sigs[i].candidate(query) {
            continue;
        }
        total += query.search(&d.data, |line| {
            buf.write_all(d.name.as_bytes())?;
            buf.write_all(b":")?;
            buf.write_all(line)?;
            buf.write_all(b"\n")
        })?;
    }
    Ok(total)
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let root = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    let bits = args[3].parse::<u8>().unwrap();
    let rounds = args[4].parse::<i32>().unwrap();
    fs::create_dir_all(output)?;
    let path = output.join("index.sgx");
    let clock = Instant::now();
    let docs = catalog::read(root)?;
    let load_ns = clock.elapsed().as_nanos();
    let size: usize = docs.iter().map(|d| d.data.len()).sum();
    let clock = Instant::now();
    let sigs: Vec<_> = docs.iter().map(|d| Signature::build(&d.data)).collect();
    let sig_ns = clock.elapsed().as_nanos();
    let owned = docs
        .iter()
        .map(|d| Document {
            name: d.name.clone(),
            data: d.data.clone(),
        })
        .collect();
    let clock = Instant::now();
    catalog::create(&path, owned, bits)?;
    let create_ns = clock.elapsed().as_nanos();
    let archive_bytes = fs::metadata(&path)?.len();
    fs::write(
        output.join("build.csv"),
        format!(
            "files,bytes,bits,archive_bytes,read_ns,signature_ns,create_ns\n{},{size},{bits},{archive_bytes},{load_ns},{sig_ns},{create_ns}\n",
            docs.len()
        ),
    )?;

    let patterns = match root.file_name().unwrap().to_str().unwrap() {
        "cpython" => [
            ("absent", "PyErr_NoSuchSymbol_SG"),
            ("rare", "PyErr_SetExcInfo"),
            ("symbol", "PyErr_SetString"),
            ("pair", "PyErr_SetString|PyErr_Format"),
            ("common", "return"),
            ("regex", r"PyErr_[A-Za-z]+String\("),
            ("folded", "(?i)pyerr_setstring"),
        ],
        "blood" => [
            ("absent", "BirNoSuchSymbolSG"),
            ("rare", "BirWire"),
            ("symbol", "BirInst"),
            ("pair", "BirInst|BirBlock"),
            ("common", "pub fn"),
            ("regex", r"Bir[A-Za-z]+Block"),
            ("folded", "(?i)birinst"),
        ],
        _ => panic!("unknown corpus"),
    };
    let pattern = patterns[2].1;
    let q = Query::new(pattern, Backend::default(), Strategy::Auto).unwrap();
    let truth = verify(&docs, pattern)?.0;
    let mut reopen = fs::File::create(output.join("reopen.csv"))?;
    writeln!(
        reopen,
        "round,map_ns,validate_ns,snapshot_ns,query_ns,reconcile_ns,live_ns"
    )?;
    let mut ids = vec![];
    for i in -2..rounds {
        let clock = Instant::now();
        let map = Mapping::open(&path)?;
        let t0 = clock.elapsed().as_nanos();
        let index = map.validate()?;
        let t1 = clock.elapsed().as_nanos();
        let snapshot = index.snapshot();
        let t2 = clock.elapsed().as_nanos();
        let n = snapshot.count(&q, &mut ids)?;
        let t3 = clock.elapsed().as_nanos();
        let current = index.reconcile(&docs)?;
        let t4 = clock.elapsed().as_nanos();
        let m = current.count(&q, &mut ids)?;
        let t5 = clock.elapsed().as_nanos();
        assert_eq!((n, m, current.unindexed()), (truth, truth, 0));
        writeln!(
            reopen,
            "{i},{t0},{},{},{},{},{}",
            t1 - t0,
            t2 - t1,
            t3 - t2,
            t4 - t3,
            t5 - t4
        )?;
    }
    let map = Mapping::open(&path)?;
    let index = map.validate()?;
    let snapshot = index.snapshot();
    let live = index.reconcile(&docs)?;
    let mut out = fs::File::create(output.join("search.csv"))?;
    writeln!(
        out,
        "case,arm,round,candidates,hits,bytes,filter_ns,count_ns,lines_ns"
    )?;
    for (name, pattern) in patterns {
        let query = Query::new(pattern, Backend::default(), Strategy::Auto).unwrap();
        let (hits, expected) = verify(&docs, pattern)?;
        let mut buf = Vec::with_capacity(expected.len());
        for r in -2..rounds {
            for i in 0..4 {
                let mode = ((r + 2) as usize + i) % 4;
                let label = ["all", "signature", "snapshot", "live"][mode];
                let view = if mode == 3 { &live } else { &snapshot };
                let (n, filter_ns, count_ns) = compare(&docs, &sigs, view, &query, mode, &mut ids)?;
                assert_eq!(n, hits, "{name} {label}");
                let candidates = ids.len();
                let clock = Instant::now();
                let actual = lines(&docs, &sigs, view, &query, mode, &mut ids, &mut buf)?;
                let lines_ns = clock.elapsed().as_nanos();
                assert_eq!(actual, hits);
                assert!(buf == expected, "{name} {label}");
                writeln!(
                    out,
                    "{name},{label},{r},{candidates},{n},{},{filter_ns},{count_ns},{lines_ns}",
                    buf.len()
                )?;
            }
        }
        println!("{} {bits} {name} {hits}", root.display());
    }
    Ok(())
}
