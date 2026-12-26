use ignore::{
    WalkBuilder,
    overrides::{Override, OverrideBuilder},
    types::{Types, TypesBuilder},
};
use std::{
    env, io,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Filter {
    pub implicit_root: bool,
    pub no_ignore: bool,
    pub hidden: bool,
    pub unrestricted: u8,
    pub no_dot: bool,
    pub no_parent: bool,
    pub no_global: bool,
    pub no_exclude: bool,
    pub no_vcs: bool,
    pub no_repo: bool,
    pub follow: bool,
    pub fold: bool,
    pub fold_globs: bool,
    pub globs: Vec<(String, bool)>,
    pub types: Vec<(String, bool)>,
    pub definitions: Vec<(String, bool)>,
    pub external: Vec<PathBuf>,
    pub depth: Option<usize>,
    pub max_bytes: Option<u64>,
}

pub struct Rules<'a> {
    filter: &'a Filter,
    globs: Override,
    types: Types,
    skip_stdout: bool,
}

impl Filter {
    pub fn compile(&self) -> io::Result<Rules<'_>> {
        self.compile_at(None)
    }

    pub fn compile_at(&self, base: Option<&Path>) -> io::Result<Rules<'_>> {
        let mut types = TypesBuilder::new();
        if !self.types.is_empty() || !self.definitions.is_empty() {
            types.add_defaults();
            for (value, add) in &self.definitions {
                if *add {
                    types.add_def(value).map_err(io::Error::other)?;
                } else {
                    types.clear(value);
                }
            }
            for (name, positive) in &self.types {
                if *positive {
                    types.select(name);
                } else {
                    types.negate(name);
                }
            }
        }
        let globs = if self.globs.is_empty() {
            Override::empty()
        } else {
            let mut builder = OverrideBuilder::new(match base {
                Some(p) => p.to_owned(),
                None => env::current_dir()?,
            });
            for (g, fold) in &self.globs {
                builder
                    .case_insensitive(*fold || self.fold_globs)
                    .map_err(io::Error::other)?;
                builder.add(g).map_err(io::Error::other)?;
            }
            builder.build().map_err(io::Error::other)?
        };
        Ok(Rules {
            skip_stdout: base.is_none(),
            filter: self,
            globs,
            types: types.build().map_err(io::Error::other)?,
        })
    }
}

impl Rules<'_> {
    pub fn builder(&self, root: &Path) -> io::Result<WalkBuilder> {
        let f = self.filter;
        let mut walker = WalkBuilder::new(root);
        let vcs = !f.no_ignore && !f.no_vcs;
        let dot = !f.no_ignore && !f.no_dot;
        walker
            .hidden(!f.hidden)
            .ignore(dot)
            .parents(!f.no_ignore && !f.no_parent)
            .git_ignore(vcs)
            .git_global(vcs && !f.no_global)
            .git_exclude(vcs && !f.no_exclude)
            .require_git(!f.no_repo)
            .ignore_case_insensitive(f.fold)
            .follow_links(f.follow)
            .max_depth(f.depth)
            .max_filesize(f.max_bytes)
            .overrides(self.globs.clone())
            .types(self.types.clone())
            .skip_stdout(self.skip_stdout);
        if dot {
            walker.add_custom_ignore_filename(".rgignore");
        }
        for file in &f.external {
            if let Some(e) = walker.add_ignore(file) {
                return Err(io::Error::other(e));
            }
        }
        Ok(walker)
    }

    pub fn regular(
        &self,
        entry: Result<ignore::DirEntry, ignore::Error>,
    ) -> io::Result<Option<PathBuf>> {
        let entry = entry.map_err(io::Error::other)?;
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            return Ok(None);
        }
        let path = entry.into_path();
        Ok(Some(if self.filter.implicit_root {
            path.strip_prefix(".")
                .map(Path::to_path_buf)
                .unwrap_or(path)
        } else {
            path
        }))
    }

    pub fn walk(
        &self,
        root: &Path,
        mut visit: impl FnMut(PathBuf) -> io::Result<()>,
    ) -> io::Result<()> {
        for entry in self.builder(root)?.build() {
            if let Some(path) = self.regular(entry)? {
                visit(path)?;
            }
        }
        Ok(())
    }
}
