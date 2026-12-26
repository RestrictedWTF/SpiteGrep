# Tree benchmark

[Source](../../../../tools/bench/src/tree.rs) · [Fixture preparation](../../lab/b7.md)

`launch CPUS ROUNDS SEED tree EXE NAME` takes a comma-separated CPU list and one of `python`, `rust` or `cpp`. The number of distinct CPUs sets the worker count. Randomize four one-shot commands and two sessions per round. The same command binary handles every arm. Require status success, empty stderr and exact path-prefixed bytes from the independent oracle for counts and lines. Session totals must also match.

Each session loads once, counts both patterns, then shuffles the four warm requests. Reverse the starting pattern every round. Measure request writes through receipt of the terminal frame with all data transferred. Record cumulative times through the first and second count from before process creation. Those include earlier client work. Check results before using the samples. Time quit through child completion separately.

After warm requests, read current process working set and handle count once. These samples are attached to the ready row for storage. They are neither launch measurements nor peak or private memory. Windows working set includes shared pages.
