# 0014 · Blocking event transport

[Evidence](../research/b14/README.md) · [B13](../research/b13/README.md)

Use a new `park-v1` handshake so both sides can block immediately. Two per-connection Windows events replace the pipe wake byte and serialized view frame for ordinary parked requests. Preserve mapped replies, exact range and generation checks, the original mailbox, pipe fallbacks and the trusted local single-client model. Keep transport selection explicit. No installation, permanent polling, system power changes or priority adjustments are required.

Measure three separate endpoints after the writer closes the file. Handler entry captures the wake interval. Mapped availability includes the automatic refresh and search. The owned endpoint includes copying every result byte. Measure bursts and time after a pause independently. Keep the one-CPU experiment separate because both placement and worker budget change.

For rooted regular-file handles, request size, attributes and timestamps together before and after reading. Retain the normal metadata fallback, reparse protections and staging before snapshot updates. Check overlapped notification completion directly without a separate zero-time wait. Keep the 64 KiB notification queue and full reconciliation on overflow.

The event-only arm improved parked wakeups but had long return waits during bursts on separate cores. Add `adaptive-v1` as an opt-in combination of the existing bounded polling windows and event notification. Test this variant on new seeds and keep both data sets. When the request observes sleep, the client should block immediately. Polling for an answer in this case was associated with longer wake intervals in the [first adaptive run](../research/b14/polling/README.md). A low wake p95 does not bound the remaining work or the time to copy a complete answer.
