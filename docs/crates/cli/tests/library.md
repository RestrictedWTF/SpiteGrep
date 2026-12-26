# Library contract

[Source](../../../../crates/cli/tests/library.rs)

Exercise the external crate interface with one query slot, optional result caching and lazy trigram filtering. Verify raw content bytes, invalid-pattern recovery, buffer clearing, matching-line counts, edits, additions and removals. Reject invalid worker counts and query capacity before opening the tree.

The retained-reader test interleaves in-place saves and file replacement, sometimes rearming before search, sometimes twice after it and sometimes leaving refill to the next call. Each query checks the entire large repeated-line vector and count. Deleting the final file must invalidate the retained result.
