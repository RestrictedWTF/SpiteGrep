# Shared clock samples

[Source](../../../../tools/catalog/src/timeline.rs) · [Host](live.md) · [Edit caller](../examples/edits.md)

Build the catalog and edits example together with the phases feature. Set SPITE_CATALOG_TIMELINE to an unused file outside the watched tree before starting the independent host. The host creates that file exclusively, buffers up to 8,192 successful requests in memory and writes the CSV when the listener returns. A crash or forced termination can leave an empty file. Each row uses the service's unique increasing reply version. No query strings, paths or matching contents enter this log.

Both processes read QueryPerformanceCounter and convert ticks to nanoseconds using the cached frequency. A request's first callback can be maintenance from a previous reply. Classify early collection using the last callback's collection timestamp within the current save. Callback counts and timestamps describe listener activity. They do not timestamp entry into the Windows kernel. CPU numbers are point samples at handler entry and after record emission.

The initial trace build logged every event callback, including a refill with no new paths. Direct polling logs callbacks that change the pending set size, so an empty poll never replaces a useful timestamp. The historical traces use the last collection during the save as a timing marker. It cannot show when the file became readable.

The phases build appends armed and signals to host rows. Armed counts active slots reported by the last rearming pass before the request, including any that were already pending. Signals counts completions collected since the preceding sample including errors. A request without a rearming pass reports zero armed even if an old request remains outstanding. The first 16 fields keep their prior meanings.
