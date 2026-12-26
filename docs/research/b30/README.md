# B30 · Search new patterns without an answer cache

26 December 2026 · i7-14650HX · Windows x64 v3 · single-threaded release · default scheduling

In 1,024 distinct queries per corpus the resident index returned complete lines in **7.0 µs median on CPython** and **9.6 µs on Blood**, including query compilation. The workload favors selective patterns. Its median answers were two and four lines. Copying all 5,062 CPython pair hits took **117.5 µs median**, a 13.2× improvement on the same run's mapped trigram search. That larger result missed 100 µs at p95 on both trees.

[Decision](../../decisions/0030-words.md) · [Index](../../tools/catalog/src/words.md) · [Driver](../../tools/catalog/examples/terms.md) · [Commands](../../tools/lab/README.md#b30) · [All distributions](summary.csv) · [CPython samples](cpython/times.csv) · [Blood samples](blood/times.csv)

## New queries

Median / p95 / p99 in µs. The comparison uses the same mapped [B29 archive](../b29/README.md), with either per-file trigram selection and search or an additional index of identifier occurrences. Each new pattern is compiled independently in each arm. No compiled expression or answer survives to the next measurement. Reuse scratch capacity. Alternate which arm runs first and balance adjacent pairs. A separate byte search runs before each group and warms the source. This measures resident calls, excluding process startup, reading, validation and index construction.

| Tree | Trigram lines | Indexed lines | Indexed count | Indexed lines below 100 µs |
|---|---:|---:|---:|---:|
| CPython | 38.6 / 1,295.9 / 2,291.2 | 7.0 / 87.0 / 114.6 | 6.55 / 83.1 / 98.3 | 1,003 / 1,024 |
| Blood | 286.05 / 5,226.2 / 7,961.1 | 9.6 / 98.9 / 143.8 | 8.9 / 96.6 / 124.2 | 979 / 1,024 |

Use 256 each of sampled ASCII identifiers, interior substrings, constructed misses and pairs of identifiers. These are substring searches. A quarter are misses by design. The paired expressions alone took 48.5 / 103.0 / 166.1 µs for CPython lines and 74.3 / 129.3 / 203.7 for Blood. They still construct a regex even when both sides are plain literals.

## Fixed expressions

Each cell contains 256 measured calls after four warmups. Compile the expression outside timing. Reconstruct full output in a caller-owned vector with relative paths on each call. These record lengths differ from the absolute paths in B22. Every count and every byte passed validation.

| Query | Hits | Bytes | Count median / p95 µs | Lines median / p95 µs |
|---|---:|---:|---:|---:|
| CPython PyErr_SetString | 3,157 | 263,459 | 9.65 / 14.5 | 68.4 / 91.3 |
| CPython pair | 5,062 | 412,134 | 15.9 / 24.4 | 117.5 / 171.7 |
| CPython pair after reconciliation | 5,063 | 412,227 | 58.05 / 84.6 | 142.9 / 195.3 |
| CPython return | 88,871 | 5,446,247 | 169.65 / 252.2 | 1,719.1 / 2,017.1 |
| Blood BirInst | 2,020 | 279,559 | 6.0 / 9.9 | 46.45 / 61.7 |
| Blood pair | 3,229 | 487,046 | 10.85 / 17.2 | 84.4 / 109.7 |
| Blood pair after reconciliation | 3,230 | 487,179 | 33.05 / 44.1 | 102.55 / 135.0 |

Pairs are `PyErr_SetString|PyErr_Format` and `BirInst|BirBlock`. Reconciled calls scan the modified bytes and merge results with surviving indexed lines. Timings exclude editing and reconciliation. This does not measure watcher latency or guarantee freshness. The [tests](../../tools/catalog/tests/answers.md) also cover replacement, insertion, deletion and fallback queries.

## Up-front costs

Building from the validated mapped data took [512 ms and 84.9 MB for 293,858 terms](cpython/build.csv) and [1,558 ms and 219.5 MB for 530,003 terms](blood/build.csv), one build per tree. These are retained vector capacities just after building. Add the 96.8 MB and 267.9 MB archives, temporary allocations and query buffers. Only the source and trigram table persist. A single search rarely justifies this setup. The standalone CLI, PowerShell module and native SDK do not use this experimental index.
