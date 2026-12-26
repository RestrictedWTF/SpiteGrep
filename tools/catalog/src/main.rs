use catalog::{Mapping, create};
use engine::{Backend, Query, Strategy};
use std::{
    env,
    io::{self, BufRead, Write},
    path::Path,
};

fn session(archive: &Path, postings: bool) -> io::Result<()> {
    let mapping = Mapping::open(archive)?;
    let index = mapping.validate()?;
    let snapshot = index.snapshot();
    let mut words = postings.then(|| index.words()).transpose()?;
    let mut ids = Vec::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut data = Vec::new();
    writeln!(out, "ready")?;
    out.flush()?;
    for request in io::stdin().lock().lines() {
        let request = request?;
        if request == "quit" {
            break;
        }
        let Some((mode @ ("lines" | "count"), raw)) = request.split_once('\t') else {
            writeln!(out, "error\trequest")?;
            out.flush()?;
            continue;
        };
        let Ok(query) = Query::new(raw, Backend::default(), Strategy::Auto) else {
            writeln!(out, "error\tpattern")?;
            out.flush()?;
            continue;
        };
        data.clear();
        let count = match (&mut words, mode == "lines") {
            (Some(index), true) => index.lines_into(&snapshot, &query, &mut data)?,
            (Some(index), false) => index.count(&snapshot, &query)?,
            (None, true) => snapshot.lines(&query, &mut ids, &mut data)?,
            (None, false) => snapshot.count(&query, &mut ids)?,
        };
        writeln!(out, "{count}\t{}", data.len())?;
        out.write_all(&data)?;
        out.flush()?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let bad = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: catalog build ROOT ARCHIVE [BITS] | catalog snapshot-count|snapshot-lines ARCHIVE PATTERN | catalog live-count|live-lines ARCHIVE PATTERN ROOT | catalog snapshot-session ARCHIVE [rows|words]",
        )
    };
    let mode = args.first().and_then(|s| s.to_str()).ok_or_else(bad)?;
    if mode == "build" && (3..=4).contains(&args.len()) {
        let root = Path::new(&args[1]).canonicalize()?;
        let archive = Path::new(&args[2]);
        if std::path::absolute(archive)?
            .parent()
            .ok_or_else(bad)?
            .canonicalize()?
            .starts_with(&root)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "store the archive outside the corpus",
            ));
        }
        let bits = match args.get(3) {
            None => 16,
            Some(v) => v.to_str().and_then(|s| s.parse().ok()).ok_or_else(bad)?,
        };
        return create(archive, catalog::read(&root)?, bits);
    }
    if mode == "snapshot-session" && (2..=3).contains(&args.len()) {
        let postings = match args
            .get(2)
            .map(|s| s.to_str().ok_or_else(bad))
            .transpose()?
        {
            None | Some("words") => true,
            Some("rows") => false,
            _ => return Err(bad()),
        };
        return session(Path::new(&args[1]), postings);
    }
    let live = match (mode, args.len()) {
        ("snapshot-count" | "snapshot-lines", 3) => false,
        ("live-count" | "live-lines", 4) => true,
        _ => return Err(bad()),
    };
    let pattern = args[2].to_str().ok_or_else(bad)?;
    let query =
        Query::new(pattern, Backend::default(), Strategy::Auto).map_err(io::Error::other)?;
    let mapping = Mapping::open(Path::new(&args[1]))?;
    let index = mapping.validate()?;
    let docs;
    let view = if live {
        docs = catalog::read(Path::new(&args[3]))?;
        index.reconcile(&docs)?
    } else {
        index.snapshot()
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    if mode.ends_with("count") {
        writeln!(out, "{}", view.count(&query, &mut vec![])?)?;
    } else {
        view.lines(&query, &mut vec![], &mut out)?;
    }
    out.flush()
}
