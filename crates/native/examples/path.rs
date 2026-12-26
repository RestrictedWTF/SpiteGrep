use spitegrep::PathOptions;
use std::{env, fs, time::Instant};

fn main() -> std::io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let expected = fs::read(&args[2])?;
    let flags: u32 = args[4].parse().unwrap();
    let mut opt = PathOptions::default();
    opt.workers = args[5].parse().unwrap();
    opt.count = flags & 1 != 0;
    opt.ignore_case = flags & 2 != 0;
    if args[6] != "none" {
        opt.globs.push(args[6].clone());
    }
    let n: usize = args[7].parse().unwrap();
    for _ in 0..n {
        let start = Instant::now();
        let mut out = Vec::new();
        let hit = opt.search(&args[1], &args[3], &mut out)?;
        let ns = start.elapsed().as_nanos();
        assert_eq!(hit, !expected.is_empty());
        assert!(out == expected);
        println!("{ns}");
    }
    Ok(())
}
