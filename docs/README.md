# Documentation

- [Architecture decision](decisions/0001-lab.md)
- [Research sequence](planning/roadmap.md)
- [Processor selection](tools/lab/host.md)
- [B0 reference runs](tools/lab/baseline.md)
- [Native build](tools/lab/build.md)
- [Kernel contracts](tools/lab/src/kernels.md)
- [Driver and differential tests](tools/lab/src/main.md)
- [Scalar control](tools/lab/native/scalar.md)
- [ISPC](tools/lab/native/bytes.md)
- [Highway](tools/lab/native/highway.md)
- [Measurement launcher](tools/lab/measure.md)
- [Disassembly export](tools/lab/assembly.md)
- [Statistics](tools/lab/summary.md)
- [Reproduction guide](tools/lab/README.md)
- [Run manifest](research/i7-14650hx/manifest.md)
- [B0 and B1 results](research/i7-14650hx/README.md)

## B2

- [Search decision](decisions/0002-search.md)
- [Pair classifier](crates/scan/src/lib.md) and [mask tests](crates/scan/tests/masks.md)
- [Native build](crates/scan/build.md), [ISPC](crates/scan/native/lanes.md) and [Highway](crates/scan/native/pairs.md)
- [Query plans](crates/engine/src/plan.md), [line search](crates/engine/src/lib.md) and [parity tests](crates/engine/tests/parity.md)
- [Command](crates/cli/src/main.md) and [process tests](crates/cli/tests/process.md)
- [Resident driver](crates/engine/examples/measure.md), [launcher](tools/lab/b2.md) and [analysis](tools/lab/compare.md)
- [B2 results and raw samples](research/b2/README.md)

## B3

- [Input and parallelism decision](decisions/0003-input.md)
- [Windows file and directory input](crates/cli/src/input.md)
- [B2 process attribution](tools/lab/phases.md)
- [Pinned source fixtures](tools/lab/trees.md)
- [Process suite](tools/lab/b3.md) and [statistics](tools/lab/results.md)
- [B3 results, controls and samples](research/b3/README.md)
