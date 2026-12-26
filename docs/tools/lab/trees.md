# Pinned source trees

[Source](../../../tools/lab/trees.py)

Read tracked files from three pinned public Git commits via git archive. Select the listed language extensions and subdirectories. Omit dot components, NUL-bearing files and UTF-8 BOMs. Materialize raw bytes without checkout newline conversion under target/b3/trees. Existing trees must match. Each manifest digest covers sorted UTF-8 relative names followed by NUL and the raw SHA-256 of each file.

Build expected per-file line counts and matching records using Python byte regexes. Canonicalize relative path separators and order file groups lexically. Preserve every record and its order within its own file. Compare every result after the process timer stops. Directory receipt lengths and digests refer to canonical output. Git checkouts, extracted source and matched text stay outside version control.
