# Command

[Source](../../../../crates/cli/src/main.rs)

Run `spitegrep [-c] [-jN] PATTERN [PATH|-]`. A missing path reads stdin. Use `--` before a pattern starting with a dash. Search is case sensitive by default. The command treats input as LF-delimited text, preserves CR and NUL bytes, and adds LF to a selected unterminated record. It buffers 128 KiB of output. With `-c`, only positive counts are printed. Status is 0 for matches or a closed output pipe, 1 for no matches and 2 for errors.

The default selects Archmage when available and uses automatic planning. Select `--backend=scalar|archmage|ispc|highway` and `--strategy=auto|first|sparse|fused|filtered|regex` to compare engines. Auto chooses adaptive SIMD positions for eligible Archmage literal alternatives. First retains the B3 first-byte scan. External backends require the native feature. The flags `-a`, `--text`, `--no-config`, `--color=never` and `--no-ignore` describe existing behavior.

[Input](input.md) accepts one file or directory. Workers range from 1 through 64 with a default of 1. Stdin always runs serially. Set `--buffer-kib=N` for a starting capacity of 1 through 4096 KiB per worker. The default is 256. Use `--mmap` only on a stable, single file with one worker. `--no-mmap` selects streaming.

Directory searches with multiple workers default to `--schedule=queue`. Use `--schedule=static` to divide a sorted path list into contiguous groups. Both preserve per-file and path ordering. The scheduler option has no effect on stdin, serial searches or single-file partitioning.

Use `--session [--no-mmap] FILE` for [persistent requests](session.md). Supply one regular file, one worker and no positional pattern or `-c`. Send the pattern and output mode in each request. Sessions map by default. The last explicit mapping flag wins.

For a directory use `--session --tree [-jN] [--mmap] DIR`. The default copies regular files into an in-memory snapshot. `--no-mmap` also selects the snapshot for a tree. `--mmap` uses guarded views and requires stable files. `--schedule` and `--buffer-kib` do not change tree sessions. See [tree search](tree.md).
