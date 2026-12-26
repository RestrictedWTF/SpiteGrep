use catalog::{Document, Mapping, create};
use engine::{Backend, Query, Strategy};
use std::{fs, path::PathBuf};

struct Fixture(PathBuf);

impl Fixture {
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!("sg-catalog-{}-{label}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn doc(id: usize, data: &[u8]) -> Document {
    Document {
        name: format!("files/{id:06}.rs"),
        data: data.to_vec(),
    }
}

fn check(words: &mut catalog::Words, view: &catalog::View, docs: &[Document]) {
    for pattern in [
        "",
        "a",
        "aa",
        "β",
        "Foo",
        "bar|Foo",
        "(?i)foo",
        "Kilo",
        "^start",
        "XYZ|no-such-thing",
        "abc.*xyz",
        r"abc[A-Z][0-9].*xyz[0-9]",
        "(?i)kilo",
        "(?-u)\\xFF",
        "A[1-8]",
        "archiveNEW",
        "changedABC",
        "step_273",
        "abcde",
        "aaa",
        "aaaa",
        "aaaaaa|aaab",
        "abcdeZ|abcdeY",
        "abcdeZ|abcdeZ",
        "abcdeY",
        "deY_1",
        "absent",
        "abcdeZ",
        "abcdeY|aaa",
    ] {
        let q = Query::new(pattern, Backend::default(), Strategy::Auto).unwrap();
        let verifier = Query::new(pattern, Backend::Scalar, Strategy::Reference).unwrap();
        let mut bytes = Vec::new();
        let mut n = 0;
        let mut selected = vec![];
        for (i, d) in docs.iter().enumerate() {
            let found = verifier
                .search(&d.data, |line| {
                    bytes.extend_from_slice(d.name.as_bytes());
                    bytes.push(b':');
                    bytes.extend_from_slice(line);
                    bytes.push(10);
                    Ok(())
                })
                .unwrap();
            n += found;
            if found != 0 {
                selected.push(i);
            }
        }
        let mut ids = vec![];
        assert_eq!(view.count(&q, &mut ids).unwrap(), n, "{pattern}");
        assert!(ids.windows(2).all(|p| p[0] < p[1]));
        assert!(selected.iter().all(|i| ids.binary_search(i).is_ok()));
        let mut actual = vec![];
        assert_eq!(view.lines(&q, &mut ids, &mut actual).unwrap(), n);
        assert_eq!(actual, bytes, "{pattern}");
        assert_eq!(words.count(view, &q).unwrap(), n, "{pattern}");
        assert_eq!(words.lines_into(view, &q, &mut actual).unwrap(), n);
        assert_eq!(actual, bytes, "{pattern}");
    }
}

#[test]
fn snapshot_and_changed_ordinals() {
    let f = Fixture::new("edits");
    let mut seed = 0x3141592u32;
    for size in [0, 1, 2, 63, 64, 65, 127, 128, 129, 313] {
        let make = |seed: &mut u32| {
            (0..size)
                .map(|i| {
                    let mut bytes = Vec::new();
                    for _ in 0..i % 99 {
                        *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        bytes.push((*seed >> 24) as u8);
                    }
                    if i % 7 == 0 {
                        bytes.extend_from_slice("abcC1..xyz3\nKilo β\nstart Foo".as_bytes());
                    }
                    if i % 5 == 0 {
                        bytes.extend_from_slice(b"\xff\0bar\n");
                    }
                    bytes.extend_from_slice(format!("\nstep_{i}").as_bytes());
                    doc(2 * i, &bytes)
                })
                .collect::<Vec<_>>()
        };
        let mut again = seed;
        let path = f.0.join(size.to_string());
        create(&path, make(&mut seed), 10).unwrap();
        let map = Mapping::open(&path).unwrap();
        let index = map.validate().unwrap();
        let mut live = make(&mut again);
        let mut words = index.words().unwrap();
        check(&mut words, &index.snapshot(), &live);
        let same = index.reconcile(&live).unwrap();
        assert_eq!(same.unindexed(), 0);
        check(&mut words, &same, &live);
        live.retain(|d| !d.name.ends_with("2.rs"));
        for d in live.iter_mut().step_by(5) {
            d.data = b"changedABC\nFoo".to_vec();
        }
        live.push(doc(1, b"archiveNEW\nFoo"));
        live.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        let changed = index.reconcile(&live).unwrap();
        assert!(changed.unindexed() > 0);
        check(&mut words, &changed, &live);
        check(&mut words, &index.reconcile(&[]).unwrap(), &[]);
    }
}

#[test]
fn corruption_and_same_size_rewrite() {
    let f = Fixture::new("validation");
    let path = f.0.join("test.sgx");
    assert!(create(&path, vec![doc(1, b""), doc(1, b"abc")], 16).is_err());
    assert!(create(&path, vec![], 9).is_err());
    create(&path, vec![doc(0, b"abc")], 14).unwrap();
    assert!(create(&path, vec![], 14).is_err());
    let original = fs::read(&path).unwrap();
    {
        let map = Mapping::open(&path).unwrap();
        assert!(fs::OpenOptions::new().write(true).open(&path).is_err());
        let index = map.validate().unwrap();
        let q = Query::new("Foo", Backend::default(), Strategy::Auto).unwrap();
        assert_eq!(index.snapshot().count(&q, &mut vec![]).unwrap(), 0);
        let live = [doc(0, b"Foo")];
        assert_eq!(
            index
                .reconcile(&live)
                .unwrap()
                .count(&q, &mut vec![])
                .unwrap(),
            1
        );
        assert!(index.reconcile(&[doc(2, b""), doc(1, b"")]).is_err());
    }
    for n in [0, 1, 16, 17, original.len() - 1] {
        fs::write(&path, &original[..n]).unwrap();
        if let Ok(m) = Mapping::open(&path) {
            assert!(m.validate().is_err());
        }
    }
    let mut corrupt = original;
    corrupt[34] ^= 1;
    fs::write(&path, &corrupt).unwrap();
    assert!(Mapping::open(&path).unwrap().validate().is_err());
    let mut bogus = vec![0u8; 128];
    bogus.extend_from_slice(&xxhash_rust::xxh3::xxh3_128(&bogus).to_le_bytes());
    fs::write(&path, &bogus).unwrap();
    assert!(Mapping::open(&path).unwrap().validate().is_err());
}

#[test]
fn cli_live_and_saved_are_distinct() {
    use std::process::Command;
    let f = Fixture::new("commands");
    let cwd = &f.0;
    let input = cwd.join("input");
    fs::create_dir(&input).unwrap();
    fs::write(input.join("x"), b"Foo\n").unwrap();
    fs::write(input.join("z"), b"Bar\n").unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_catalog"))
            .current_dir(cwd)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(!run(&["build", "input", "input/bad"]).status.success());
    assert!(run(&["build", "input", "save.sgx"]).status.success());
    assert!(!run(&["build", "input", "save.sgx"]).status.success());
    let stamp = fs::metadata(input.join("x")).unwrap().modified().unwrap();
    fs::write(input.join("x"), b"Bar\n").unwrap();
    fs::File::options()
        .write(true)
        .open(input.join("x"))
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    fs::remove_file(input.join("z")).unwrap();
    fs::write(input.join("a"), b"Bar\nBar\n").unwrap();
    for (args, expected) in [
        (vec!["snapshot-count", "save.sgx", "Bar"], &b"1\n"[..]),
        (vec!["snapshot-lines", "save.sgx", "Bar"], b"z:Bar\n"),
        (vec!["live-count", "save.sgx", "Bar", "input"], b"3\n"),
        (
            vec!["live-lines", "save.sgx", "Bar", "input"],
            b"a:Bar\na:Bar\nx:Bar\n",
        ),
        (vec!["live-count", "save.sgx", "Foo", "input"], b"0\n"),
    ] {
        let out = run(&args);
        assert!(out.status.success(), "{:?}", out.stderr);
        assert_eq!(out.stdout, expected);
    }
}

#[test]
fn dense_union_boundaries_and_foreign_view() {
    let f = Fixture::new("dense");
    let make = || {
        let mut data = Vec::new();
        for i in 0..8200 {
            data.extend_from_slice(b"ab\n\n\xff\0");
            if i % 2 == 0 {
                data.extend_from_slice(b"aaaaaaab abcdeZ abcdeZ\r\n");
            } else {
                data.extend_from_slice(b"abcdeY_1xabcdeZ aaaaaaaaaaa\n");
            }
        }
        vec![doc(1, b"abcdeY"), doc(3, &data), doc(5, b"abcdeZ\nFoo")]
    };
    let path = f.0.join("dense");
    create(&path, make(), 10).unwrap();
    let map = Mapping::open(&path).unwrap();
    let index = map.validate().unwrap();
    let mut words = index.words().unwrap();
    let mut docs = make();
    check(&mut words, &index.snapshot(), &docs);
    docs.remove(0);
    docs.insert(0, doc(2, b"abcdeZ"));
    docs.insert(2, doc(4, b"aaaaaa\nabcdeY"));
    docs[3] = doc(5, b"aaa");
    check(&mut words, &index.reconcile(&docs).unwrap(), &docs);
    let other = f.0.join("other");
    create(&other, vec![doc(0, b"aaa")], 10).unwrap();
    let second = Mapping::open(&other).unwrap();
    check(
        &mut words,
        &second.validate().unwrap().snapshot(),
        &[doc(0, b"aaa")],
    );
}

#[test]
fn repeated_requests_are_framed_and_independent() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let f = Fixture::new("pipe");
    let path = f.0.join("snapshot");
    create(&path, vec![doc(1, b"Foo\xff\0\r\nbar\nFoo bar\n")], 10).unwrap();
    for mode in ["rows", "words"] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_catalog"))
            .arg("snapshot-session")
            .arg(&path)
            .arg(mode)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(
            b"count\tFoo\nlines\tFoo|bar\r\ncount\tNone\nbad\nlines\t(\ncount\t(?i)FOO\nlines\tbar$\nquit\ncount\tFoo\n"
        ).unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        let body = b"files/000001.rs:Foo\xff\0\r\nfiles/000001.rs:bar\nfiles/000001.rs:Foo bar\n";
        let mut expected = format!("ready\n2\t0\n3\t{}\n", body.len()).into_bytes();
        expected.extend_from_slice(body);
        expected.extend_from_slice(b"0\t0\nerror\trequest\nerror\tpattern\n2\t0\n");
        let tail = b"files/000001.rs:bar\nfiles/000001.rs:Foo bar\n";
        expected.extend_from_slice(format!("2\t{}\n", tail.len()).as_bytes());
        expected.extend_from_slice(tail);
        assert_eq!(output.stdout, expected);
    }
}

#[test]
fn posting_generations_and_corruption() {
    use xxhash_rust::xxh3::xxh3_128;
    let f = Fixture::new("tables");
    let source = f.0.join("source");
    let posts = f.0.join("postings");
    let other = f.0.join("other");
    let make = || {
        vec![
            doc(1, b"abc abc\n\0\xff\nabc\nabcdeZ\n"),
            doc(3, b"foo abc\nabc"),
            doc(9, b"abcdeY"),
        ]
    };
    create(&source, make(), 10).unwrap();
    create(&other, vec![doc(0, b"abc")], 10).unwrap();
    let file = Mapping::open(&source).unwrap();
    let catalog = file.validate().unwrap();
    let built = catalog.words().unwrap();
    built.save(&posts).unwrap();
    assert!(built.save(&posts).is_err());
    let raw = fs::read(&posts).unwrap();
    {
        let map = Mapping::open(&posts).unwrap();
        assert!(map.validate().is_err());
        let m = Mapping::open(&other).unwrap();
        assert!(map.postings(&m.validate().unwrap()).is_err());
        assert!(file.postings(&catalog).is_err());
        let mut index = map.postings(&catalog).unwrap();
        assert!(index.allocated_bytes() < built.allocated_bytes());
        assert_eq!(index.term_count(), built.term_count());
        check(&mut index, &catalog.snapshot(), &make());
        let revision = vec![doc(1, b"bar Foo"), doc(2, b"ABC\nabcdeY")];
        check(
            &mut index,
            &catalog.reconcile(&revision).unwrap(),
            &revision,
        );
        assert!(fs::OpenOptions::new().write(true).open(&posts).is_err());
    }
    for n in [0, 8, 17, 55, 56, 72, raw.len() - 1] {
        fs::write(&posts, &raw[..n]).unwrap();
        if let Ok(map) = Mapping::open(&posts) {
            assert!(map.postings(&catalog).is_err());
        }
    }
    let mut corrupt = raw.clone();
    corrupt[50] ^= 1;
    fs::write(&posts, &corrupt).unwrap();
    assert!(Mapping::open(&posts).unwrap().postings(&catalog).is_err());
    let keys = u64::from_le_bytes(raw[24..32].try_into().unwrap()) as usize;
    let terms = u64::from_le_bytes(raw[32..40].try_into().unwrap()) as usize;
    let start = 56 + keys * 8;
    for pos in [
        0,
        8,
        24,
        32,
        40,
        48,
        56,
        start,
        start + 4,
        start + 12,
        start + 16,
        start + terms * 20,
        raw.len() - 20,
    ] {
        let mut bad = raw[..raw.len() - 16].to_vec();
        bad[pos..pos + 4].fill(255);
        bad.extend_from_slice(&xxh3_128(&bad).to_le_bytes());
        fs::write(&posts, &bad).unwrap();
        assert!(
            Mapping::open(&posts).unwrap().postings(&catalog).is_err(),
            "{pos}"
        );
    }
}

fn verify_live(live: &mut catalog::Watched, root: &std::path::Path, patterns: &[&str]) {
    let docs = catalog::read(root).unwrap();
    let mut out = vec![];
    for (id, p) in patterns.iter().enumerate() {
        let q = Query::new(p, Backend::default(), Strategy::Auto).unwrap();
        let slow = Query::new(p, Backend::Scalar, Strategy::Reference).unwrap();
        let mut expect = vec![];
        let mut count = 0;
        for doc in &docs {
            count += slow
                .search(&doc.data, |line| {
                    expect.extend_from_slice(doc.name.as_bytes());
                    expect.push(b':');
                    expect.extend_from_slice(line);
                    expect.push(10);
                    Ok(())
                })
                .unwrap();
        }
        assert_eq!(
            live.tracked(id, Some(&mut out)).unwrap(),
            count,
            "tracked {p}"
        );
        assert!(out == expect, "tracked {p}");
        assert_eq!(live.tracked(id, None).unwrap(), count);
        assert_eq!(
            live.lines_into(&q, &mut out).unwrap(),
            count,
            "uncached {p}"
        );
        assert!(out == expect, "uncached {p}");
        assert_eq!(live.count(&q).unwrap(), count);
    }
}

#[test]
fn watched_overlay_and_tracked_output() {
    let f = Fixture::new("live");
    let root = f.0.join("src");
    let sub = root.join("nested");
    fs::create_dir_all(&sub).unwrap();
    let file = sub.join("é");
    let mut base = b"a\n\nFoo bar\nabcdeZ\n\xff\0\r\n".repeat(900);
    base.extend_from_slice(&[b'a'; 8193]);
    base.extend_from_slice(b"bar");
    fs::write(&file, &base).unwrap();
    fs::write(root.join("z"), b"bar\nFoo").unwrap();
    let source = f.0.join("source");
    let posts = f.0.join("post");
    create(&source, catalog::read(&root).unwrap(), 10).unwrap();
    let map = Mapping::open(&source).unwrap();
    let catalog = map.validate().unwrap();
    catalog.words().unwrap().save(&posts).unwrap();
    let table = Mapping::open(&posts).unwrap();
    let pats = [
        "Foo",
        "Foo|bar",
        "abcdeZ",
        "(?i)foo",
        "(?-u)\\xFF",
        "^$",
        "a",
        "a.*bar",
        "AddedSymbol",
        "bar$",
        "aaab",
    ];
    let mut live = table.postings(&catalog).unwrap().watch(&root).unwrap();
    for (id, p) in pats.iter().enumerate() {
        assert_eq!(live.track(p).unwrap(), id);
    }
    assert!(live.track("[").is_err());
    assert!(live.tracked(100, None).is_err());
    for retain in [false, true] {
        live.retain_handles(retain);
        live.stream_copies(retain);
        for i in [0, 1, 4095, 4096, 4097, 8123, 16384, base.len() - 23] {
            let mut data = base.clone();
            data[i..i + 13].copy_from_slice(b"AddedSymbol\n\n");
            fs::write(&file, &data).unwrap();
            let r = live.refresh().unwrap();
            assert!(r.changed == 1 && !r.rescanned);
            verify_live(&mut live, &root, &pats);
        }
        let mut separated = base.clone();
        let stride = b"a\n\nFoo bar\nabcdeZ\n\xff\0\r\n".len();
        for n in 0..20 {
            let pos = (n * 39 + 1) * stride + 3;
            separated[pos..pos + 3].copy_from_slice(b"bar");
            if matches!(n, 1 | 14 | 15 | 19) {
                fs::write(&file, &separated).unwrap();
                verify_live(&mut live, &root, &pats);
            }
        }
        for n in [0, 1, 4096, 4097, 16000, base.len() - 1, base.len()] {
            fs::write(&file, &base[..n]).unwrap();
            verify_live(&mut live, &root, &pats);
        }
        fs::write(&file, b"Foo\nFoo\n").unwrap();
        live.refresh().unwrap();
        fs::write(&file, b"new\nbar\n").unwrap();
        fs::write(root.join("z"), b"AddedSymbol").unwrap();
        verify_live(&mut live, &root, &pats);
        fs::write(root.join("tmp"), &base).unwrap();
        fs::rename(root.join("tmp"), &file).unwrap();
        let r = live.refresh().unwrap();
        assert!(r.changed == 1 && !r.rescanned, "{r:?}");
        fs::write(&file, &base).unwrap();
        let r = live.refresh().unwrap();
        assert!(r.changed == 0 && !r.rescanned);
        verify_live(&mut live, &root, &pats);
        fs::write(root.join("a"), b"Foo\nAddedSymbol").unwrap();
        fs::remove_file(root.join("z")).unwrap();
        verify_live(&mut live, &root, &pats);
        fs::rename(&sub, root.join("moved")).unwrap();
        verify_live(&mut live, &root, &pats);
        fs::remove_file(root.join("a")).unwrap();
        fs::rename(root.join("moved"), &sub).unwrap();
        fs::write(root.join("z"), b"bar\nFoo").unwrap();
        live.resync().unwrap();
        verify_live(&mut live, &root, &pats);
        assert_eq!(live.unindexed(), 0);
    }
    drop(live);
    let stamp = fs::metadata(&file).unwrap().modified().unwrap();
    let mut altered = base.clone();
    altered[..3].copy_from_slice(b"Foo");
    fs::write(&file, altered).unwrap();
    fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    let mut live = table.postings(&catalog).unwrap().watch(&root).unwrap();
    assert_eq!(live.unindexed(), 1);
    for p in &pats {
        live.track(p).unwrap();
    }
    verify_live(&mut live, &root, &pats);
}

#[test]
fn live_protocol_uses_mapped_generation_and_handles_edits() {
    use std::{
        io::{BufRead, BufReader, Read, Write},
        process::{Command, Stdio},
    };
    let f = Fixture::new("wire");
    let root = f.0.join("root");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("x"), b"Foo\n").unwrap();
    let call = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_catalog"))
            .current_dir(&f.0)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(call(&["build", "root", "source"]).status.success());
    assert!(call(&["index", "source", "post"]).status.success());
    assert!(!call(&["index", "source", "post"]).status.success());
    assert!(
        !call(&["watch-session", "source", "post", "root", "typo"])
            .status
            .success()
    );
    for mode in ["watch-session", "mapped-session"] {
        fs::write(root.join("x"), b"Foo\n").unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_catalog"));
        cmd.current_dir(&f.0).args([mode, "source", "post"]);
        let live = mode == "watch-session";
        if live {
            cmd.args(["root", "retain"]);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut writer = child.stdin.take().unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line, "ready\n");
        let mut check = |request: &str, expected: &[u8]| {
            writeln!(writer, "{request}").unwrap();
            let mut buf = vec![0; expected.len()];
            reader.read_exact(&mut buf).unwrap();
            assert_eq!(buf, expected);
        };
        if live {
            check("track\t(", b"error\tpattern\n");
            check("track\tFoo", b"tracked\t0\n");
            check("track\tFoo", b"tracked\t0\n");
            check("track\tBar", b"tracked\t1\n");
        }
        check("lines\tFoo", b"1\t6\nx:Foo\n");
        fs::write(root.join("x"), b"Bar").unwrap();
        if live {
            check("lines\tBar", b"1\t6\nx:Bar\n");
            check("count\tFoo", b"0\t0\n");
            check("resync", b"ready\n");
            check("count\tBar", b"1\t0\n");
            check("clear", b"ready\n");
            check("lines\tBar", b"1\t6\nx:Bar\n");
        } else {
            check("lines\tFoo", b"1\t6\nx:Foo\n");
        }
        writeln!(writer, "quit").unwrap();
        assert!(child.wait().unwrap().success());
    }
}

#[test]
fn shared_tracks_versions_and_resets() {
    shared_protocol("retain");
}

#[test]
fn signaled_shared_tracks_versions_and_resets() {
    shared_protocol("signal");
}

#[test]
fn primed_shared_tracks_versions_and_resets() {
    shared_protocol("prime");
}

fn shared_protocol(policy: &str) {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    let f = Fixture::new(policy);
    let root = f.0.join("src");
    fs::create_dir(&root).unwrap();
    let file = root.join("x");
    fs::write(&file, b"Aaa\nBbb\n").unwrap();
    fs::write(root.join("y"), b"Aaa").unwrap();
    let source = f.0.join("index.sgx");
    let posts = f.0.join("index.sgp");
    create(&source, catalog::read(&root).unwrap(), 10).unwrap();
    let map = Mapping::open(&source).unwrap();
    map.validate()
        .unwrap()
        .words()
        .unwrap()
        .save(&posts)
        .unwrap();
    let name = format!("catalog-test-{policy}-{}", std::process::id());
    let mut child = Command::new(env!("CARGO_BIN_EXE_catalog"))
        .arg("serve")
        .env("SPITE_CATALOG_TIMELINE", f.0.join("host.csv"))
        .arg(&source)
        .arg(&posts)
        .arg(&root)
        .arg(&name)
        .arg(policy)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready, "ready\n");
    let result = std::panic::catch_unwind(|| {
        let mut client = ipc::Channel::burst(&name).unwrap();
        let mut lines = ipc::Lines::default();
        let mut alt = ipc::Lines::default();
        let mut output = vec![];
        let mut check = |entries: &mut ipc::Lines, p: &str, expected: &[u8]| {
            let stage = client
                .stage_copy(p, entries, std::mem::take(&mut output))
                .unwrap();
            assert_eq!(
                stage.matches(),
                memchr::memchr_iter(10, expected).count() as u64
            );
            output = stage.finish().bytes;
            assert_eq!(output, expected);
        };
        check(&mut lines, "Aaa", b"x:Aaa\ny:Aaa\n");
        check(&mut alt, "Aaa", b"x:Aaa\ny:Aaa\n");
        fs::write(&file, b"Bbb").unwrap();
        check(&mut lines, "Aaa", b"y:Aaa\n");
        check(&mut alt, "Aaa", b"y:Aaa\n");
        check(&mut alt, "Bbb", b"x:Bbb\n");
        fs::write(&file, b"Aaa").unwrap();
        check(&mut lines, "Aaa", b"x:Aaa\ny:Aaa\n");
        fs::write(root.join("tmp"), b"Bbb\nAaa!").unwrap();
        fs::rename(root.join("tmp"), &file).unwrap();
        check(&mut alt, "Bbb", b"x:Bbb\n");
        check(&mut lines, "Aaa", b"x:Aaa!\ny:Aaa\n");
        fs::remove_file(&file).unwrap();
        check(&mut lines, "Aaa", b"y:Aaa\n");
        check(&mut alt, "Bbb", b"");
        fs::write(root.join("a"), b"Aaa!\n").unwrap();
        check(&mut lines, "Aaa", b"a:Aaa!\ny:Aaa\n");
        client.request("resync").unwrap();
        client.update_lines("Aaa", &mut lines).unwrap();
        assert_eq!(lines.matches(), 2);
        drop(client);
        let mut other = ipc::Channel::parked(&name).unwrap();
        assert_eq!(other.update_lines("Aaa", &mut lines).unwrap(), 2);
        assert_eq!(other.update_lines("Aaa", &mut lines).unwrap(), 2);
        assert_eq!(lines.transferred(), 16);
        drop(other);
        let mut overlap = ipc::Channel::overlap(&name).unwrap();
        assert_eq!(overlap.update_lines("Aaa", &mut lines).unwrap(), 2);
        fs::write(root.join("y"), b"Aaa\nunrelated\n").unwrap();
        assert_eq!(overlap.update_lines("Aaa", &mut lines).unwrap(), 2);
        assert_eq!(lines.transferred(), 16);
        for i in 0..65 {
            assert_eq!(
                overlap
                    .update_lines(&format!("Absent_{i}"), &mut alt)
                    .unwrap(),
                0
            );
        }
        fs::write(root.join("y"), b"removed").unwrap();
        assert_eq!(overlap.update_lines("Aaa", &mut lines).unwrap(), 1);
        assert!(lines.transferred() > 16);
        lines.copy_into(&mut output);
        assert_eq!(output, b"a:Aaa!\n");
        let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while !overlap.server_sleeping() {
            assert!(std::time::Instant::now() < until, "listener failed to park");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        fs::write(root.join("y"), b"Aaa\nmiddle").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        fs::write(root.join("y"), b"Aaa\nAaa\n").unwrap();
        assert_eq!(overlap.update_lines("Aaa", &mut lines).unwrap(), 3);
        lines.copy_into(&mut output);
        assert_eq!(output, b"a:Aaa!\ny:Aaa\ny:Aaa\n");
        let y = root.join("y");
        for i in 0..48 {
            if i % 8 == 0 {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
                while !overlap.server_sleeping() {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "watcher failed to repark"
                    );
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            }
            if i % 7 == 0 {
                for j in 0..12 {
                    fs::write(&y, format!("Aaa tmp{j}")).unwrap();
                }
            }
            let last = format!("Aaa {i:02}\n");
            fs::write(&y, &last).unwrap();
            output.clear();
            #[cfg(feature = "phases")]
            let begin = ipc::timing::now();
            let stage = overlap.stage_copy("Aaa", &mut lines, output).unwrap();
            #[cfg(feature = "phases")]
            {
                let sent = ipc::timing::submission();
                assert!([begin, sent.begin, sent.end, sent.sent, ipc::timing::now()].is_sorted());
            }
            assert_eq!(stage.matches(), 2);
            output = stage.finish().bytes;
            assert_eq!(output, format!("a:Aaa!\ny:{last}").as_bytes());
        }
        let mut expected = String::from("a:Aaa!\ny:Aaa 47\n");
        for i in 0..10 {
            fs::write(root.join(format!("z{i}")), b"empty").unwrap();
        }
        overlap.request("resync").unwrap();
        for i in 0..10 {
            fs::write(root.join(format!("z{i}")), b"Aaa!!").unwrap();
            expected.push_str(&format!("z{i}:Aaa!!\n"));
            let answer = overlap
                .stage_window("Aaa", &mut lines, output)
                .unwrap()
                .finish();
            assert_eq!(answer.bytes(), expected.as_bytes());
            output = answer.recycle();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        fs::write(root.join("new"), b"Aaa??").unwrap();
        fs::rename(root.join("new"), root.join("z9")).unwrap();
        let answer = overlap
            .stage_window("Aaa", &mut lines, output)
            .unwrap()
            .finish();
        assert_eq!(
            answer.bytes(),
            expected.replace("z9:Aaa!!", "z9:Aaa??").as_bytes()
        );
    });
    if let Err(e) = result {
        let _ = child.kill();
        let _ = child.wait();
        std::panic::resume_unwind(e);
    }
    ipc::request(&name, "stop", std::io::sink()).unwrap();
    assert!(child.wait().unwrap().success());
    let path = f.0.join("host.csv");
    #[cfg(not(feature = "phases"))]
    assert!(!path.exists());
    #[cfg(feature = "phases")]
    {
        let csv = fs::read_to_string(path).unwrap();
        assert!(csv.lines().count() > 65);
        let mut arms = 0;
        let mut arrivals = 0;
        let mut probes = 0;
        for (i, row) in csv.lines().skip(1).enumerate() {
            let nums = row
                .split(',')
                .map(|v| v.parse::<u64>().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(nums.len(), 38);
            if nums[23] == 0 {
                assert_eq!(nums[36], 0);
            }
            assert!(nums[34] >= nums[35]);
            if nums[15] != 0 {
                assert!(nums[35] > 0);
            }
            assert!(0 < nums[30] && nums[30] <= nums[4]);
            assert!(nums[24] <= nums[25] && nums[25] <= nums[30]);
            assert_eq!(nums[27] == 0, nums[28] == 0 && nums[29] == 0);
            assert!(nums[28] <= nums[29] && nums[29] <= nums[30]);
            assert!(nums[31] + nums[32] + nums[15] <= nums[14]);
            assert_eq!(nums[0], i as u64 + 1);
            assert!(nums[4] > 0 && nums[4..8].is_sorted());
            arms += nums[16];
            arrivals += nums[17];
            assert!(nums[19] <= nums[18] && nums[19] <= nums[17]);
            if nums[20] != 0 {
                probes += 1;
                assert!(nums[19] > 0);
                assert!(nums[20] <= nums[21] && nums[21] <= nums[23] && nums[23] <= nums[4]);
                assert_eq!(nums[22], 1);
            } else {
                assert_eq!(nums[21..23], [0, 0]);
            }
        }
        assert_eq!(arms > 0, policy != "retain");
        assert_eq!(arrivals > 0, policy != "retain");
        assert_eq!(probes > 0, policy == "prime");
    }
}

#[test]
fn saved_ranks_survive_live_reordering_and_eviction() {
    let f = Fixture::new("rank");
    let root = f.0.join("src");
    fs::create_dir(&root).unwrap();
    let path = |i| root.join(format!("file-{i:02}"));
    for i in 0..12 {
        fs::write(path(i), format!("base {i}\nhit {i}\n")).unwrap();
    }
    let source = f.0.join("source");
    let posts = f.0.join("posts");
    create(&source, catalog::read(&root).unwrap(), 10).unwrap();
    let map = Mapping::open(&source).unwrap();
    let index = map.validate().unwrap();
    index.words().unwrap().save(&posts).unwrap();
    let tables = Mapping::open(&posts).unwrap();
    let mut live = tables.postings(&index).unwrap().watch(&root).unwrap();
    let patterns = ["base", "extra|hit", "new"];
    for p in patterns {
        live.track(p).unwrap();
    }
    for retained in [false, true] {
        live.retain_handles(retained);
        fs::write(path(7), b"new 07\nhit 7\n").unwrap();
        verify_live(&mut live, &root, &patterns);
        let added = root.join("before");
        fs::write(&added, b"extra\n").unwrap();
        verify_live(&mut live, &root, &patterns);
        for i in (0..12).chain([7, 7, 0, 11]) {
            for label in ["new ", "base"] {
                fs::write(path(i), format!("{label} {i}\nhit {i}\n")).unwrap();
                fs::write(&added, format!("extra {label} {i}\n")).unwrap();
                let update = live.refresh().unwrap();
                assert!(!update.rescanned);
                verify_live(&mut live, &root, &patterns);
            }
        }
        live.retain_handles(false);
        fs::remove_file(added).unwrap();
        verify_live(&mut live, &root, &patterns);
        assert_eq!(live.unindexed(), 0);
    }
}
