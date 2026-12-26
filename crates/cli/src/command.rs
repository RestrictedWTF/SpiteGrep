#[cfg(feature = "phases")]
use super::phase;
use super::{input, session, tree};
use engine::{Backend, Query, Strategy};
use std::{
    env,
    ffi::OsString,
    io::{self, BufWriter, Write},
    path::Path,
};

pub fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let mut count = false;
    let mut numbered = false;
    let mut session = false;
    let mut server = None;
    let mut editor = false;
    let mut retain = false;
    let mut eager = false;
    let mut boost = false;
    let mut client = None;
    let mut changed = None;
    let mut cached = false;
    let mut mailbox = false;
    let mut park = false;
    let mut adaptive = false;
    let mut shared = false;
    let mut cache = false;
    let mut lines = false;
    let mut watch = None;
    let mut limit = None;
    let mut capacity = None;
    let mut stop = false;
    let mut schedule = None;
    let mut tree = false;
    let mut index = false;
    let mut stream = false;
    let mut mapping = false;
    let mut workers = 1;
    let mut auto = true;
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
                "--editor" => editor = true,
                "--retain" => retain = true,
                "--eager" => eager = true,
                "--boost" => boost = true,
                "--trigram-index" => index = true,
                "--schedule=bytes" => schedule = Some(true),
                "--schedule=files" => schedule = Some(false),
                "--cached" => cached = true,
                "--shared" => shared = true,
                "--mailbox" => mailbox = true,
                "--park" => park = true,
                "--adaptive" => adaptive = true,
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
                flag if flag.starts_with("--cache-queries=") => {
                    let queries = flag[16..].parse::<usize>()?;
                    if !(1..=64).contains(&queries) {
                        return Err("query capacity must be 1..64".into());
                    }
                    capacity = Some(queries);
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
                    auto = false;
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
                "-n" | "--line-number" => numbered = true,
                "--version" => {
                    println!("spitegrep {}", env!("CARGO_PKG_VERSION"));
                    return Ok(true);
                }
                "-h" | "--help" => {
                    println!(
                        "spitegrep [-c] [-n] [-jN] [--schedule=queue|static] [--buffer-kib=N] [--mmap] [--backend=archmage|scalar|ispc|highway] [--strategy=auto|trigram|first|sparse|fused|filtered|regex] PATTERN [PATH|-]\nspitegrep --session [--no-mmap] FILE\nspitegrep --session --tree [-jN] [--mmap] [--cache-counts] [--cache-lines] [--cache-mib=N] [--cache-queries=N] [--trigram-index] [--watch|--no-watch] DIR\nspitegrep --serve=NAME [--editor|--retain|--eager [--boost]] [-jN] [--cache-counts] [--cache-lines] [--cache-mib=N] [--cache-queries=N] [--trigram-index] [--watch|--no-watch] DIR\nspitegrep --connect=NAME [--shared|--mailbox|--park|--adaptive] [-c] [--changed=RELATIVE_FILE|--cached] PATTERN\nspitegrep --connect=NAME (--shared|--mailbox|--park|--adaptive) --session\nspitegrep --connect=NAME --stop\nTree snapshots accept refresh or refresh<TAB>FILE. Scheduling: --schedule=bytes (default) or --schedule=files. Services watch by default. --retain shares recent read handles. --eager also drains notifications while parked. --boost requests above-normal priority on this service thread. --editor accepts revisioned in-memory edits and disables filesystem refresh. Use --no-watch for metadata checks. Tree sessions use auto<TAB>count|lines<TAB>regex to refresh. Result caches share a 16 MiB default budget.\nTree mode snapshots regular files in memory. Use refresh to pick up edits. --mmap holds read handles on stable tree files.\nSingle-file mode maps a stable file and holds a read lock. Send count<TAB>regex, lines<TAB>regex, release, reload or quit. --no-mmap reopens the file per request.\nLF text search. Automatic workers for trees and large files. Use -j1 to force serial search. Directories skip dot entries and reparse points, with no ignore processing. Use --mmap only with stable files. Single-file mapping requires -j1. ISPC and Highway require a native build."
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
                        "trigram" => Strategy::Trigram,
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

    if boost && !eager {
        return Err("--boost requires --eager".into());
    }
    retain |= eager;
    if retain && (server.is_none() || editor || watch == Some(false)) {
        return Err("--retain requires a watched service".into());
    }
    if editor && (server.is_none() || watch.is_some()) {
        return Err("--editor requires --serve without watch flags".into());
    }
    if numbered && (session || server.is_some() || client.is_some()) {
        return Err("line numbers require a one-shot search".into());
    }
    if (index || capacity.is_some()) && (client.is_some() || !(tree || server.is_some())) {
        return Err("trigram index and query capacity require a tree session or service".into());
    }
    if [shared, mailbox, park, adaptive]
        .into_iter()
        .filter(|v| *v)
        .count()
        > 1
    {
        return Err("choose one transport".into());
    }
    let shared = shared || mailbox || park || adaptive;
    if let Some(name) = client {
        let connect = || {
            if adaptive {
                ipc::Channel::adaptive(&name)
            } else if park {
                ipc::Channel::parked(&name)
            } else if mailbox {
                ipc::Channel::mailbox(&name)
            } else {
                ipc::Channel::connect(&name, true)
            }
        };
        if server.is_some()
            || (session && !shared)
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
        if session {
            if !args.is_empty() || stop || count || changed.is_some() || cached {
                return Err("shared session takes queries on stdin".into());
            }
            session::client(
                connect()?,
                io::stdin().lock(),
                &mut BufWriter::with_capacity(128 * 1024, io::stdout().lock()),
            )?;
            return Ok(true);
        }
        let request = if stop {
            if !args.is_empty() || count || shared || cached || changed.is_some() {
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
        let n = if shared {
            let mut channel = connect()?;
            let reply = channel.request(&request)?;
            out.write_all(reply.bytes)?;
            reply.matches
        } else {
            ipc::request(&name, &request, &mut out)?
        };
        out.flush()?;
        return Ok(stop || n > 0);
    }
    if shared || cached || changed.is_some() || stop {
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
                workers: if auto {
                    std::thread::available_parallelism()
                        .map_or(1, usize::from)
                        .min(24)
                } else {
                    workers
                },
                mapping,
                index,
                balanced: schedule.unwrap_or(true),
                counts: cache,
                lines,
                limit: limit.unwrap_or(16 * 1024 * 1024),
                watch: watch.unwrap_or(server.is_some() && !editor),
                retain,
                eager,
            })
        } else if stream {
            session::Mode::Live
        } else {
            session::Mode::Mapped
        };
        if editor && let (Some(name), session::Mode::Tree(options)) = (&server, mode) {
            let mut state = super::editor::Editor::new(
                Path::new(&args[0]),
                options,
                backend,
                strategy,
                capacity.unwrap_or(8),
            )?;
            listen(name, vec![], |request, _, out| {
                state.request(request.unwrap(), out)
            })?;
            return Ok(true);
        }
        let mut state = session::Session::open(
            Path::new(&args[0]),
            mode,
            backend,
            strategy,
            size,
            capacity.unwrap_or(8),
        )?;
        if let Some(name) = server {
            let event = if eager { state.events()? } else { vec![] };
            if boost {
                use windows_sys::Win32::System::Threading::{
                    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
                };
                if unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) }
                    == 0
                {
                    return Err(io::Error::last_os_error().into());
                }
            }
            listen(&name, event, |request, interrupted, out| match request {
                Some(q) => state.search(q, out),
                None => state.idle(interrupted),
            })?;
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
    let path = args.get(1).filter(|p| *p != "-").map(Path::new);
    if auto
        && !mapping
        && let Some(p) = path
        && let Ok(meta) = p.metadata()
    {
        workers = input::parallelism(
            std::thread::available_parallelism().map_or(1, usize::from),
            meta.is_dir(),
            meta.len(),
        );
    }
    let job = input::Job {
        numbered: numbered && !count,
        auto,
        query,
        count,
        size,
        workers,
        dynamic,
        mapping,
    };
    let mut output = BufWriter::with_capacity(128 * 1024, io::stdout().lock());
    let n = job.run(path, &mut output)?;
    output.flush()?;
    Ok(n > 0)
}

fn listen(
    name: &str,
    event: Vec<std::os::windows::io::OwnedHandle>,
    mut handle: impl FnMut(Option<&str>, &dyn Fn() -> bool, &mut ipc::Sink<'_>) -> io::Result<u64>,
) -> io::Result<()> {
    let listener = ipc::Listener::bind(name)?;
    println!("ready");
    io::stdout().flush()?;
    listener.run_interruptible(event, |request, interrupted, out| {
        if request.is_none() {
            return handle(request, interrupted, out);
        }
        #[cfg(feature = "phases")]
        phase::start();
        let response = handle(request, interrupted, out);
        #[cfg(feature = "phases")]
        phase::finish();
        response
    })?;
    #[cfg(feature = "phases")]
    phase::flush()?;

    Ok(())
}
