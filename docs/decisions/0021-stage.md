# 0021 · Overlap vector construction with a pending search

Opt in through [Channel::stage_copy](../crates/ipc/src/lines.md#b21--overlap-the-independent-copy-with-the-service). Preserve the ordered copy API and wire protocol. See the [measurements](../research/b21/README.md).

## Ownership and freshness

The client already has a private page set per query. It can start a separate linear copy while the automatic search runs. This private vector remains inaccessible while the reply is pending. Its previous contents never count as delivered bytes. Give each staged page an absolute output offset, record the last key reached and keep the length actually copied. Invalidate a page on any byte change. Retain staged bytes only if the final offset still agrees. This covers insertion, deletion, compensating shifts, partial pages, cache eviction, pattern switches and reconnection. On malformed input, discard the scratch allocation and preserve the last validated pages.

## Memory tradeoff

Staging replaces the ordered path's explicit source and destination warming with useful writes where possible. A retained byte needs no second vector write. The client skips byte-identical block replacements on staged pages. The watcher avoids warming the same pending path set on repeated wakes. Keep the regular full file read and both metadata checks because a filesystem notification alone does not specify the changed byte range.

An earlier change in answer length can invalidate a large suffix. Expose discarded byte counts and preserve `update_for_copy` with `copy_into` for callers that want exactly one complete vector write. Restrict preparation to existing capacity and at most 512 KiB. Tiny previous answers bypass speculation. Neither timer starts before the edit closes. The benchmark verifies every byte of both answers.

## Measurement

Collect sampled stacks separately on B20, then compare B21 on the same edit schedules and run an alternating check with B21's two client paths. The historical comparison captures the combined changes. The control keeps the service, executable identities and fixtures fixed. No application priority change, CPU placement request, editor hint, change journal shortcut or permanently spinning worker is required.

## Optional per-query budget

The fixed-overlap experiment revealed frequent suffix shifts on Blood. The second build adds [adaptive staging](../crates/ipc/src/lines.md#adaptive-staging) without changing the fixed default. Give a query less space after discarded work and allow it to earn back space after using an entire budget successfully. The decision uses only the client's preceding completed operations. It has no corpus names or benchmark thresholds. Compare both policies and the original ordered copy within one control launcher.
