# 0022 · A watched session belongs to its host

Reuse the existing Rust Searcher, its watcher, worker pool and query planning. Keep the CLI independent of the C adapter and retain its release profile. An opt-in embed profile permits caught unwinds in the adapter. A C host chooses static linking or a DLL with the same ABI. One opaque handle keeps all allocations and teardown inside the owning library.

Prefer a borrowed result over a two-call size probe. A changed file can change the required size between calls. A retained Rust vector gives one complete reply, and hosts can explicitly request managed copies. Protect managed calls and the copy with the same lock. Tie handle lifetime to SafeHandle and expose deterministic disposal. Resolve the module's own absolute DLL path. Compile the managed binding during packaging, once per build.

Keep rkyv in a separately locked experiment. The measured archive contains paths and trigram signatures only. Before serving live searches, version the schema, signature algorithm and input identity, validate a private immutable generation, reconcile additions, deletions, renames and changed bytes, and rebuild on uncertain identity. A stale negative filter can silently lose matches. The [report](../research/b22/README.md) measures only candidate generation.

The standalone command, process-wide library, per-user server and fresh shell have different startup costs. Publish these separately. No shell profile changes, automatic service registration or scheduling adjustments.
