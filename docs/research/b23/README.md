# B23 · The cost of everyday search options

26 December 2026 · i7-14650HX · Windows 10 x64 · unrestricted scheduling · fresh process per query

[Command](../../crates/cli/src/command.md) · [Decision](../../decisions/0023-selection.md) · [Reproduction](../../tools/lab/README.md#b23) · [Builds](programs.csv) · [All rounds](fresh.csv) · [Per-pass, pooled and p95](summary.csv)

Adding one-shot ignore rules, globs, binary detection, case folding and rich formatting changed the ranking. SpiteGrep still had the lowest median on the original 50 MB regex and literal. The default folder count rose from 27.79 to 50.35 ms. bgrep and ripgrep 16 both finished that folder search sooner.

## Measured CLI results

Times in ms. Each cell is a median over 40 launches. Commands use four workers on CPython and a single worker on the log and compiler. The generated tree uses each tool's default. Every stdout, stderr and exit code was checked. Include pipes, process creation and exit. No service, explicit CPU selection, priority changes or warm application results. All runs used warm Windows file data. The [runner](../../../tools/lab/b23.py) rotated executable order across two passes and excluded two warmups per program and case per pass. There are 3,360 measured launches.

| Workload | B22 | B23 | bgrep 0.1.9 | rg 14.1.0 | rg 16.0.0 |
|---|---:|---:|---:|---:|---:|
| Log literal count | 13.63 | 14.13 | 14.71 | 48.10 | 26.62 |
| Log literal, text mode | 13.20 | 13.42 | 14.13 | 46.35 | 25.71 |
| Log regex, piped | 23.56 | 23.91 | 71.83 | 84.40 | 62.69 |
| Compiler proxy, numbered | 57.37 | 77.51 | 69.22 | 177.45 | 89.25 |
| Generated tree count | 27.79 | 50.35 | 38.47 | 92.81 | 42.44 |
| Same tree, no ignores and text | 27.98 | 28.62 | 38.02 | 87.72 | 39.43 |
| CPython full lines | 28.55 | 43.95 | 35.49 | 81.32 | 35.29 |
| CPython regex count | 26.86 | 43.39 | 37.42 | 81.71 | 36.08 |
| CPython absent | 26.39 | 43.22 | 33.16 | 76.38 | 34.12 |
| Log folded error | — | 27.74 | 14.63 | 51.02 | 29.28 |
| Log folded absent | — | 26.28 | 14.36 | 48.19 | 26.93 |
| Log folded phrase | — | 44.30 | 16.64 | 62.79 | 46.86 |
| CPython folded symbol | — | 66.42 | 33.65 | 81.31 | 35.76 |
| CPython C glob | — | 34.51 | 14.50 | 50.75 | 17.67 |
| Same glob with columns | — | 34.57 | 14.60 | 48.51 | 16.93 |
| Frequent two-byte count | 20.75 | 21.10 | 19.56 | 61.41 | 36.74 |
| Absent two-byte count | 21.22 | 21.42 | 13.78 | 45.94 | 25.58 |
| Absent long literal | 12.85 | 13.10 | 13.94 | 47.39 | 25.27 |

B22 has no equivalent for the six new option combinations. The compiler uses the [B12 public proxy](../b12/README.md). The generated tree contains no binary files or ignore rules, so both tree commands select identical records. The raw control and small log changes point to directory traversal as the first experiment. Folded literals and two-byte needles also deserve separate measurements.

The native path implements the ordinary line and count searches. B23 uses the ignore crate for selection and the grep family of Rust libraries from the ripgrep project for complex search and output, including the column case. These results compare complete binaries. The packages have different build settings and feature sets.

## Correctness

See [integration fixtures](../../crates/cli/tests/everyday.md) and [differential protocol](../../tools/lab/b23diff.md). The initial comparison mixed nondeterministic file order with genuine output differences. The ordered campaign explicitly requests path order for walks and multiple inputs. Binary detection now covers the entire read before complete line blocks are emitted, including a partial final record. The limited inverted context path uses a line matcher.

[Ordered results](B23.csv) cover 28,000 generated commands. 27,972 agree on stdout after JSON timing normalization, exit status and stderr presence. In 25 limited inverted context searches, SpiteGrep marks the trailing context with a dash while rg 16 prints a colon. The reference had no ordinary search outcome in three cases. The harness retains both categories separately. There were zero other differences. This is a compatibility sample, with known differences and no claim of full parity.
