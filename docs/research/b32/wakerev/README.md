# B32 · Reversing page preparation only on wake

**Keep forward order.** After 250 ms idle, four of nine workloads reached a post-close p99 below 100 µs with either host. The candidate reduced pooled p99 by 3.4 µs but missed 29 deadlines versus 24 with the current host. All three resize p99s increased, repeating the direction of the [unconditional reversal](../buffers/README.md#release-check). The candidate stays in the lab.

[Decision](../../../decisions/0032-postings.md#page-order-after-a-read-break) · [Reproduce](../../../tools/lab/README.md#b32-page-order-on-wake) · [Read the clocks](../../../tools/lab/b32deadline.md) · [Interactive report generator](../../../tools/lab/b32view.md)

## Release comparison

The [candidate](wake.diff) visits page pairs in descending order only on the branch that queries metadata on the immutable archive. That branch requires an actual wake, one successful read break, an empty previous batch, a single eligible changed path, both buffers and no pending request at the guard. Both versions stop preparing at page boundaries when interrupted. Each prepares at most 256 KiB apiece of archived source and read destination. The full live read and both file stamp checks still run on the request path.

On the i7-14650HX with Windows 10 Pro 19045 and x86-64-v3 release builds, run one fixed client with two independent prime hosts in separate trials. Both use ordinary priority, all 24 logical processors, retained handles, automatic notifications and three registered queries. The editor sends no hints. Keep the existing bounded polling windows. Check that the listener is parked before each idle save. The tests use in-place writes on compatible local files. The default reopen policy remains available for editors that replace files or require exclusive access.

Before is the forward control. After is the candidate. Start with the candidate on the small CPython tree, the control on full CPython and the candidate on Blood. This reverses the first positions of the previous release experiment. Alternate by pass and tree during all six permutations of the [warm run](release/warm/pooled.csv). The [idle run](release/idle/pooled.csv) uses one pass with 250 ms before every save. [Warm binaries](release/warm/programs.csv) and [parked binaries](release/idle/programs.csv) match. The control and candidate do not run concurrently.

Each arm has 12,960 measured warm searches and 2,160 parked searches. Check the first reply against the count and byte oracle. Compare input identities, output lengths and payload lengths across hosts, including the twelve warmups per case and seed. The post-close clock starts just after the save returns and ends with a complete private copy. Transaction includes the write. All times are µs. At nearest-rank p99, a parked workload fails with three misses in 240 searches. Exactly 100 µs counts as a miss.

| Run | Post-close median / p95 / p99 | Misses | Workloads below 100 at p99 | Write p99 | Transaction p99 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Warm before | 18.4 / 31.3 / 61.5 | 42 | 9/9 | 126.0 | 169.1 |
| Warm after | 18.2 / 31.1 / 65.2 | 47 | 9/9 | 108.7 | 154.4 |
| Idle before | 41.4 / 74.6 / 107.6 | 24 | 4/9 | 355.3 | 422.3 |
| Idle after | 41.9 / 75.1 / 104.2 | 29 | 4/9 | 356.6 | 430.0 |

| Tree and edit | Warm p99 before → after | Parked p99 before → after | Parked misses before → after | Parked p95 after | Transaction p99 after idle |
| --- | ---: | ---: | ---: | ---: | ---: |
| CPython 725 hot | 85.6 → 54.4 | 114.5 → 91.4 | 4 → 1 | 77.5 | 401.8 |
| CPython 725 mixed | 65.4 → 70.3 | 129.4 → 109.8 | 4 → 5 | 76.5 | 412.3 |
| CPython 725 resize | 82.8 → 42.7 | 97.6 → 110.3 | 2 → 5 | 73.5 | 459.8 |
| CPython 3,196 hot | 54.0 → 60.9 | 86.9 → 87.2 | 1 → 1 | 74.4 | 396.3 |
| CPython 3,196 mixed | 47.5 → 67.7 | 107.6 → 92.1 | 3 → 1 | 78.0 | 451.4 |
| CPython 3,196 resize | 39.1 → 67.4 | 109.4 → 157.6 | 4 → 9 | 91.0 | 542.6 |
| Blood 6,228 hot | 51.7 → 54.2 | 123.4 → 102.7 | 4 → 3 | 64.1 | 395.1 |
| Blood 6,228 mixed | 58.2 → 74.3 | 94.1 → 100.3 | 0 → 3 | 74.8 | 437.1 |
| Blood 6,228 resize | 46.4 → 74.4 | 87.0 → 90.2 | 2 → 1 | 69.5 | 407.6 |

[Warm by query](release/warm/clocks.csv) · [Parked by query](release/idle/clocks.csv)

A lower pooled percentile can coexist with more misses. The pooled idle p99 is the 22nd slowest search. The number of searches at or above 100 µs depends on the surrounding values too. The candidate added one miss on CPython 725, three on CPython 3,196 and one on Blood. With each parked pair observed once, these differences do not establish repeatable effects.

## Large and small replies

| Parked pattern | Control p99 | Candidate p99 | Control misses | Candidate misses |
|---|---:|---:|---:|---:|
| Largest | 115.9 | 107.4 | 14 | 10 |
| Middle | 95.9 | 95.3 | 5 | 7 |
| Smallest | 93.7 | 104.2 | 5 | 12 |

Each pattern has 720 measurements across the three trees. The [control client](release/idle/idlebefore1/) produced 272.96 MB for the largest pattern. It wrote 239.52 MB while waiting for the service, of which 197.04 MB remained usable at their final offsets. This leaves 75.92 MB to write during final assembly, including unstaged data. Decimal MB here measure logical client output. They exclude padding, page updates and allocation traffic. The smallest pattern did no speculative copying and still missed five times.

## Where the deadline passed

The [two previous full traces](../cycles/README.md) include separate timestamps for the service writing the response and the client staging a private copy. These happen concurrently. Use 100 µs after the traced file close as a checkpoint, and the original full timer to select misses. Count a late service marker and a late staging marker together if both exceed the budget. Otherwise classify the first checkpoint that reaches the threshold. The service marker precedes mailbox publication. Observation includes signaling and waiting for the client to notice. The final bucket includes the remaining private copy and the small offset between timer and trace boundaries.

| Earlier idle trace | Full misses | Both | Service only | Staging only | Observation | Applying updates | Remaining |
|---|---:|---:|---:|---:|---:|---:|---:|
| Pilot | 26 | 0 | 14 | 2 | 4 | 1 | 5 |
| Dispatch | 32 | 0 | 17 | 4 | 5 | 1 | 5 |

In 31 of 58 misses the service had already used the budget at its marker. In another six, staging reached the threshold while the service marker was earlier. In the remaining 21 both markers were below 100 µs. Nine of the ten misses in the last bucket involved the largest query. A checkpoint identifies where time ran out. It cannot establish which instruction, thread or interrupt caused the delay. See [individual misses](history/crossings.csv) and [workload percentiles](history/deadlines.csv).

## Did the policy reach parked requests?

The separate [diagnostic build](wake-trace.diff) counts visits to source and destination page pairs. In 2,160 warm requests it recorded 2,143 with forward visits and 17 with no visits. None reversed. In 648 parked requests it recorded 646 with a parked break, 638 with an archive probe and 629 with at least one reverse visit. The other 19 visited no pages. None visited forward. The checks count hints issued, without measuring cache residency. See [visits by workload](phases/pages.csv).

The instrumented parked run had seven misses for the control and three for the candidate. Its pooled p99 was 100.5 and 95.8 µs respectively. With only 72 samples in each workload, the diagnostic per-workload p99 is the maximum. The longer release comparison remains the basis for the decision. [Trace checkpoints](phases/deadlines.csv) · [Individual misses](phases/crossings.csv) · [Warm traces](phases/warm/) · [Parked traces](phases/idle/)

Across the two new comparisons, the byte oracle covered 30,240 measured release replies and 5,616 measured instrumented replies, plus warmups. After removing the experiment, the code sections of both clients and both hosts matched their original control builds. A further 2,376 warm saves passed with the rebuilt regular programs. The three trees matched the original fixture bytes.
