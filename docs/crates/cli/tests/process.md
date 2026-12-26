# Process contract

Run the actual executable with piped stdin. Assert output for a line with several matches, CRLF, embedded NUL, an unterminated final record and a leading dash in the pattern. Verify the count, no-match exit and failure status for invalid regex, backend or flag.

The file test compares mapped and split input against serial regex output using a long record, many repeated matches and a missing final LF. Directory checks cover an empty file, skipped dot file, nested paths, count prefixes and ordered matching lines with one or four workers.

The B5 directory test checks an empty tree and 63 files in reverse creation order, including Unicode names, varying sizes, binary bytes and multiple matches. Compare complete count and line output to serial search with both scheduling policies at two, four and eight workers.
