# B32 · Processor placement and notification timing

[Source](../../../tools/lab/b32cores.py) · [Trace join](b32trace.md) · [Results](../../research/b32/wake/README.md)

Run `python tools/lab/b32cores.py DIRECTORY --capture` once on the machine under test. The tool reads Windows CPU set information, checks that the logical processors use one group and writes cpus.csv. Do not overwrite the captured topology with data from a different host. The analysis expects two efficiency classes and labels the higher class P. It does not change CPU selection.

Run the same command without the capture switch for offline analysis. Each idle trial folder must start with idle, end with trace and contain 216 measured calls per tree. Reuse the B32 trace join and recheck the answer sizes, counts, query IDs and masks across arms. Summarize only complete trials.

* groups.csv separates the processor class at server entry, callback timing and post-close deadline. A changed CPU number at exit indicates different endpoints. Matching numbers do not exclude a switch during the interval.
* segments.csv reports phase times in µs. File overhead subtracts the timed transfer from file loading. Host measures handler entry through sink publication. Delivery includes IPC publication, the client applying changed blocks and finishing its private copy. Transaction includes the save.
* stages.csv and latency.csv retain the original trace breakdown by tree and save type. Each case has 72 samples. Nearest-rank p99 is the maximum in those small groups.

The early group requires that the watcher recorded a newly collected path during the save, by the file-close timestamp. Other includes callbacks after close, earlier callbacks outside the save window and requests without a recorded callback. A collection is a timing marker. It does not establish when Windows issued a notification or prove the cause of a scheduler delay.

## Phase sensitivity

Run `python tools/lab/b32cores.py docs/research/b32/lines --sensitivity` from the repository root. The [offline replay](../../research/b32/lines/README.md#phase-sensitivity) joins the original events, subtracts a fraction of selected elapsed times from each post-close sample, then recomputes the nearest-rank percentiles and miss counts. The zero-reduction rows retain measured full_ns. max_clock_delta_ns compares that duration with the difference between finished and closed. The cuts round down to integer nanoseconds.

Read includes the transfer and file checks. Compare includes the remaining refresh bookkeeping after drain and read. Delivery spans publication through the complete private copy. Within each combination the intervals are disjoint. The replay holds scheduling, cache state, overlap, the save duration and all other phases fixed. It cannot predict the side effects of a code change.

The CPU grouping function accepts an optional list of idle trial names. The [reader comparison](b32reader.md) limits this pass to modes with all three trees. The pilot and the full analysis count each shared CPython request once within their respective tables.
