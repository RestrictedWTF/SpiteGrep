# B32 · Write prefetch for the read buffer

**Keep the existing read hints.** On the largest saved files the median paired byte transfer took 0.7 µs longer with write prefetch. The candidate completed 42 of 108 transfers faster. It missed four full deadlines in that group, the same number as the control. Across all parked requests the candidate missed 12 deadlines against 10 for the control.

[Experiment patch](write.diff) · [Generated assembly](loop.txt) · [Commands](../../../tools/lab/README.md#b32-write-prefetch) · [Analyzer](../../../tools/lab/b32intent.md) · [Earlier thread measurements](../cycles/README.md)

## Experiment

The [control](https://github.com/RestrictedWTF/SpiteGrep/commit/ed694f6) uses PREFETCHT0 for the archived source and for the scratch buffer into which the kernel will copy bytes. Test PREFETCHW on scratch alone when the buffer already holds at least 64 KiB and the prime service receives an eligible parked read break. The code still checks for a waiting request between 4 KiB chunks and stops after at most 256 KiB per slice. Each hint covers a step of up to 64 bytes. It never supplies answer data. Both hosts read the entire saved file after submission and check its stamp before and after transfer.

The i7-14650HX reported ECX 0x121 on CPUID leaf 0x80000001. The candidate checks that the leaf exists and bit 8 is set. With rustc 1.100.1 and LLVM 23.1.5, a local probe using _mm_prefetch with _MM_HINT_ET0 emitted PREFETCHT0 under the lab's x86-64-v3 flags. Adding the unstable +prfchw target feature emitted PREFETCHW. The experimental host instead used inline assembly inside the guarded branch and retained the regular target flags. The [recorded binary](idle/idleaftertrace/programs.csv) has one static PREFETCHW instruction in that loop. The extra trace field counts bytes visited by the candidate loop. It cannot tell whether a line was brought into cache.

Both instrumented hosts used the same client on Windows 10, with all 24 logical processors eligible at normal priority. Each runs an independent prime service with the persisted occurrence index and automatic notifications, three registered patterns, retained handles and compatible in-place saves. No editor hint or periodic search. Both arms use the same query and edit schedule. The candidate ran first on CPython 725 and Blood 6,228. The control ran first on CPython 3,196. The parked trial checks sleep before saving after 250 ms idle. Each first answer must match the reference count and bytes after the full private copy. The post-close clock includes the complete reply. The transaction starts before writing.

## Results

All elapsed times are µs. The warm pass measures 240 saves per workload and the parked pass 72. The parked workload p99 is the maximum, and its pooled p99 is the seventh slowest reply. The separate [release measurements](../duplicate/README.md) remain the baseline.

| Run | Reached / measured | Transfer median / p95 | Full median / p95 / p99 | Misses | Transaction median / p95 / p99 |
|---|---:|---:|---:|---:|---:|
| Warm control | — / 2,160 | 10.2 / 18.3 | 21.0 / 46.3 / 108.3 | 30 | 80.4 / 143.8 / 206.8 |
| Warm candidate | 0 / 2,160 | 10.3 / 18.2 | 20.8 / 35.2 / 89.6 | 13 | 79.25 / 122.0 / 192.7 |
| Parked control | — / 648 | 16.4 / 31.2 | 45.7 / 78.4 / 130.4 | 10 | 258.5 / 379.9 / 445.3 |
| Parked candidate | 423 / 648 | 16.1 / 34.8 | 45.85 / 83.4 / 120.4 | 12 | 264.45 / 401.6 / 435.0 |

The candidate never reached the new instruction during measured warm requests. The 18.7 µs warm p99 difference therefore cannot be credited to executing it. In the parked run both hosts completed 636 archive metadata probes. The candidate covered 316 of 324 edits in the 104,514–132,851 byte group and 107 of 108 in the 225,977–241,072 byte group. The two smaller groups stayed on read hints.

| Parked file group | Matched pairs | Median change in transfer | Read including checks | Full | Transaction |
|---|---:|---:|---:|---:|---:|
| 104–133 kB | 324 | 0.0 | +0.05 | −0.55 | +3.85 |
| 104–133 kB, same class and hint reached | 188 | −0.1 | −0.05 | −0.75 | +2.35 |
| 226–241 kB | 108 | +0.7 | +1.0 | +1.7 | +1.75 |
| 226–241 kB, same class and hint reached | 65 | +0.6 | +0.7 | +1.6 | +7.2 |

Each entry is the median of candidate minus control for the same scheduled edit. Same class compares the [Windows efficiency class](cpus.csv) at handler entry. It does not ensure that the rest of the system was in the same state. These subsets are diagnostic. All requests count in the preceding table. The pooled parked p99 improved while p95 and the total misses rose. The lack of a consistent transfer saving rules out adopting this change on the available evidence.

[Class and edit groups](buffers.csv) · [Paired deltas](paired.csv) · [Warm stages](warm/stages.csv) · [Parked stages](idle/stages.csv) · [Parked misses](idle/late.csv)
