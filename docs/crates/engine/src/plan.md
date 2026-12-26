# Query planning

[Source](../../../../crates/engine/src/plan.rs)

Parse the regex to regex-syntax HIR. Compilation inspects structure and never checks for a specific benchmark string. A two-literal alternation with at least two LF-free bytes per branch gives two prefix probes. Other candidates for specialization must be a concatenation of two fixed-width fields separated by the ordinary greedy `.*`.

Each field has a common nonempty literal prefix. Expand captures, concatenation, short fixed repetition and equal-width alternatives into at most eight rows of 64 ASCII byte ranges per field. A repeat count must be 1 through 16. Require one suffix row on the right and a first variable range of at most two byte values. Pair the last prefix byte with each value. This produces a necessary condition for a match. Unsupported structures return no plan.

Test the first complete left field. Its end leaves the largest possible suffix for the right field. Check the candidate at the implied offset, then search the eligible suffix if that candidate failed or came too early. Restrict this path to ASCII records so dot and character semantics are preserved. The result only indicates whether a line matches. It does not expose captures.

B3 auto mode also permits a single mandatory LF-free literal of three or more bytes, either by itself or as a direct child of a top-level concatenation. Choose the longest available literal and build an owned memmem finder. Nested alternatives and optional subexpressions cannot supply required bytes through this rule. B11 records the selected trigram offset and whether the literal is the entire expression. Only an exact literal can bypass full regex verification. The ordered plan exposes both necessary prefixes for [document filtering](index.md).

The plain auto shortcut accepts 3–256 bytes consisting solely of ASCII letters, digits, spaces, hyphens and underscores. These cannot introduce regex syntax outside a class. Other patterns continue through the parser. Both paths share anchor construction and trigram selection.

## B31

For automatic search, split once at a literal vertical bar and accept only two sides of 2–256 bytes consisting entirely of ASCII alphanumerics, space, hyphen or underscore. A second separator, an empty side, an escape, modifiers or any metacharacter forces the usual parser. Both branches are LF-free exact byte strings. The general parser and this shortcut share construction of the four classifier bytes and the complete alternatives.
