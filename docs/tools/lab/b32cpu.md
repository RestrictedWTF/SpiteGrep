# Processor counters

[Script](../../../tools/lab/b32cpu.ps1) · [Study](../../research/b32/handoff/README.md)

Collect a separate read-only sample of Windows Processor counters for every logical processor. Use an English counter set, choose a fresh output path and keep the default 15 one-second intervals. Reject missing data and invalid counter statuses. Export the number of interrupts per second, deferred procedure calls queued per second, percentage interrupt time and percentage DPC time. Processor numbers are local to this machine.

The samples use a separate time window from search measurements. They describe background activity and cannot attribute a delay to an interrupt or identify a driver. No scheduler, power or device settings change.
