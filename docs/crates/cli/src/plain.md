# Native output path

[Source](../../../../crates/cli/src/plain.rs)

Use the engine directly for ordinary matching-line counts, lines and numbered records. Check bytes for NUL as they enter the read buffer so even an unterminated trailing record can mark that block binary. Discovered binary files are skipped by default. Explicit inputs and `--binary` convert NUL into a line separator for matching and report the first detected offset for positive line output. `-a` preserves NUL as payload. A leading UTF-8 BOM is removed. UTF-16 transcoding is outside this path.

Each split range owns an absolute offset. Merge partial counts in input order. With binary reporting, discard partial vectors and emit a single notice. Serial streaming can already have printed earlier buffers before a late NUL. Matching-line output adds LF to an unterminated final record and preserves CR. Use `--crlf` to change regex line semantics.
