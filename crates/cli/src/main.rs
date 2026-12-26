mod input;
mod results;
mod session;
mod tree;
mod watch;
use engine::{Backend, Query, Strategy};
use std::{
    env,
    ffi::OsString,
    io::{self, BufWriter, Write},
    path::Path,
    process::ExitCode,
};

fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let mut count = false;
    let mut session = false;
    let mut server = None;
    let mut client = None;
    let mut changed = None;
    let mut cached = false;
    let mut cache = false;
    let mut lines = false;
    let mut watch = None;
    let mut limit = None;
    let mut stop = false;
    let mut schedule = None;
    let mut tree = false;
    let mut stream = false;
    let mut mapping = false;
    let mut workers = 1;
    let mut dynamic = true;
    let mut size = 256 * 1024;
    let mut backend = Backend::default();
    let mut strategy = Strategy::Auto;
    let mut args: Vec<OsString> = vec![];
    let mut flags = true;
    for value in env::args_os().skip(1) {
        let text = value.to_str().unwrap_or("");
        if flags && text.starts_with('-') && text != "-" {
            match text {
                "--" => flags = false,
                "--schedule=static" => dynamic = false,
                "--schedule=queue" => dynamic = true,
                "--session" => session = true,
                "--tree" => tree = true,
                "--schedule=bytes" => schedule = Some(true),
                "--schedule=files" => schedule = Some(false),
                "--cached" => cached = true,
                "--cache-counts" => cache = true,
                "--cache-lines" => lines = true,
                "--watch" => watch = Some(true),
                "--no-watch" => watch = Some(false),
                flag if flag.starts_with("--cache-mib=") => {
                    let mib = flag[12..].parse::<usize>()?;
                    if !(1..=4096).contains(&mib) {
                        return Err("cache must be 1..4096 MiB".into());
                    }
                    limit = Some(mib * 1024 * 1024);
                }
                "--stop" => stop = true,
                flag if flag.starts_with("--serve=") => server = Some(flag[8..].to_owned()),
                flag if flag.starts_with("--connect=") => client = Some(flag[10..].to_owned()),
                flag if flag.starts_with("--changed=") => changed = Some(flag[10..].to_owned()),
                "--mmap" => {
                    mapping = true;
                    stream = false;
                }
                "--no-mmap" => {
                    mapping = false;
                    stream = true;
                }
                "--no-config" | "--color=never" | "--no-ignore" | "-a" | "--text" => (),
                flag if flag.starts_with("-j") => {
                    workers = flag[2..].parse::<usize>()?;
                    if !(1..=64).contains(&workers) {
                        return Err("expected -j1 through -j64".into());
                    }
                }
                flag if flag.starts_with("--buffer-kib=") => {
                    let kib = flag[13..].parse::<usize>()?;
                    if !(1..=4096).contains(&kib) {
                        return Err("buffer must be 1..4096 KiB".into());
                    }
                    size = kib * 1024;
                }
                "-c" | "--count" => count = true,
                "--version" => {
                    println!("spitegrep {}", env!("CARGO_PKG_VERSION"));
                    return Ok(true);
                }
                "-h" | "--help" => {
                    println!(
                        "spitegrep [-c] [-jN] [--schedule=queue|static] [--buffer-kib=N] [--mmap] [--backend=archmage|scalar|ispc|highway] [--strategy=auto|first|sparse|fused|filtered|regex] PATTERN [PATH|-]\nspitegrep --session [--no-mmap] FILE\nspitegrep --session --tree [-jN] [--mmap] [--cache-counts] [--cache-lines] [--cache-mib=N] [--watch|--no-watch] DIR\nspitegrep --serve=NAME [-jN] [--cache-counts] [--cache-lines] [--cache-mib=N] [--watch|--no-watch] DIR\nspitegrep --connect=NAME [-c] [--changed=RELATIVE_FILE|--cached] PATTERN\nspitegrep --connect=NAME --stop\nTree snapshots accept refresh or refresh<TAB>FILE. Scheduling: --schedule=bytes (default) or --schedule=files. Services watch by default. Use --no-watch for metadata checks. Tree sessions use auto<TAB>count|lines<TAB>regex to refresh. Result caches share a 16 MiB default budget.\nTree mode snapshots regular files in memory. Use refresh to pick up edits. --mmap holds read handles on stable tree files.\nSingle-file mode maps a stable file and holds a read lock. Send count<TAB>regex, lines<TAB>regex, release, reload or quit. --no-mmap reopens the file per request.\nLF text search. Directories skip dot entries and reparse points, with no ignore processing. Use --mmap only with stable files. Single-file mapping requires -j1. ISPC and Highway require a native build."
                    );
                    return Ok(true);
                }
                flag if flag.starts_with("--backend=") => {
                    backend = Backend::select(&flag[10..]).ok_or("backend unavailable")?
                }
                flag if flag.starts_with("--strategy=") => {
                    strategy = match &flag[11..] {
                        "auto" => Strategy::Auto,
                        "first" => Strategy::First,
                        "sparse" => Strategy::Sparse,
                        "fused" => Strategy::Fused,
                        "filtered" => Strategy::Filtered,
                        "regex" => Strategy::Reference,
                        _ => return Err("unknown strategy".into()),
                    }
                }
                _ => return Err(format!("unsupported flag {text}").into()),
            }
        } else {
            args.push(value);
        }
    }

    if let Some(name) = client {
        if server.is_some()
            || session
            || tree
            || mapping
            || stream
            || cache
            || lines
            || watch.is_some()
            || limit.is_some()
            || schedule.is_some()
            || workers != 1
            || cached && changed.is_some()
        {
            return Err("conflicting client options".into());
        }
        let request = if stop {
            if !args.is_empty() || count || cached || changed.is_some() {
                return Err("--stop takes no query".into());
            }
            "stop".to_string()
        } else {
            let [pattern] = args.as_slice() else {
                return Err("expected one client pattern".into());
            };
            let pattern = pattern.to_str().ok_or("pattern must be UTF-8")?;
            let mode = if count { "count" } else { "lines" };
            let prefix = if let Some(file) = changed {
                if file.is_empty() || file.contains('\t') {
                    return Err("expected a changed file".into());
                }
                format!("changed\t{file}\t")
            } else if cached {
                String::new()
            } else {
                "auto\t".to_string()
            };
            format!("{prefix}{mode}\t{pattern}")
        };
        let mut out = BufWriter::with_capacity(128 * 1024, io::stdout().lock());
        let n = ipc::request(&name, &request, &mut out)?;
        out.flush()?;
        return Ok(stop || n > 0);
    }
    if cached || changed.is_some() || stop {
        return Err("client flag needs --connect=NAME".into());
    }
    if server.is_some() {
        if session || mapping || stream {
            return Err("service uses a tree snapshot".into());
        }
        tree = true;
    }
    if tree && !session && server.is_none() {
        return Err("--tree requires --session".into());
    }
    if watch == Some(true) && mapping {
        return Err("watch requires an owned tree".into());
    }
    if limit.is_some() && !(cache || lines) {
        return Err("cache limit requires a cache mode".into());
    }
    if !tree && (schedule.is_some() || cache || lines || watch.is_some()) {
        return Err("tree options require a tree session or service".into());
    }
    if session || server.is_some() {
        if args.len() != 1 || args[0] == "-" || (!tree && workers != 1) || count {
            return Err("session needs one path and queries on the request channel".into());
        }
        let mode = if tree {
            session::Mode::Tree(tree::Options {
                workers,
                mapping,
                balanced: schedule.unwrap_or(true),
                counts: cache,
                lines,
                limit: limit.unwrap_or(16 * 1024 * 1024),
                watch: watch.unwrap_or(server.is_some()),
            })
        } else if stream {
            session::Mode::Live
        } else {
            session::Mode::Mapped
        };
        let mut state = session::Session::open(Path::new(&args[0]), mode, backend, strategy, size)?;
        if let Some(name) = server {
            let listener = ipc::Listener::bind(&name)?;
            println!("ready");
            io::stdout().flush()?;
            listener.run(|request, out| state.respond(request, out))?;
        } else {
            state.serve(
                io::stdin().lock(),
                &mut BufWriter::with_capacity(128 * 1024, io::stdout().lock()),
            )?;
        }
        return Ok(true);
    }
    if !(1..=2).contains(&args.len()) {
        return Err("expected PATTERN and optional PATH".into());
    }
    let query = Query::new(
        args[0].to_str().ok_or("pattern must be UTF-8")?,
        backend,
        strategy,
    )?;
    let job = input::Job {
        query,
        count,
        size,
        workers,
        dynamic,
        mapping,
    };
    let path = args.get(1).filter(|p| *p != "-").map(Path::new);
    let mut output = BufWriter::with_capacity(128 * 1024, io::stdout().lock());
    let n = job.run(path, &mut output)?;
    output.flush()?;
    Ok(n > 0)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("spitegrep: {e}");
            ExitCode::from(2)
        }
    }
}
