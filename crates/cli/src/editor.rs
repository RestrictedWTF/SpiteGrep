use crate::{Options, session::Queries, tree};
use engine::{Backend, Strategy};
pub use ipc::{Edit, edit_lines};
use std::{
    collections::HashMap,
    io,
    path::{Path, PathBuf},
};

pub struct Editor {
    files: HashMap<PathBuf, usize>,
    tree: tree::Tree,
    queries: Queries,
    revision: u64,
}

impl Editor {
    pub fn open(root: impl AsRef<Path>, options: Options) -> io::Result<Self> {
        let mut opts = options.tree()?;
        opts.watch = false;
        Self::new(
            root.as_ref(),
            opts,
            Backend::default(),
            Strategy::Auto,
            options.query_capacity,
        )
    }

    pub(crate) fn new(
        root: &Path,
        options: tree::Options,
        backend: Backend,
        strategy: Strategy,
        capacity: usize,
    ) -> io::Result<Self> {
        let tree = tree::Tree::open(root, options)?;
        Ok(Self {
            files: tree.editor_files()?,
            tree,
            queries: Queries::new(backend, strategy, capacity),
            revision: 0,
        })
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn apply(
        &mut self,
        expected: u64,
        path: impl AsRef<Path>,
        edits: &[Edit],
    ) -> io::Result<u64> {
        if expected != self.revision {
            return Err(io::Error::other("editor revision mismatch"));
        }
        let next = expected
            .checked_add(1)
            .ok_or_else(|| io::Error::other("revision overflow"))?;
        let index = self
            .files
            .get(path.as_ref())
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "unknown editor file"))?;
        self.tree.edit(*index, edits)?;
        self.revision = next;
        Ok(next)
    }

    pub fn lines_into(&mut self, pattern: &str, output: &mut Vec<u8>) -> io::Result<u64> {
        output.clear();
        let result = self
            .tree
            .search(self.queries.get(pattern)?, false, |chunk, patch| {
                for part in ipc::slices(chunk, patch.as_ref()) {
                    output.extend_from_slice(part);
                }
                Ok(())
            });
        if result.is_err() {
            output.clear();
        }
        result
    }

    pub fn count(&mut self, pattern: &str) -> io::Result<u64> {
        self.tree
            .search(self.queries.get(pattern)?, true, |_, _| Ok(()))
    }

    pub(crate) fn request(&mut self, request: &str, out: &mut ipc::Sink<'_>) -> io::Result<u64> {
        if request == "revision" {
            return Ok(self.revision);
        }
        let invalid = || io::Error::new(io::ErrorKind::InvalidInput, "expected editor request");
        let (payload, query) = if let Some(raw) = request.strip_prefix("edit\t") {
            let mut fields = raw.splitn(4, '\t');
            let revision = fields
                .next()
                .ok_or_else(invalid)?
                .parse()
                .map_err(|_| invalid())?;
            let path = fields.next().ok_or_else(invalid)?;
            let edits = ipc::parse_edits(fields.next().ok_or_else(invalid)?)?;
            (
                Some((revision, path, edits)),
                fields.next().ok_or_else(invalid)?,
            )
        } else {
            (None, request)
        };
        let (op, pattern) = query
            .split_once('\t')
            .filter(|(op, _)| matches!(*op, "count" | "lines"))
            .ok_or_else(invalid)?;
        let query = self.queries.get(pattern)?.clone();
        if let Some((revision, path, edits)) = payload {
            self.apply(revision, path, &edits)?;
        }
        self.tree.search(&query, op == "count", out)
    }
}
