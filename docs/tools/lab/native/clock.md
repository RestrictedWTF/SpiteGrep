# Native trace clock

[Source](../../../../tools/lab/native/clock.cc)

Use OpenTraceW and ProcessTrace in raw timestamp and event-record modes. For each supplied benchmark PID, emit the raw QPC timestamp of its classic process-start record. This reader targets the measured Windows x64 process event layout with an eight-byte unique process key before the process ID. Reject read errors or trace loss. The [analysis](../etw.md) pairs each timestamp with the corresponding xperf process-start row. Raw timestamps and IDs are local only.
