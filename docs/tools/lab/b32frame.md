# Comparing the client before submission

[Source](../../../tools/lab/b32frame.py) · [Results](../../research/b32/frame/README.md)

Copy the two instrumented clients to separate temporary directories with the same host. Alternate them by tree, starting with the changed client on CPython 725 and Blood. Each program uses the prime policy. Each phase sample joins the first reply by serial and verifies it against the scheduled changes. The client checks the complete copy against the oracle after timing. Check identical host and differing client hashes, matched inputs and output sizes by case, seed and round, and the [request timing bounds](b32handoff.md).

The stages table reports elapsed µs. Before spans write return through the start of the request state swap. Handoff runs until the host validates readiness. Decode runs to the handler. Dispatch includes all three. Read covers the complete file load. Apply runs from host publication through client application. Finish ends after the owned copy is ready. Full uses the independent post-close timer. Transaction includes the write.

A warm pass measures 720 requests per tree and client. Idle measures 216 after 250 ms each. The [regular release comparison](b32pair.md#pairing-clients-instead) uses six warm passes and one idle pass with tracing disabled.

For an independent release check the verify mode runs six warm tree orders followed by one parked order with 120 measured rounds per seed. The regular analyzer validates all observations and the verifier requires the same host and client digests in both runs. This mode benchmarks one build and produces pooled.csv from individual times.

## Comparing hosts

The warm-hosts and idle-hosts modes hold the client fixed and alternate two hosts. Require exactly one executable to change between the two pairs. Include the final drain interval in the host comparison. Where the trace includes duplicate_writes, coverage.csv lists measured requests, requests with a repeat, repeated records and the maximum per request. A missing column in the older host is unobserved. See the [commands](README.md#b32-duplicate-notifications).

For host comparisons, late.csv keeps the complete clock and disjoint intervals in nanoseconds for every post-close miss, plus the largest interval and processor samples at host entry and client finish. Each interval set reconciles to the elapsed time on the common clock. The independent client timer determines misses. The stages table includes the same intervals in µs as well as the aggregate dispatch and read timings. Never add those aggregates to their components.
