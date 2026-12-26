use spitegrep::{Options, Searcher};
use std::fs;

#[test]
fn watched_library_handles_cache_changes_and_raw_bytes() {
    let root = std::env::temp_dir().join(format!("spite-library-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    for budget in [0, 16 * 1024 * 1024] {
        fs::write(&a, b"one\ntwo\none\xff").unwrap();
        let mut options = Options::default();
        options.cache_bytes = budget;
        options.query_capacity = 1;
        options.trigram_index = true;
        let mut s = Searcher::with_options(&root, options).unwrap();
        let mut bytes = vec![0; 32];
        assert_eq!(s.count("one").unwrap(), 2);
        assert_eq!(s.lines_into("one", &mut bytes).unwrap(), 2);
        let mut expected = format!("{0}:one\n{0}:one", a.display()).into_bytes();
        expected.extend_from_slice(b"\xff\n");
        assert_eq!(bytes, expected);
        assert!(s.lines_into("[", &mut bytes).is_err());
        assert!(bytes.is_empty());
        fs::write(&a, "three\n").unwrap();
        assert_eq!(s.count("one").unwrap(), 0);
        fs::write(&b, "three").unwrap();
        s.refresh().unwrap();
        assert_eq!(s.lines_into("three", &mut bytes).unwrap(), 2);
        fs::remove_file(&b).unwrap();
        assert_eq!(s.count("three").unwrap(), 1);
        fs::remove_file(&a).unwrap();
    }
    fs::remove_dir(&root).unwrap();
}

#[test]
fn reject_invalid_options() {
    let mut options = Options::default();
    options.workers = 0;
    assert!(Searcher::with_options(".", options).is_err());
    options.workers = 4;
    options.query_capacity = 65;
    assert!(Searcher::with_options(".", options).is_err());
}

#[test]
fn retained_search_survives_replacement_with_and_without_rearming() {
    let root = std::env::temp_dir().join(format!("spite-retain-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("document");
    let temp = root.join("replacement");
    fs::write(&path, "old").unwrap();
    let mut options = Options::default();
    options.retain_handles = true;
    let mut search = Searcher::with_options(&root, options).unwrap();
    let mut out = Vec::new();
    for i in 1..=12 {
        let row = format!("hit {i}\n");
        let data = row.repeat(2048 + i);
        if i % 3 == 0 {
            fs::write(&temp, data).unwrap();
            fs::rename(&temp, &path).unwrap();
        } else {
            fs::write(&path, data).unwrap();
        }
        if i % 2 == 0 {
            search.rearm().unwrap();
        }
        assert_eq!(
            search.lines_into("hit", &mut out).unwrap(),
            (2048 + i) as u64
        );
        assert_eq!(
            out,
            format!("{}:{row}", path.display())
                .repeat(2048 + i)
                .as_bytes()
        );
        if i % 4 == 0 {
            search.rearm().unwrap();
            search.rearm().unwrap();
        }
    }
    fs::remove_file(path).unwrap();
    assert_eq!(search.count("hit").unwrap(), 0);
    drop(search);
    fs::remove_dir(root).unwrap();
}
