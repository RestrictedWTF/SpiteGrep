#![doc = include_str!("../README.md")]
#[cfg(feature = "phases")]
mod phase;
macro_rules! phase {
    ($name:ident) => {
        #[cfg(feature = "phases")]
        super::phase::mark(super::phase::Phase::$name);
    };
}
mod blocks;
mod disk;
pub use disk::PathOptions;
pub mod editor;
mod flags;
mod input;
mod output;
mod paths;
mod plain;
mod results;
mod session;
mod tree;
use spitegrep_watch as watch;

#[doc(hidden)]
pub mod command;
use engine::{Backend, Strategy};
use std::{io, path::Path};

#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct Options {
    pub workers: usize,
    pub query_capacity: usize,
    pub cache_bytes: usize,
    pub trigram_index: bool,
    pub retain_handles: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            workers: 4,
            query_capacity: 8,
            cache_bytes: 16 * 1024 * 1024,
            trigram_index: false,
            retain_handles: false,
        }
    }
}

impl Options {
    fn tree(self) -> io::Result<tree::Options> {
        let options = self;
        if !(1..=64).contains(&options.workers) || !(1..=64).contains(&options.query_capacity) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "workers and query capacity must be in 1..=64",
            ));
        }
        Ok(tree::Options {
            workers: options.workers,
            mapping: false,
            balanced: true,
            index: options.trigram_index,
            counts: options.cache_bytes != 0,
            lines: options.cache_bytes != 0,
            limit: options.cache_bytes,
            watch: true,
            retain: options.retain_handles,
            eager: false,
        })
    }
}

pub struct Searcher {
    tree: tree::Tree,
    queries: session::Queries,
}

impl Searcher {
    pub fn open(root: impl AsRef<Path>) -> io::Result<Self> {
        Self::with_options(root, Options::default())
    }
    pub fn with_options(root: impl AsRef<Path>, options: Options) -> io::Result<Self> {
        let tree = tree::Tree::open(root.as_ref(), options.tree()?)?;
        Ok(Self {
            tree,
            queries: session::Queries::new(
                Backend::default(),
                Strategy::Auto,
                options.query_capacity,
            ),
        })
    }
    pub fn rearm(&mut self) -> io::Result<()> {
        self.tree.rearm()
    }
    pub fn refresh(&mut self) -> io::Result<()> {
        self.tree.refresh(None).map(|_| ())
    }
    pub fn count(&mut self, pattern: &str) -> io::Result<u64> {
        self.tree.automatic()?;
        self.tree
            .search(self.queries.get(pattern)?, true, |_, _| Ok(()))
    }
    pub fn lines_into(&mut self, pattern: &str, output: &mut Vec<u8>) -> io::Result<u64> {
        output.clear();
        self.tree.automatic()?;
        let result = self
            .tree
            .search(self.queries.get(pattern)?, false, |bytes, patch| {
                ipc::append_slices(ipc::slices(bytes, patch.as_ref()), output);
                Ok(())
            });
        if result.is_err() {
            output.clear();
        }
        result
    }
}
