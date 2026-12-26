# Windows input controls

[Source](../../../../crates/cli/examples/io.rs)

Use one precompiled first-byte query to keep verification stable across input variants. Count the same 50,029 records on the verified B0 input. Prepare handles and scratch space before timing. Compare File reads with a slice reader at 256 KiB. Additional file arms vary buffer size or Windows access hints. Measure time in each Read call and whole scan time separately. Direct and mapped scans have no explicit Read calls. For map_again, scan the same view once before timing. All mappings hold a read-sharing handle and require the stable generated input.

For transfer-only controls compare 192 full blocks of 256 KiB, either advancing through the source or returning to the initial block each time. Compare positioned file reads with copying from a resident vector. Validate every transferred block after its timed transfer. These arms exclude the final partial block and their outer wall times include validation.

At each pass boundary sample process I/O operations and transferred bytes, process page faults and current thread cycles. The FFI layouts correspond to six u64 fields for IO_COUNTERS and the Windows x64 PROCESS_MEMORY_COUNTERS layout. These counters include measurement overhead. Logical reads do not show physical disk traffic. Page fault counts combine soft and hard faults.
