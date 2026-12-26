# Daily-use integration suite

[Source](../../../../crates/cli/tests/everyday.rs)

Use isolated directories to check layered ignore files, negation, hidden paths, globs, file types, size and depth. Exercise explicitly named and discovered binary files under serial, parallel and mapped reads. Check UTF-8, case folding, smart case, fixed strings, context, replacement, numbered JSON fields and exit statuses. Expected bytes are specified without running another grep.

B24 runs nested ignored files, a restricted glob, file listings and quiet output through every scheduler at one and four workers. Expected path order is fixed.

B26 changes source files and ignore rules between calls using the same PathOptions. Check rooted glob selection, line numbers, case folding, paths, bad patterns, worker limits and rejection of stdin.
