# B32 · Preparing a cached read during the save

[Previous signals](../lines/README.md#parked-service-diagnostics) · [Prototype](warm.diff) · [Commands](../../../tools/lab/README.md#b32-preparing-a-read) · [Collector](../../../tools/lab/b32prepare.md) · [Programs](programs.csv)

## Setup

All four variants used the same instrumented i7-14650HX binaries with the [read signal prototype](../lines/signal.diff), retained file handles and the line-based patch finder. The independent process parks between requests. The client verifies that state after 250 ms idle, saves an entire file and immediately asks for one of three registered patterns. It sends no file hint. Both processes run at ordinary priority across all logical CPUs. No keepalive. The monitor still receives standard directory changes and each request reads the entire saved file after close. Both post-close metadata checks remain. The extra query discards its result.

The four experimental modes prepare up to 256 KiB of the original source and read buffer after a single pending path appears. Preparation stops at a page boundary if a request is pending. A synchronous metadata query can delay that check. The new end timestamp lets us measure how often the preparation callback overlaps dispatch. A return from this callback indicates when the service can resume checking its queues. It does not guarantee that all pages were prefetched.

| Setting | Work before dispatch |
|---|---|
| [Prefetch](idleplaintrace/) | Ordinary source and buffer cache hints |
| [Buffer writes](idletouchtrace/) | Replace buffer hints with a zero store every 64 bytes of reusable scratch space |
| [Metadata](idleprimetrace/) | Query the retained file stamp before ordinary cache hints |
| [Both](idleprimetouchtrace/) | Query the stamp before source hints and buffer writes |

Each trial includes 648 measured replies after 12 warmups per seed and workload, split across three trees, three save patterns, two seeds and 36 measured rounds. Pooled p99 is the seventh slowest observation. Within a workload p99 is the maximum of 72 samples. All replies must match the expected bytes and counts on the first try. Counts of misses include times equal to 100 µs. The full timer starts at file close and ends after the client has copied the complete answer. The transaction timer includes the save.

The combined setting ran first on Blood, full CPython, then the smaller CPython subset. The remaining nine processes alternated the other three modes by tree following the [recorded order](../../../../tools/lab/b32prepare.py). Processor placement and system activity varied across processes. These trials can identify promising directions. A sustained performance claim would require longer repeated release runs. No editor compatibility claim follows from retained readers or optional Windows read signals on these disposable local files.

## Results

All 2,592 measured replies and the additional warmups and resets passed. Each process recorded 308 read signal breaks with zero failed arms. All timings are µs. All rows use the experimental signal. The prefetch row repeats the earlier combined setting with the added end-of-callback timestamp. It had 30 misses compared with [29 in that earlier run](../lines/README.md#parked-service-diagnostics).

| Trial | Median / p95 / p99 after close | Misses | Workloads below 100 at p99 | Save p99 | Save through reply p99 |
|---|---:|---:|---:|---:|---:|
| Prefetch | 53.2 / 97.3 / 131.9 | 30 | 0/9 | 370.5 | 453.6 |
| Buffer writes | 53.75 / 98.8 / 151.3 | 31 | 1/9 | 392.7 | 460.4 |
| Metadata | 47.75 / 91.9 / 126.3 | 23 | 1/9 | 430.8 | 513.7 |
| Both | 48.4 / 100.0 / 129.3 | 33 | 0/9 | 422.1 | 492.0 |

Metadata alone cleared Blood hot at 96.9 µs. Buffer writes alone cleared the 725-file CPython resize case at 93.3 µs. The worst individual observation in the buffer trial reached 877.2 µs and is included. See [individual workloads](latency.csv) and [stages](stages.csv).

| Trial | Preparation median / p99 | Overruns / early | File load median / p99 | Transfer median | Other file work median | E-core entries |
|---|---:|---:|---:|---:|---:|---:|
| Prefetch | 15.2 / 64.7 | 35 / 617 | 28.3 / 62.7 | 15.9 | 12.5 | 138 |
| Buffer writes | 15.5 / 72.8 | 33 / 621 | 28.2 / 64.4 | 16.2 | 12.3 | 127 |
| Metadata | 60.5 / 256.9 | 83 / 620 | 21.4 / 63.9 | 15.9 | 4.8 | 111 |
| Both | 61.3 / 227.0 | 63 / 610 | 21.5 / 59.9 | 16.0 | 4.8 | 112 |

**Keep these modes experimental.** The extra query reduced median work around the transfer while the median transfer stayed level. Its preparation often extended into the post-close interval. In the metadata trial 6 of 537 early callbacks that returned by close were associated with missed deadlines. Among early callbacks still running at close, 6 of 83 missed. Another 11 of 28 without an early collection missed. That is a timing association. This trace cannot identify which call blocked or prove that the extra query caused the longer saves. The separate [CPU groups](groups.csv), [phase distributions](segments.csv) and [preparation timing](preparation.csv) preserve those differences. Neither approach improved both the post-close and save-through-reply p99 in these trials.
