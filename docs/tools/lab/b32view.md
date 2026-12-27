# Interactive B32 data

[Source](../../../tools/lab/b32view.py) · [Measurements](../../research/b32/README.md)

Run `python tools/lab/b32view.py docs/research/b32 target/b32.html` after producing the summaries. Open the standalone HTML locally. It embeds only the compiled summary rows, with no file bodies or request text. Select an edit trial, pattern and statistic to see how often an aggregate masks a slower query. The dashed marker is 100 µs. Miss counts always refer to that threshold. Fixed-pair and changing-query numbers come from mapped snapshots. Reopen and watcher samples have different timing boundaries.

If the dispatch subfolder contains a summary, add its paired release trials to the same selectors. Direct poll identifies the independent host with proactive notification collection. Event probe is an earlier experiment. Each has its own adjacent control. The 250 ms idle arms are separate campaigns. When present, the [line span comparison](../../research/b32/lines/README.md) becomes the default warm trial. Its 4 KiB control is a fresh paired run. The separate [timeline viewer](b32wake.md) shows instrumented post-idle data.

When [the window copy experiment](../../research/b32/window/README.md) is available, the regular warm window arm opens first. Choose Independent overlap in the same series for the fixed-start comparison. Select Owned copy · 250 ms idle to inspect the longer release trial for each policy. The pilot and instrumented trials remain separate.

With [the notification runs](../../research/b32/notify/README.md) present, the viewer opens on the signal trial after 250 ms idle. Select the same run with Independent · movable start for its directory-only control. Both modes use retained readers. Earlier registration denotes the 120 µs warm pilot.

If [both clocks](../../research/b32/clocks/README.md) are available the viewer opens on the new parked signal trial. Select close through reply, save through reply or save through close. Each selection reports the number of workloads below 100 µs and the number strictly faster than the opposite mode for the selected pattern and statistic. Earlier trials keep their original post-close boundary and disable this selector.

With the [position cache](../../research/b32/rank/README.md) present, the report opens on the short parked comparison. The Archive experiment selections use the [separate release trial](../../research/b32/reader/README.md#regular-release). Both halves of these pairs use read signals. The viewer labels each control separately and compares only the matching tree, edit, clock, statistic and pattern.

The [parked preparation runs](../../research/b32/gate/README.md) add regular release trials for 250 ms idle, warm and warm with each pair reversed. The default view shows Wake only at p99 after idle. For all two-clock studies the table includes the other arm and a signed difference in µs for each workload. Negative values favor the selected arm. The workload pass count always uses the selected arm alone.

The [request storage comparison](../../research/b32/frame/README.md) adds paired warm, reverse and short idle trials. The two Request reuse release entries report a separate full-length run after rebuilding both programs. The viewer opens on the longer parked trial. Its three clocks remain selectable. Its table omits the comparator because that trial measured only one build.

Load the [repeated notification trials](../../research/b32/duplicate/README.md) alongside the other dual-clock pairs. Both hosts use prime. Map before to the control and after to the watcher shortcut. Prefer the idle comparison when available. The three clock choices use the same matched inputs.

The [page order comparison](../../research/b32/buffers/README.md#release-check) shows the uninstrumented forward and reverse hosts. Default to the parked forward control when present. Each side uses the fixed client and prime policy. Both the complete answer clock and the two save clocks remain selectable.

The [wake-only experiment](../../research/b32/wakerev/README.md) adds paired warm and 250 ms idle trials under Order on wake. The viewer opens on the parked forward control. Select Reverse on wake for the candidate. These results come from regular release runs, separate from the instrumented page counts.

[Client stores](../../research/b32/stores/README.md) shows the regular release client comparison with the same prime host. Streaming staging is the control. Cached staging uses ordinary AVX2 stores during speculative copying and leaves the final append loop unchanged. Choose the parked or warm run to inspect each tree and workload separately.

The [buffer reuse study](../../research/b32/recency/README.md) adds the fixed-host comparison and a separate confirmation using the rebuilt service and client. The initial selection is the parked confirmation if present. The comparison table shows the signed difference to the other client only for the fixed-host runs.
