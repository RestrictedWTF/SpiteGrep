# B32 · Can the watcher read ahead of the request?

[Prototype](early.diff) · [Commands](../../../tools/lab/README.md#b32-early-file-reads) · [Checks](../../../tools/lab/b32early.md) · [Binaries](programs.csv)

## Design

The [earlier trial](../prepare/README.md) warmed metadata. This test tries to move the actual read into the save. It uses a Windows read oplock on a separate asynchronous handle. Microsoft describes [how a grant is reported](https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/granting-oplocks) and [which writes break the read request](https://learn.microsoft.com/en-us/windows-hardware/drivers/ifs/irp-mj-write2). These documented rules have limits, including the distinction between ordinary and paging I/O. This prototype is confined to the controlled local in-place workload.

* The **control** uses the same read signals and ordinary prefetch, then reads the saved file after the request arrives.
* **Immediate** attempts a new read oplock after a break, reads the file and checks its stamp. A second break can trigger one retry if the client has not requested an answer yet.
* **Next event** first prefetches and looks for another directory notification for up to 180 µs or until the request interrupts it. A matching path permits one early attempt. This polling time is additional to the mailbox budget.
* Each **shadow** setting compares every accepted candidate byte for byte against the ordinary post-request read. The **reuse** setting swaps the candidate buffer into the reader when the checks pass. Rejected candidates take the ordinary path. The query still compares the saved bytes against the mapped generation and produces the complete private result.

The experiment checks the file identifiers of the two handles during rearming. It restricts speculative reads to a single pending path, no structural or lost events, previous size up to 256 KiB and a read buffer with 4 KiB growth allowance. Length must agree after reading. A further break observed before refresh invalidates the candidate. Size and creation and modification times must match when the request arrives. These checks and the shadow tests do not prove freshness under every race. This is a research patch only. The shipped reader continues to read after dispatch.

## Scope

Independent catalog host, CPython 3,196 files, three registered queries and the movable private copy with retained handles. The driver checks the parked state after 250 ms idle, saves, then requests a query without sending the path. The complete first answer must pass the count and byte checks. No affinity, priority changes or scheduled wakeups. Each variant includes 216 timed replies across three edit cases and two seeds after 12 warmups per case and seed. Pooled p99 is the third slowest observation. The checks here cover one tree. They cannot establish a nine-workload pass.

## Results

**Do not start a synchronous read in the wake callback.** Both reuse trials reduced the time spent in the file step after dispatch. They increased the number of missed deadlines as well as p99 from both sides of the save. The read often ran across file close and held up the same thread needed to handle the request. All times are µs.

| Variant | Accepted | Callback overlapping dispatch | Misses | After close median / p95 / p99 | Save p99 | Save to reply p99 |
|---|---:|---:|---:|---:|---:|---:|
| [Control](idlefallbacktrace/) | — | 19 | 7 | 55.1 / 91.3 / 116.6 | 331.8 | 401.6 |
| [Immediate shadow](idleshadowtrace/) | 188 | 212 | 50 | 67.8 / 161.7 / 311.8 | 548.0 | 700.0 |
| [Immediate reuse](idleguardtrace/) | 184 | 210 | 30 | 50.15 / 143.3 / 163.3 | 587.0 | 712.2 |
| [Next event shadow](idlenexttrace/) | 186 | 193 | 37 | 66.6 / 176.6 / 247.5 | 485.6 | 666.8 |
| [Next event reuse](idlenextguardtrace/) | 187 | 201 | 27 | 56.2 / 124.5 / 163.0 | 459.1 | 550.3 |

In the control, dispatch p99 was 39.2. Immediate reuse raised that to 108.5, including up to 107.6 at p99 spent in the preparation callback after close. The next-event version reached 118.2 for dispatch and 116.9 for that overlap. Median file work after dispatch fell from 29.0 to 1.7 and 2.2 respectively. These narrower file times exclude the speculative work. See [groups](results.csv) and [phase timings](stages.csv).

All 1,080 measured first replies passed the answer checks. Both shadow trials also compared every accepted candidate to the independently loaded file, with all 374 byte comparisons matching. The two reuse trials checked the query answers and did not perform this duplicate file read for accepted candidates. CPU placement and background activity varied. The control had 56 efficiency-core entries compared with 45 and 53 for immediate and next-event reuse. This test did not isolate the source of the longer writes.

The first feasibility run on an earlier build checked 192 accepted candidates in 216 requests. That build predates the reusable-handle check and the next-event switch. The five rows above are from a single subsequent binary, in order of execution next-event shadow, immediate reuse, next-event reuse, control and immediate shadow. The analyzer uses only those five complete captures. No measured misses were dropped.

Keep notification work interruptible. A reader that can block should be kept off the request thread or start only when the request is ready. A future concurrent design needs an independent buffer, a way to abandon a late read without joining it on the critical path, and a reliable fallback to the current watcher.
