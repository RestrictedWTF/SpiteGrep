#[path = "../src/patch.rs"]
mod patch;

use std::{fs, hint::black_box, io, path::Path, time::Instant};

fn measure(tree: &str, file: usize, shape: &str, a: &[u8], b: &[u8]) {
    let mut changes = Vec::new();
    patch::replace(&mut changes, 0, a, b);
    let mut at = 0;
    let mut covered = 0;
    for part in &changes {
        assert_eq!(part.file, 0);
        assert!(part.start >= at && part.end > part.start);
        assert_eq!(&a[at..part.start], &b[at..part.start]);
        for data in [a, b] {
            assert!(part.start == 0 || data[part.start - 1] == 10);
            assert!(part.end >= data.len() || data[part.end - 1] == 10);
        }
        covered += part.slice(b).len();
        at = part.end;
    }
    assert_eq!(&a[at.min(a.len())..], &b[at.min(b.len())..]);
    let rounds = (16 * 1024 * 1024 / a.len().max(1)).clamp(64, 2048);
    let start = Instant::now();
    for _ in 0..rounds {
        patch::replace(black_box(&mut changes), 0, black_box(a), black_box(b));
        black_box(&changes);
    }
    let elapsed = start.elapsed().as_nanos();
    println!(
        "{tree},{file},{shape},{},{},{},{covered},{rounds},{elapsed}",
        a.len(),
        b.len(),
        changes.len()
    );
}

fn main() -> io::Result<()> {
    println!("tree,file,shape,before,after,patches,covered,rounds,elapsed_ns");
    for tree in ["cpython", "blood"] {
        let root = Path::new("target/b10");
        let oracle = root.join(format!("{tree}-oracle"));
        for (i, path) in fs::read_to_string(oracle.join("paths"))?
            .lines()
            .enumerate()
        {
            let a = fs::read(root.join(tree).join(path))?;
            let mut b = fs::read(oracle.join(format!("file{i}")))?;
            assert!(a != b && a.len() == b.len());
            measure(tree, i, "edit", &a, &b);
            measure(tree, i, "restore", &a, &a.clone());
            b.extend_from_slice(&[10; 4][..=i]);
            measure(tree, i, "resize", &a, &b);
            let mut scattered = a.clone();
            for x in scattered.iter_mut().step_by(7901) {
                *x ^= 1;
            }
            measure(tree, i, "scattered", &a, &scattered);
            measure(tree, i, "rewrite", &a, &vec![b'x'; a.len()]);
        }
    }
    Ok(())
}
