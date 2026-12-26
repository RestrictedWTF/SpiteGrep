# Process contract

Run the actual executable with piped stdin. Assert output for a line with several matches, CRLF, embedded NUL in explicit text mode, an unterminated final record and a leading dash in the pattern. Verify the count, no-match exit and failure status for invalid regex, backend or flag.

The file test compares mapped and split input against serial regex output using a long record, many repeated matches and a missing final LF. Directory checks cover an empty file, skipped dot file, nested paths, count prefixes and ordered matching lines with one or four workers.

The B5 directory test checks an empty tree and 63 files in reverse creation order, including Unicode names, varying sizes, binary bytes and multiple matches. Compare complete count and line output to serial search with both scheduling policies at two, four and eight workers.

Compare automatic directory order with explicit serial search. Check an input above the file parallelism threshold including an unterminated tail. Repeat with a live writer and check rejection of the snapshot index on stdin.

Check one-based line numbers across split records, empty lines, CRLF, an unterminated suffix, mapped input and parallel directory traversal. Verify that count takes precedence.
