# Research sequence

| Stage | Deliverable |
|---|---|
| B0 | Establish process times for reference programs on a hash-checked log. |
| B1 | Compare byte classification, mask output and generated instructions on one performance core. |
| B2 | Verify complete literals and regexes. Count each matching line once. Compare sparse and fused newline recovery. |
| B3 | Measure the CLI, I/O, scaling and ordered output. |

B0 and B1 live in `tools/lab`. Future crates will use short names. `scan` will own byte primitives and CPU dispatch. `engine` will own query planning and verification. `cli` will own command options and output. Add syntax and persistent indexing only as separate comparisons.

For B2, retain exact reference matchers. Test adversarial densities, several positives per line, long lines, missing terminators, split reads and fields in reverse order. Keep preloaded-buffer results separate from process timings.
