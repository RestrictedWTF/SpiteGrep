use spitegrep::{Options, Searcher};
use std::{env, fs, time::Instant};
fn main() -> std::io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let expected = fs::read(&args[2])?;
    let count: u64 = args[3].parse().unwrap();
    let lines = args[4] == "1";
    let mut options = Options::default();
    options.cache_bytes = args[5].parse().unwrap();
    let mut bytes = Vec::new();
    let start = Instant::now();
    let mut searcher = Searcher::with_options(&args[1], options)?;
    println!("{}", start.elapsed().as_nanos());
    for i in 0..=32 {
        let start = Instant::now();
        let pattern = "PyErr_SetString|PyErr_Format";
        for _ in 0..if i > 0 && !lines && options.cache_bytes > 0 {
            1024
        } else {
            1
        } {
            let n = if lines {
                searcher.lines_into(pattern, &mut bytes)?
            } else {
                searcher.count(pattern)?
            };
            assert_eq!(count, n);
        }
        let elapsed = start.elapsed();
        if lines {
            assert_eq!(bytes, expected);
        }
        println!("{}", elapsed.as_nanos());
    }
    Ok(())
}
