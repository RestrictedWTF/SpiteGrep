# Process contract

Run the actual executable with piped stdin. Assert output for a line with several matches, CRLF, embedded NUL, an unterminated final record and a leading dash in the pattern. Verify the count, no-match exit and failure status for invalid regex, backend or flag.
