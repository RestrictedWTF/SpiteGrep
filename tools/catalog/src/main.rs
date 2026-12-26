use catalog::{Mapping, create};
use engine::{Backend, Query, Strategy};
use std::{
    env,
    io::{self, Write},
    path::Path,
};

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let bad = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: catalog build ROOT ARCHIVE [BITS] | catalog snapshot-count|snapshot-lines ARCHIVE PATTERN | catalog live-count|live-lines ARCHIVE PATTERN ROOT",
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
