use spitegrep::{
    Options,
    editor::{Edit, Editor},
};
use std::fs;

fn change(offset: usize, remove: usize, insert: &[u8]) -> Edit {
    Edit {
        offset,
        remove,
        insert: insert.to_vec(),
    }
}

#[test]
fn cached_blocks_agree_with_whole_document_after_batched_edits() {
    let dir = std::env::temp_dir().join(format!("b15-editor-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("sample");
    let mut input = vec![b'x'; 600_000];
    for i in [8191, 8192, 8197, 32000, 515999, 570001] {
        input[i] = b'\n';
    }
    fs::write(&path, &input).unwrap();
    let mut options = Options::default();
    options.trigram_index = true;
    let mut editor = Editor::open(&dir, options).unwrap();
    options.cache_bytes = 0;
    options.trigram_index = false;
    let mut control = Editor::open(&dir, options).unwrap();
    let mut result = vec![];
    let mut expected = vec![];
    let check = |editor: &mut Editor,
                 control: &mut Editor,
                 result: &mut Vec<u8>,
                 expected: &mut Vec<u8>| {
        for pattern in ["^$", "needle", "^x", "x$", "x|needle"] {
            let n = control.lines_into(pattern, expected).unwrap();
            assert_eq!(editor.lines_into(pattern, result).unwrap(), n);
            assert_eq!(editor.count(pattern).unwrap(), n);
            assert!(result == expected, "{pattern}");
        }
    };
    check(&mut editor, &mut control, &mut result, &mut expected);
    for invalid in [
        vec![],
        vec![change(0, 2, b""), change(1, 0, b"y")],
        vec![change(4, 0, b"z"), change(2, 0, b"")],
        vec![change(0, 1, b"z"), change(600001, 0, b"y")],
        vec![change(1, usize::MAX, b"")],
    ] {
        assert!(editor.apply(0, "sample", &invalid).is_err());
    }
    assert_eq!(editor.revision(), 0);
    for (i, batch) in [
        vec![change(8191, 1, b"x"), change(32000, 1, b"x")],
        vec![change(8190, 6, b"needle"), change(510000, 6, b"needle")],
        vec![change(20000, 1, b"\n"), change(540001, 1, b"\n")],
        vec![change(19, 0, b"needle\n"), change(599999, 1, b"\n\n")],
        vec![change(8170, 540000, b"\r\nneedle\n\xff")],
        vec![change(0, 60018, b"")],
        vec![change(0, 0, b"needle\n\n")],
    ]
    .iter()
    .enumerate()
    {
        for reader in [&mut editor, &mut control] {
            assert_eq!(
                reader.apply(i as u64, "sample", batch).unwrap(),
                i as u64 + 1
            );
        }
        if i != 1 {
            check(&mut editor, &mut control, &mut result, &mut expected);
        }
    }
    assert!(fs::read(&path).unwrap() == input);
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn ordered_splices_match_a_reference_buffer() {
    let dir = std::env::temp_dir().join(format!("b15-splice-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("a");
    let mut data = b"needle\nx\n".repeat(4600);
    fs::write(&path, &data).unwrap();
    let mut editor = Editor::open(&dir, Options::default()).unwrap();
    let mut output = vec![];
    let mut seed = 1501usize;
    let mut pick = |n| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) % n
    };
    for rev in 0..200 {
        let choices: &[&[u8]] = &[b"", b"\n", b"needle", b"\xff\nneedle\n", b"x"];
        let mut batch = vec![];
        let mut next = Vec::new();
        let mut start = 0;
        for anchor in [8192, 16384, 24576, 32768] {
            let at = anchor - 10 + pick(21);
            let remove = pick(9);
            let insert = choices[pick(choices.len())];
            batch.push(change(at, remove, insert));
            next.extend_from_slice(&data[start..at]);
            next.extend_from_slice(insert);
            start = at + remove;
        }
        next.extend_from_slice(&data[start..]);
        data = next;
        editor.apply(rev, "a", &batch).unwrap();
        let pattern = if rev % 3 == 0 {
            b"x".as_slice()
        } else {
            b"needle".as_slice()
        };
        let mut expected = vec![];
        let mut matches = 0;
        let prefix = format!("{}:", path.display());
        for line in data.split(|&b| b == b'\n') {
            if line.windows(pattern.len()).any(|w| w == pattern) {
                matches += 1;
                expected.extend_from_slice(prefix.as_bytes());
                expected.extend_from_slice(line);
                expected.push(b'\n');
            }
        }
        assert_eq!(
            editor
                .lines_into(std::str::from_utf8(pattern).unwrap(), &mut output)
                .unwrap(),
            matches
        );
        assert!(output == expected, "revision {rev}");
    }
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
