# Reopen measurements

[Source](../../../../tools/catalog/examples/reopen.rs) · [Reproduction](../../lab/README.md#b32)

Pass a fixture directory containing src, index.sgx and index.sgp, a round count and a pair of nonempty plain ASCII alternatives. Build the expected output by splitting actual source bytes on LF and looking for either substring. Compile once outside the timer.

Alternate which arm opens first. Start a new mapping for every observation. Time the source open and validation, the occurrence attach or construction, and the first complete answer including snapshot construction. Compare every hit and byte after the timer. Drop each pair of mappings before the next observation. The test has a warm filesystem and one long-lived process. Heap bytes measure index vector capacities after the first query. File sizes count separately. The test excludes process launch, offline index preparation and live directory reconciliation.
