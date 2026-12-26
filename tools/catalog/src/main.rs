use catalog::{Mapping, create};
use engine::{Backend, Query, Strategy};
use std::{
    env,
    io::{self, BufRead, Write},
    path::Path,
};

fn session(
    archive: &Path,
    build: bool,
    saved: Option<&Path>,
    root: Option<&Path>,
    retain: bool,
) -> io::Result<()> {
    let mapping = Mapping::open(archive)?;
    let index = mapping.validate()?;
    let snapshot = index.snapshot();
    let table = saved.map(Mapping::open).transpose()?;
    let mut words = match &table {
        Some(m) => Some(m.postings(&index)?),
        None => build.then(|| index.words()).transpose()?,
    };
    let mut watched = if let Some(path) = root {
        Some(
            words
                .take()
                .ok_or(io::ErrorKind::InvalidInput)?
                .watch(path)?,
        )
    } else {
        None
    };
    if let Some(live) = &mut watched {
        live.retain_handles(retain);
    }
    let mut tracked = std::collections::HashMap::new();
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
        if let Some(live) = &mut watched {
            if let Some(raw) = request.strip_prefix("track\t") {
                if tracked.contains_key(raw) {
                    writeln!(out, "tracked\t{}", tracked[raw])?;
                } else if tracked.len() >= 64 {
                    writeln!(out, "error\tcapacity")?;
                } else {
                    match live.track(raw) {
                        Ok(id) => {
                            tracked.insert(raw.to_owned(), id);
                            writeln!(out, "tracked\t{id}")?;
                        }
                        Err(e) if e.kind() == io::ErrorKind::InvalidInput => {
                            writeln!(out, "error\tpattern")?
                        }
                        Err(e) => return Err(e),
                    }
                }
                out.flush()?;
                continue;
            }
            if request == "clear" || request == "resync" {
                if request == "clear" {
                    tracked.clear();
                    live.clear_tracked();
                } else {
                    live.resync()?;
                }
                writeln!(out, "ready")?;
                out.flush()?;
                continue;
            }
        }
        let Some((mode @ ("lines" | "count"), raw)) = request.split_once('\t') else {
            writeln!(out, "error\trequest")?;
            out.flush()?;
            continue;
        };
        if let Some(live) = &mut watched
            && let Some(&id) = tracked.get(raw)
        {
            data.clear();
            let n = live.tracked(id, (mode == "lines").then_some(&mut data))?;
            writeln!(out, "{n}\t{}", data.len())?;
            out.write_all(&data)?;
            out.flush()?;
            continue;
        }
        let Ok(query) = Query::new(raw, Backend::default(), Strategy::Auto) else {
            writeln!(out, "error\tpattern")?;
            out.flush()?;
            continue;
        };
        data.clear();
        let count = if let Some(live) = &mut watched {
            if mode == "lines" {
                live.lines_into(&query, &mut data)?
            } else {
                live.count(&query)?
            }
        } else {
            match (&mut words, mode == "lines") {
                (Some(index), true) => index.lines_into(&snapshot, &query, &mut data)?,
                (Some(index), false) => index.count(&snapshot, &query)?,
                (None, true) => snapshot.lines(&query, &mut ids, &mut data)?,
                (None, false) => snapshot.count(&query, &mut ids)?,
            }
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
            "usage: catalog build ROOT ARCHIVE [BITS] | catalog snapshot-count|snapshot-lines ARCHIVE PATTERN | catalog live-count|live-lines ARCHIVE PATTERN ROOT | catalog snapshot-session ARCHIVE [rows|words] | catalog index ARCHIVE POSTINGS | catalog mapped-session ARCHIVE POSTINGS | catalog watch-session ARCHIVE POSTINGS ROOT [retain] | catalog serve ARCHIVE POSTINGS ROOT NAME [retain|signal|prime]",
        )
    };
    let mode = args.first().and_then(|s| s.to_str()).ok_or_else(bad)?;
    match (mode, args.len()) {
        ("serve", 5 | 6) => {
            if args.len() == 6 && args[5] != "retain" && args[5] != "signal" && args[5] != "prime" {
                return Err(bad());
            }
            let source = Mapping::open(Path::new(&args[1]))?;
            let tables = Mapping::open(Path::new(&args[2]))?;
            let index = source.validate()?;
            let mut live = tables.postings(&index)?.watch(Path::new(&args[3]))?;
            let name = args[4].to_str().ok_or_else(bad)?;
            let ready = || {
                println!("ready");
                io::stdout().flush()
            };
            if args.len() == 6 && args[5] == "prime" {
                return live.serve_primed(&source, name, ready);
            }
            if args.len() == 6 && args[5] == "signal" {
                return live.serve_signaled(name, ready);
            }
            live.retain_handles(args.len() == 6);
            return live.serve(name, ready);
        }
        ("index", 3) => {
            let source = Mapping::open(Path::new(&args[1]))?;
            return source.validate()?.words()?.save(Path::new(&args[2]));
        }
        ("mapped-session", 3) | ("watch-session", 4 | 5) => {
            if args.len() == 5 && args[4] != "retain" {
                return Err(bad());
            }
            return session(
                Path::new(&args[1]),
                false,
                Some(Path::new(&args[2])),
                args.get(3).map(Path::new),
                args.len() == 5,
            );
        }
        _ => {}
    }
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
        return session(Path::new(&args[1]), postings, None, None, false);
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
