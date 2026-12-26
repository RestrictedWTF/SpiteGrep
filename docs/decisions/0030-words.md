# 0030 · Index occurrences for repeated source queries

Experiment. The [mapped filter](../research/b29/README.md) spent most of its time searching selected documents. For ASCII identifiers, index their containing lines once. Search inside each candidate identifier so that partial identifiers still match. Use only engine-proven exact patterns. Every other pattern follows the existing search path.

Keep this additional structure out of the persistent schema and ordinary CLI. Construction and retained memory are material. The mapping already holds the line bytes. Keep offsets instead of another copy of all formatted lines. A reconciled view can reuse these offsets only for unchanged files. Avoid storing prior answers. Measure both new and repeated queries and disclose build costs separately. See [B30](../research/b30/README.md).
