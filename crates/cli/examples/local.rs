use std::{
    fs,
    io::{self, BufRead},
    path::{Component, PathBuf},
    time::Instant,
};

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let [_, tree, case, cpu] = args.as_slice() else {
        return Err(io::ErrorKind::InvalidInput.into());
    };
    if !matches!(tree.as_str(), "python" | "cpython" | "blood")
        || !matches!(case.as_str(), "hot" | "mixed" | "resize")
        || !matches!(cpu.as_str(), "1" | "4")
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let base = PathBuf::from(r"target\b10");
    let root = base.join(tree);
    let oracle = base.join(format!("{tree}-oracle"));
    let mut files = vec![];
    for (i, path) in fs::read_to_string(oracle.join("paths"))?
        .lines()
        .enumerate()
    {
        let relative = std::path::Path::new(path);
        if !relative
            .components()
            .all(|p| matches!(p, Component::Normal(_)))
            || i >= 4
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let full = root.join(relative);
        let old = fs::read(&full)?;
        let mut new = fs::read(oracle.join(format!("file{i}")))?;
        if old.len() != new.len() || old == new {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if case == "resize" {
            new.extend_from_slice(&[10; 4][..=i]);
        }
        files.push((full, [old, new]));
    }
    let mut queries = vec![];
    for (q, p) in fs::read_to_string(oracle.join("patterns"))?
        .lines()
        .take(3)
        .enumerate()
    {
        let mut outputs = vec![];
        for state in 0..16 {
            let b = fs::read(oracle.join(format!("{q}-{state}")))?;
            let n = memchr::memchr_iter(10, &b).count() as u64;
            outputs.push((b, n));
        }
        queries.push((p.to_owned(), outputs));
    }
    let mut schedule = vec![];
    for line in io::stdin().lock().lines() {
        let nums = line?
            .split_whitespace()
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(io::Error::other)?;
        let [q, file] = nums.as_slice() else {
            return Err(io::ErrorKind::InvalidInput.into());
        };
        if *q >= queries.len() || *file >= files.len() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        schedule.push((*q, *file));
    }
    let mut options = spitegrep::Options::default();
    options.workers = cpu.parse().unwrap();
    let mut session = spitegrep::Searcher::with_options(&root, options)?;
    let mut output = Vec::with_capacity(4 * 1024 * 1024);
    let mut times = Vec::with_capacity(schedule.len());
    let mut state = 0;
    let mut check = |q: usize, mask: usize, start: Instant| -> io::Result<u128> {
        let (request, answers) = &queries[q];
        let n = session.lines_into(request, &mut output)?;
        let elapsed = start.elapsed().as_nanos();
        if n != answers[mask].1 || output != answers[mask].0 {
            return Err(io::Error::other(format!(
                "local answer mismatch q={q} state={mask} got {n} lines, {} bytes, expected {} lines, {} bytes",
                output.len(),
                answers[mask].1,
                answers[mask].0.len()
            )));
        }
        Ok(elapsed)
    };
    let result = (|| -> io::Result<()> {
        for (q, i) in schedule {
            state ^= 1 << i;
            let (path, variants) = &files[i];
            fs::write(path, &variants[(state >> i) & 1])?;
            let first = check(q, state, Instant::now())?;
            let repeat = check(q, state, Instant::now())?;
            times.push((first, repeat));
        }
        for q in 0..queries.len() {
            check(q, state, Instant::now())?;
        }
        Ok(())
    })();
    drop(session);
    for (path, versions) in files {
        fs::write(path, &versions[0])?;
    }
    result?;
    for (first, repeat) in times {
        println!("{first},{repeat}");
    }
    Ok(())
}
