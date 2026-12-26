# Windows cost measurements

[Source](../../../tools/lab/windows.py)

Generate the log and check it against B0. Fingerprint all four executable images. Run the [input controls](../../crates/cli/examples/io.md) on CPU 8. Run five warmups and 50 measured rounds for six shuffled launch configurations. The command, [timestamped command](../../crates/cli/examples/entry.md) and [small control](../../crates/cli/examples/tiny.md) must return the expected version or count bytes. All are checked for successful exit and inherited affinity.

The parent records QPC immediately before Popen, after it returns and after the pipes and child finish. The instrumented two-pipe runs supply entry and return stamps for splitting wall time. The Popen interval is a separate observation that can overlap child work. The normal parent uses communicate. The wait control waits for process exit before reading both pipes. The one-pipe version also discards stderr. These alternatives are restricted to tiny bounded version output to avoid filling an unread pipe.
