# Selecting files

[Source](../../../../crates/cli/src/paths.rs) · [Tests](../tests/everyday.md)

Use the Rust ignore crate for filesystem selection. One-shot directory walks read .ignore, .rgignore, repository .gitignore and Git exclusion rules. Ignore files in parents normally apply. Git-aware rules require repository membership unless `--no-require-git` is used. `--no-ignore` disables automatic ignore rules. `--hidden` includes dot names and Windows hidden files. `-u`, `-uu` and `-uuu` progressively disable ignores, reveal hidden files and report binary matches. `-L` follows links.

The filter builds ordered positive and negative `-g` overrides relative to the current directory. `--iglob` makes one override case-insensitive. File type switches use the default type database and optional `--type-add` or `--type-clear` definitions. Depth and size filters apply to discovered files. `--files` lists paths without searching contents. An explicitly named file bypasses walker filtering. Watched tree snapshots use their original inventory and do not inherit these CLI filters.

B24 shares the same builder and regular-file checks across serial and parallel walkers. The parallel implementation in ignore 0.4.35 supplies directory entries to its per-directory rule builder. Both paths strip the implicit root prefix after filtering.

For an embedded fresh search, compile glob overrides relative to the requested root and leave stdout filtering off. For a CLI search, retain its working-directory and stdout rules.
