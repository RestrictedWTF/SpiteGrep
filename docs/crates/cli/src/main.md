# Single-file command

Run `spitegrep [-c] PATTERN [PATH|-]`. A missing path reads stdin. Use `--` before a pattern starting with a dash. Search is case sensitive by default. The command treats the input as LF-delimited text, preserves CR and NUL bytes, and adds LF to a selected unterminated record. It buffers up to 128 KiB of output. With `-c`, only a positive count is printed. Status is 0 for matches or a closed output pipe, 1 for no matches and 2 for errors.

The default selects Archmage when available and uses sparse line recovery. Select `--backend=scalar|archmage|ispc|highway` and `--strategy=sparse|fused|filtered|regex` to run comparisons. External backends require the native feature. The flags `-a`, `--text`, `--no-config`, `--color=never` and `-j1` describe existing behavior. There is no recursion, binary detection, color or parallel execution.
