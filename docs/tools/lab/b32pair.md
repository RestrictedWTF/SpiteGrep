# Pairing two service builds with a fixed client

[Source](../../../tools/lab/b32pair.py) · [Driver](../catalog/examples/edits.md) · [Commands](README.md#b32-paired-hosts)

The collector copies each host and one common release client to separate temporary directories. The client finds its host relative to the example executable. Verify the copies, require different host hashes and identical client hashes and store the SHA-256 values in programs.csv. No service launch or connection time is in either request clock.

Choose window or signal for both sides. Alternate order by pass and tree. Warm covers six permutations, each with 120 measured rounds per seed and workload. Idle takes the first order and 36 measured rounds per seed and workload after a 250 ms sleep. Both have 12 additional warmups per seed. Never run two clients writing the same disposable fixture together.

The [standard analyzer](b32.md) checks each path against the reference schedule. Require both hosts to agree on input dimensions, edit state, query, hit count, output bytes and wire payload length for every row. Native clients check all actual answer bytes. Recompute the three timing distributions by tree and pattern, including outliers. The paired result files contain no program binaries or user source.

The [archive experiment](../../research/b32/reader/README.md#regular-release) uses stamp as a special selection. Use one patched host for both inputs. In this case require identical host hashes and record the two SPITE_PREFIX settings in settings.csv. Unset is the control. Zero performs a metadata query before ordinary prefetch when eligible. Both runs still use the signal driver. For this test the parked arm uses 120 rounds per seed and workload, with 240 total measured saves per workload in each mode.

## Pairing clients instead

The client selection reverses the roles of the paths. Supply the fixed host first and the two clients second and third. Require identical host hashes, different client hashes and the prime policy. Warm uses all six tree orders. Idle uses 36 measured rounds per seed and edit type. The separate [phase runner](b32frame.md) starts the opposite arm first for each tree on its one diagnostic pass.

The reverse selection uses the same inputs as client. It reverses the two clients in each pair without changing the before and after labels.

## Prime hosts

For [the repeated name comparison](../../research/b32/duplicate/README.md), supply prime, one client and two different hosts. Unlike the short client pairing, the idle schedule uses 120 measured rounds per seed and workload, the same length as a warm pass. The report recognizes the longer parked schedule by the fixed client and prime captures. Each workload has 240 parked observations.

Use `prime-reverse` for a fixed client with two prime hosts in the opposite execution order. The candidate starts on the first and third tree of the first pass. The control starts on the second tree. Every subsequent warm pass flips positions again. Preserve before for the control and after for the candidate. Keep the same 120 measured rounds per seed and workload in either mode. The separate `reverse` argument still changes clients with one fixed host.

For a longer comparison of two clients against a fixed prime host, select `client-long`. This records the mode and 120 rounds per seed in schedule.csv, which the verifier checks alongside the host and client identities. The idle capture uses 240 measured saves per workload. The earlier `client` and `reverse` idle captures keep their shorter schedule.
