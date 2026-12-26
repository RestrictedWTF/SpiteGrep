# First-touch experiment

[Source](../../../../crates/cli/examples/touch.rs)

Use the B0 log, warm it into a preallocated control buffer and compile the default literal query once. Randomize six treatments for five warmups and sixty recorded rounds on one CPU. Open the same stable file with read sharing each time. Time creating the view, optional preparation, two identical counts, dropping the view and closing the guard. Measure the change in process page faults around each phase using K32GetProcessMemoryInfo. Timing excludes counter reads. Counters cover the process and cannot distinguish hard from soft faults.

Direct scans start on a fresh view. The stride variants sum one byte every 4, 16 or 64 KiB and validate the sum against memory. PrefetchVirtualMemory applies to the whole range and must succeed. Read uses read_exact into the same previously touched vector. It skips mapping. Check both searches return 50,029 before emitting each row. The read arm excludes allocation and initial page commitment.
