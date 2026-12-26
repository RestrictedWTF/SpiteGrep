use super::{
    flags::{Binary, Case, Options},
    input::{self, Job, Search},
    output::{Show, Style},
    paths::Filter,
};
use engine::{Backend, Strategy};
use std::{
    io::{self, Write},
    path::Path,
};

#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PathOptions {
    pub workers: usize,
    pub ignore_case: bool,
    pub fixed: bool,
    pub count: bool,
    pub numbered: bool,
    pub hidden: bool,
    pub no_ignore: bool,
    pub text: bool,
    pub globs: Vec<String>,
}

impl PathOptions {
    pub fn search(
        &self,
        root: impl AsRef<Path>,
        pattern: &str,
        out: &mut impl Write,
    ) -> io::Result<bool> {
        let root = root.as_ref();
        if self.workers > 64 || root == Path::new("-") || root.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a path and 0..=64 workers",
            ));
        }
        let metadata = root.metadata()?;
        if !metadata.is_file() && !metadata.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a regular file or directory",
            ));
        }
        let auto = self.workers == 0;
        let workers = if auto {
            input::parallelism(
                std::thread::available_parallelism().map_or(1, usize::from),
                metadata.is_dir(),
                metadata.len(),
            )
        } else {
            self.workers
        };
        let options = Options {
            filter: Filter {
                no_ignore: self.no_ignore,
                hidden: self.hidden,
                globs: self.globs.iter().map(|g| (g.clone(), false)).collect(),
                ..Filter::default()
            },
            style: Style {
                show: if self.count { Show::Count } else { Show::Lines },
                names: metadata.is_dir(),
                numbered: self.numbered && !self.count,
                ..Style::default()
            },
            binary: if self.text {
                Binary::Text
            } else {
                Binary::Detect
            },
            case: if self.ignore_case {
                Case::Fold
            } else {
                Case::Sensitive
            },
            fixed: self.fixed,
            expressions: vec![pattern.to_owned()],
            count: self.count,
            ..Options::default()
        };
        let search = Search::compile(&options, Backend::default(), Strategy::Auto)?;
        let job = Job {
            schedule: input::schedule(workers, &options.filter, &search, &options.style),
            search,
            style: &options.style,
            rules: options.filter.compile_at(Some(root))?,
            size: 256 * 1024,
            workers,
            auto,
            mapping: false,
        };
        job.run(&[root.as_os_str().to_owned()], out)
    }
}
