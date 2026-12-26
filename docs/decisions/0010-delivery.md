# 0010 · Share full-line output with a resident client

Accepted for B10. [Evidence](../research/b10/README.md) · [B9](0009-watch.md)

## Decision

Keep the one-request pipe for regular commands. Add an opt-in [persistent channel](../crates/ipc/src/lib.md) for interactive clients. Retain the pipe for control, errors and oversized answers. A persistent pipe-only mode provides a matched transport control. A shared channel gives its client a read-only view of completed output. The next request releases the previous answer. The service still handles one connection at a time, so an idle channel occupies the listener. Drop the channel or quit the client before using another client or stopping the service.

Use a fixed [4 MiB arena](../crates/ipc/src/shared.md) to bound shared storage per connection. Keep it separate from the server's optional 16 MiB result budget. The first publication copies bytes. Later publications can patch only the interval affected by a cached edit. An application that needs to retain an answer after the next query copies it. Measure both endpoints.

Stage all updates to known regular files before publishing a batch. Preserve reparse checks and guarded reads. Reuse up to four displaced byte vectors of at most 1 MiB each. Keep structural reconciliation and lost-event handling. Allow a tree query LRU of 1 through 64 entries, default eight. Larger sets trade additional compiled patterns and more dirty entries for fewer full scans.

## Scope

Local trusted clients and a cooperating server share a single interactive connection. There is no network transport or multi-client scheduler. Mapping setup and the first touches have costs. Unseen patterns, byte-budget evictions and file membership changes can still require complete scans. The 100 µs experiment is a warm, automatic, post-close measurement. Report the distribution and the effect of changing the workload.
