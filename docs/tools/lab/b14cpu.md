# Quiet-connection CPU check

[Source](../../../tools/lab/b14cpu.py) · [Samples](../../research/b14/idle.csv)

Check the executable hashes against the run manifest. Start a four-worker server on expanded CPython and a separate session client with pipes. Search before and after the sample and compare all frames and the count against the B10 reference. Wait 100 ms for the startup burst to settle. Sample process kernel and user time with GetProcessTimes and process cycles with QueryProcessCycleTime across five seconds with no queries or edits. Express the CPU time as a percentage of one logical CPU.

Windows time counters can round short activity to zero. Process cycles give a separate activity check. Neither counter measures package power. The quiet test excludes polling just after a request, active CPU use and startup.

Use the `adaptive` argument to check the later executable against its own run manifest and measure the adaptive channel separately.
