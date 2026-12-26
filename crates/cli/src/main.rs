mod input;
mod session;
mod tree;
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
                        "spitegrep [-c] [-jN] [--schedule=queue|static] [--buffer-kib=N] [--mmap] [--backend=archmage|scalar|ispc|highway] [--strategy=auto|first|sparse|fused|filtered|regex] PATTERN [PATH|-]\nspitegrep --session [--no-mmap] FILE\nspitegrep --session --tree [-jN] [--mmap] DIR\nTree mode snapshots regular files in memory. Use reload to refresh. --mmap holds read handles on stable tree files.\nSingle-file mode maps a stable file and holds a read lock. Send count<TAB>regex, lines<TAB>regex, release, reload or quit. --no-mmap reopens the file per request.\nLF text search. Directories skip dot entries and reparse points, with no ignore processing. Use --mmap only with stable files and -j1. ISPC and Highway require a native build."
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
    if tree && !session {
        return Err("--tree requires --session".into());
    }
    if session {
        if args.len() != 1 || args[0] == "-" || (!tree && workers != 1) || count {
            return Err(
                "session requires one path, count or lines on stdin and -j1 for a single file"
                    .into(),
            );
        }
        session::serve(
            Path::new(&args[0]),
            if tree {
                session::Mode::Tree { workers, mapping }
            } else if stream {
                session::Mode::Live
            } else {
                session::Mode::Mapped
            },
            backend,
            strategy,
            size,
            io::stdin().lock(),
            &mut BufWriter::with_capacity(128 * 1024, io::stdout().lock()),
        )?;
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
