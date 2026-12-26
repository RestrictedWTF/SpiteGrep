# B29 · Can a saved index make a new query cheap?

26 December 2026 · i7-14650HX · Windows x64 · single-threaded release · filesystem data warm

The mapped 16-bit table narrowed the CPython pair query to 346 of 3,196 files in **2.6 µs median**. Searching the candidates and returning all 5,062 relative-path lines took **1.855 ms**. Opening, validating and counting a single symbol in a new mapping took **32.67 ms**. Reuse determines whether this design pays off.

[Decision](../../decisions/0029-catalog.md) · [Archive contract](../../tools/catalog/src/lib.md) · [Driver](../../tools/catalog/examples/measure.md) · [Commands](../../tools/lab/README.md#b29) · [Costs](cost.csv) · [Restart](restart.csv) · [All queries](summary.csv)

## Resident searches

Medians in µs over 32 rounds per cell with two excluded warmups. Precompiled queries, no cached results. Rotate direct scan, original per-file signatures, saved snapshot and a byte-reconciled view. Every count and all output bytes must equal the line-based reference. Time an isolated candidate pass, then count and full-line calls that each independently repeat selection. This ordering warms the filter before count and the source before full lines. Full lines include relative names, so their byte lengths differ from the B22 absolute-path workload.

| Corpus and query | Files selected | Filter only | Count, all files | Count, mapped | Lines, mapped |
|---|---:|---:|---:|---:|---:|
| CPython PyErr_SetExcInfo | 7 | 1.85 | 4,299.3 | 46.0 | 23.75 |
| CPython PyErr_SetString | 306 | 2.0 | 3,958.75 | 1,114.2 | 1,135.25 |
| CPython SetString or Format | 346 | 2.6 | 6,118.75 | 1,856.65 | 1,855.35 |
| Blood BirWire | 109 | 1.7 | 12,032.9 | 507.15 | 499.65 |
| Blood BirInst | 220 | 2.1 | 11,955.1 | 1,042.1 | 1,061.7 |
| Blood BirInst or BirBlock | 254 | 3.2 | 18,414.7 | 1,816.75 | 1,742.2 |

The CPython pair is `PyErr_SetString|PyErr_Format`. For this query the older signatures took 262.0 µs for selection, with a 2,002.8 µs count. The transposed row lookup recovered much of the filtering cost. The scan still dominates for frequent symbols. A query without a safe required literal, such as the folded symbol, searches every file. The benchmark includes those cases as controls.

## Persistence costs

Each archive stores all raw documents, names and a fixed-width inverted bit table. At 16 bits CPython occupies 96,782,896 bytes for 70,423,143 input bytes. Blood occupies 267,884,544 for 216,212,329. The 16-bit profiles took 300 and 669 ms to create in one observation, excluding input load and cloning. This includes encoding, checksum, writing and syncing. The build observations vary substantially. See [all recorded costs](cost.csv).

| Corpus | Address bits | Archive MB | Map, validate and count one symbol, median ms | Candidates |
|---|---:|---:|---:|---:|
| CPython | 12 | 72.2 | 25.74 | 365 |
| CPython | 16 | 96.8 | 32.67 | 306 |
| CPython | 18 | 175.4 | 57.52 | 306 |
| Blood | 12 | 219.7 | 76.21 | 1,043 |
| Blood | 16 | 267.9 | 87.35 | 220 |
| Blood | 18 | 422.0 | 135.24 | 220 |

Each restart opens a new mapping in a running process and validates every saved generation. The checksum and schema checks together occupied 31.47 ms on CPython and 86.24 ms on Blood at 16 bits. This is more work than the [B22 signature-only study](../b22/README.md). Exact reconciliation with an already resident sorted source list added a median 5.80 and 17.17 ms respectively. Live filesystem reads are additional. The separate command's live mode reads every document. It does not claim to remove directory IO.

The archive is a point-in-time copy, suitable for trusted local sources. Avoid exposing archived source bytes. New and modified documents bypass negative filtering in a live view. [Tests](../../tools/catalog/tests/answers.md) cover restored timestamps, additions, removals, truncation, invalid data and output agreement. The archive is an isolated experiment and is never consulted by ordinary CLI searches.
