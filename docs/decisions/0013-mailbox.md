# 0013 · Watched library and bounded polling

[B12 phases](../research/b12/README.md)

B12 attributed most of the hot tail to intervals outside the handler. Keep the tree, watcher and cached output algorithm shared between the Rust library and the command. Expose typed searches with explicit buffer ownership for embedded callers. Keep the existing package and binary name.

Add an opt-in shared mailbox to avoid both pipe transactions while a pair is active. Preserve the original connection, ACL, result mapping and fallback frames. Let the sleeping side decide whether notification is necessary using an atomic state transition. This costs CPU during bursts and after the last request. Retain blocking pipe control for clients that prefer to sleep immediately.

Measure separate processes on the existing automatic edit replay, plus a deliberately idle service. Report mapped and copied results independently. Validate against the same oracle on every request. Neither measure includes process startup, initial snapshot creation or the preceding file write.

The [initial mixed-file tail](../research/b13/initial/service.csv) prompted a second change. Reuse an edited file's previous allocation when available within the existing four-buffer limit. Clear those associations on membership changes or lost notifications. The [final run](../research/b13/README.md) keeps the earlier executable as a control.
