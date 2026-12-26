# Candidate and resident checks

[Source](../../../../crates/engine/examples/probes.rs)

Load each materialized tree in sorted order and retain file boundaries. Reproduce the 256 KiB stream cuts for the fixtures, rejecting long lines that would require buffer growth. Count every callback from the probe, even ones skipped by verification on an already selected record. Assert the expected matching line totals. Collect first-byte, distinct-pair and shared-pair chunk counts outside timing.

Then count the same files from resident slices through the buffered engine with one reusable scratch buffer. Both strategies include the buffer copy, plan selection per chunk and verification. Query compilation and loading are excluded. Alternate execution order in pairs of rounds. Each recorded time is one pass. The harness pins this driver to logical CPU 8.
