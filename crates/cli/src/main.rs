use std::{io, process::ExitCode};

fn main() -> ExitCode {
    match spitegrep::command::run() {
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
