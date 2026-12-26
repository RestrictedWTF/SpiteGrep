use engine::{Backend, Query, Strategy};
use std::{
    env,
    ffi::OsString,
    fs::File,
    io::{self, BufWriter, Write},
    process::ExitCode,
};

fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let mut count = false;
    let mut backend = Backend::default();
    let mut strategy = Strategy::Sparse;
    let mut args: Vec<OsString> = vec![];
    let mut flags = true;
    for value in env::args_os().skip(1) {
        let text = value.to_str().unwrap_or("");
        if flags && text.starts_with('-') && text != "-" {
            match text {
                "--" => flags = false,
                "--no-config" | "--color=never" | "-j1" | "-a" | "--text" => (),
                "-c" | "--count" => count = true,
                "--version" => {
                    println!("spitegrep {}", env!("CARGO_PKG_VERSION"));
                    return Ok(true);
                }
                "-h" | "--help" => {
                    println!(
                        "spitegrep [-c] [--backend=archmage|scalar|ispc|highway] [--strategy=sparse|fused|filtered|regex] PATTERN [PATH|-]\nSingle-file LF text search. ISPC and Highway require a native build."
                    );
                    return Ok(true);
                }
                flag if flag.starts_with("--backend=") => {
                    backend = Backend::select(&flag[10..]).ok_or("backend unavailable")?
                }
                flag if flag.starts_with("--strategy=") => {
                    strategy = match &flag[11..] {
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
    if !(1..=2).contains(&args.len()) {
        return Err("expected PATTERN and optional PATH".into());
    }
    let query = Query::new(
        args[0].to_str().ok_or("pattern must be UTF-8")?,
        backend,
        strategy,
    )?;
    let input: Box<dyn io::Read> = match args.get(1) {
        Some(p) if p != "-" => Box::new(File::open(p)?),
        _ => Box::new(io::stdin().lock()),
    };
    let mut output = BufWriter::with_capacity(128 * 1024, io::stdout().lock());
    let n = if count {
        query.stream(input, |_| Ok(()))?
    } else {
        query.stream(input, |line| {
            output.write_all(line)?;
            output.write_all(b"\n")
        })?
    };
    if count && n > 0 {
        writeln!(output, "{n}")?;
    }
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
