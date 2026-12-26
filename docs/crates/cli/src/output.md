# Formatted search

[Source](../../../../crates/cli/src/output.rs)

Rich searches use the Rust libraries grep-regex, grep-searcher and grep-printer from the ripgrep project. These libraries run inside this process. No rg binary or shell command is invoked. The CLI uses this path for structured output, context, byte offsets, columns, replacement, word and whole-line matching, multiline expressions, multiple patterns and other combinations outside the ordinary plan. Explicit backend and probe settings apply to the native plan only.

Use `-o`, `-b`, `--column`, `-A`, `-B`, `-C`, `--heading`, `--color=always`, `--vimgrep`, `--json`, `--count-matches`, `--include-zero`, `--files-without-match`, `-l`, `-q`, `-0` and `--null-data` as appropriate. `-r` replaces only the displayed text. Each input has a separate sink. JSON ends with one combined statistics record.

For inverted searches with a match limit and trailing context, match line by line. Stop selecting at the requested count and use the context separator for the following lines. Selected and adjacent records remain distinguishable even when a following line would otherwise also be selected.
