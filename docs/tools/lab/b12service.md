# Edit and phase runs

[Source](../../../tools/lab/b12service.py) · [Rust launcher](../bench/src/delivery.md)

Require the B10 fixture ledger, restored trees and the B12 executable digests. Run hot, mixed and resize workloads on three trees. Compare the B11 and B12 services, the instrumented B12 build and B12 with client and service both on CPU 8. The first three use four service workers on CPUs 8, 10, 12 and 14 and an unrestricted launcher. Reverse the complete list on the second seed.

The profile file contains two requests per edit and three final checks. Join only the first request of each pair, including warmups. Convert counters to nanoseconds using the launcher's QPC frequency. Send covers the final file close through handler entry. Receive is the remainder through complete view availability after subtracting send and all measured handler intervals. It includes service framing, publication of the generation and client wakeup. The primary latency results come from the build without instrumentation.
