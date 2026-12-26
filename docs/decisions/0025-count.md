# 0025 · Use match positions for output and arithmetic for short counts

Accepted. A simple case-insensitive literal can avoid a general regex scan on blocks where no additional Unicode fold can occur. Keep the regex for all ambiguous blocks. Enable only on the automatic Archmage backend with a conservative spelling whitelist. Select by matching semantics before inspecting data. The [Unicode guard](../crates/engine/src/case.md) uses the regex library's own case tables.

Use two probes for 2–256 byte ASCII folded needles and allow the consumer to skip to a new line after a hit. For two-byte folded counts and frequent one- or two-byte exact counts use [mask addition](../crates/scan/src/brief.md) to count matching lines with a single carry bit. Exact counts require a block of at least 4096 bytes with two non-overlapping matches in the first 1024 bytes. This controls the extra work on absent needles. The sample only affects strategy selection. All bytes still participate in the answer.

The existing byte finder now accepts short plain literals as well. Trigram probes require at least three bytes. Empty short-needle signature tests accept the block. Existing general regex and explicit strategy controls remain available. [Measurements](../research/b25/README.md).
