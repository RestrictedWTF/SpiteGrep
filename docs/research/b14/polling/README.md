# Adaptive prototype with unconditional client polling

[Raw requests](edits.csv) · [Passes](passes.csv) · [Service](service.csv) · [Phases](phases.csv) · [Programs](programs.csv) · [Final variant](../adaptive/README.md)

This experiment used the final adaptive protocol and seeds 1403 and 1404 with one policy difference. The client spent up to 160 µs polling even when it had just signaled a sleeping server. To reproduce that variant in a separate checkout, set the client answer polling budget to 160 unconditionally in `Mailbox::submit` and run the adaptive comparison. The archived data can be verified with `python tools/lab/b14.py docs/research/b14/polling`.

Burst through-copy p95 was 75.1 / 84.1 / 89.5 µs. The profiled paused wake interval reached 163.8 / 162.1 / 158.9 µs. The first query after the pause took 285.8 / 297.2 / 324.9 µs through copy in the normal build. These results motivated skipping client polling when posting to a sleeping server.
