use catalog::{Document, Mapping, View, Words};
use engine::{Backend, Query, Strategy};
use memchr::memmem::Finder;
use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Write},
    path::Path,
    time::Instant,
};
use xxhash_rust::xxh3::xxh3_128;

fn expected(docs: &[Document], pattern: &str) -> (u64, Vec<u8>) {
    let keys = pattern
        .split('|')
        .map(|s| Finder::new(s.as_bytes()))
        .collect::<Vec<_>>();
    let found = |src: &[u8]| keys.iter().any(|k| k.find(src).is_some());
    let mut lines = 0;
    let mut out = Vec::new();
    for doc in docs {
        if !found(&doc.data) {
            continue;
        }
        for line in doc.data.split(|&b| b == 10) {
            if found(line) {
                lines += 1;
                out.extend_from_slice(doc.name.as_bytes());
                out.push(b':');
                out.extend_from_slice(line);
                out.push(b'\n');
            }
        }
    }
    (lines, out)
}

fn patterns(docs: &[Document], n: usize) -> Vec<(&'static str, String)> {
    let names = docs
        .iter()
        .flat_map(|d| d.data.split(|b| !b.is_ascii_alphanumeric() && *b != b'_'))
        .filter(|s| (10..=48).contains(&s.len()) && s[0].is_ascii_alphabetic())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|s| std::str::from_utf8(s).unwrap())
        .collect::<Vec<_>>();
    let mut seed = 301991u32;
    let mut pick = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        names[(seed as usize) % names.len()]
    };
    let mut used = BTreeSet::new();
    let mut output = Vec::new();
    assert!(names.len() > n * 4);
    for i in 0..4 * n {
        let mut attempts = 0;
        let (label, value) = loop {
            attempts += 1;
            assert!(attempts <= names.len());
            let a = pick();
            let (label, value) = match i % 4 {
                0 => ("whole", a.to_owned()),
                1 => ("inside", a[2..a.len() - 2].to_string()),
                2 => ("miss", format!("{a}__sg_not_here_{i}")),
                _ => ("union", format!("{a}|{}", pick())),
            };
            if used.insert(value.clone()) {
                break (label, value);
            }
        };
        output.push((label, value));
    }
    output
}

struct Runner<'a> {
    index: Words<'a>,
    ids: Vec<usize>,
    output: Vec<u8>,
    csv: fs::File,
}

impl Runner<'_> {
    fn sample(
        &mut self,
        view: &View,
        case: &str,
        pattern: &str,
        i: i32,
        answer: &(u64, Vec<u8>),
        planned: Option<&Query>,
    ) -> io::Result<()> {
        for pos in 0..4 {
            let cycle = if planned.is_some() { i + 4 } else { i / 4 };
            let id = ([0, 1, 3, 2][pos] + cycle as usize) % 4;
            let line = !id.is_multiple_of(2);
            let words = id >= 2;
            let mode = if line { "lines" } else { "count" };
            let arm = if words { "postings" } else { "rows" };
            self.output.clear();
            let clock = Instant::now();
            let made;
            let query = if let Some(q) = planned {
                q
            } else {
                made = Query::new(pattern, Backend::default(), Strategy::Auto).unwrap();
                &made
            };
            let hits = match (words, line) {
                (false, false) => view.count(query, &mut self.ids)?,
                (false, true) => view.lines(query, &mut self.ids, &mut self.output)?,
                (true, false) => self.index.count(view, query)?,
                (true, true) => self.index.lines_into(view, query, &mut self.output)?,
            };
            let ns = clock.elapsed().as_nanos();
            assert_eq!(hits, answer.0, "{case} {i} {pattern}");
            if line {
                assert!(self.output == answer.1, "{case} {i} {pattern}");
            }
            writeln!(
                self.csv,
                "{case},{arm},{mode},{i},{pos},{hits},{},{ns}",
                answer.1.len()
            )?;
        }
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let args = env::args().collect::<Vec<_>>();
    let root = Path::new(&args[1]);
    let archive = Path::new(&args[2]);
    let folder = Path::new(&args[3]);
    let n = args[4].parse::<usize>().unwrap();
    let rounds = args[5].parse::<i32>().unwrap();
    fs::create_dir_all(folder)?;
    let mut docs = catalog::read(root)?;
    let patterns = patterns(&docs, n);
    let digest = xxh3_128(
        patterns
            .iter()
            .map(|(_, p)| p.as_str())
            .collect::<Vec<_>>()
            .join("\n")
            .as_bytes(),
    );
    let map = Mapping::open(archive)?;
    let catalog = map.validate()?;
    assert_eq!(catalog.reconcile(&docs)?.unindexed(), 0);
    let snapshot = catalog.snapshot();
    let saved = args
        .get(6)
        .map(|p| Mapping::open(Path::new(p)))
        .transpose()?;
    let begin = Instant::now();
    let index = if let Some(file) = &saved {
        file.postings(&catalog)?
    } else {
        catalog.words()?
    };
    let elapsed = begin.elapsed().as_nanos();
    let facts = format!(
        "terms,allocation_bytes,build_ns,distinct,query_digest\n{},{},{elapsed},{},{digest:032x}\n",
        index.term_count(),
        index.allocated_bytes(),
        patterns.len()
    );
    print!("{facts}");
    fs::write(folder.join("build.csv"), facts)?;
    let mut csv = fs::File::create(folder.join("times.csv"))?;
    writeln!(csv, "case,arm,mode,round,slot,hits,bytes,ns")?;
    let mut runner = Runner {
        index,
        output: vec![],
        ids: vec![],
        csv,
    };
    let tests = match root.file_name().unwrap().to_str().unwrap() {
        "cpython" => [
            ("absent", "PyErr_NoSuchSymbol_SG"),
            ("rare", "PyErr_SetExcInfo"),
            ("symbol", "PyErr_SetString"),
            ("pair", "PyErr_SetString|PyErr_Format"),
            ("common", "return"),
        ],
        "blood" => [
            ("absent", "BirNoSuchSymbolSG"),
            ("rare", "BirWire"),
            ("symbol", "BirInst"),
            ("pair", "BirInst|BirBlock"),
            ("common", "BirType"),
        ],
        _ => panic!("unknown tree"),
    };
    for (name, p) in tests {
        let answer = expected(&docs, p);
        let query = Query::new(p, Backend::default(), Strategy::Auto).unwrap();
        for i in -4..rounds {
            runner.sample(&snapshot, name, p, i, &answer, Some(&query))?;
        }
        println!("{name} {}", answer.0);
    }
    let pair = tests[3].1;
    for (label, p) in [("changed", pair), ("insert", "AddedSymbol")] {
        let edit = docs
            .iter_mut()
            .find(|d| d.data.len() >= 4096 && d.data.len() < 8192)
            .unwrap();
        edit.data[..p.len()].copy_from_slice(p.as_bytes());
        if label == "insert" {
            docs.pop();
            docs.push(Document {
                name: "zzzz_added.rs".into(),
                data: b"AddedSymbol\nAddedSymbol".to_vec(),
            });
            docs.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        }
        let live = catalog.reconcile(&docs)?;
        assert!(live.unindexed() > 0);
        let answer = expected(&docs, p);
        let q = Query::new(p, Backend::default(), Strategy::Auto).unwrap();
        for i in -4..rounds {
            runner.sample(&live, label, p, i, &answer, Some(&q))?;
        }
    }
    drop(docs);
    let docs = catalog::read(root)?;
    for (i, (label, p)) in patterns.into_iter().enumerate() {
        let answer = expected(&docs, &p);
        if label == "miss" {
            assert_eq!(answer.0, 0);
        } else {
            assert!(answer.0 > 0);
        }
        runner.sample(&snapshot, label, &p, i as i32, &answer, None)?;
        if i % 128 == 127 {
            println!("{} queries checked", i + 1);
        }
    }
    Ok(())
}
