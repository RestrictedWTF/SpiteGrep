# ISPC classifier

[Source](../../../../crates/scan/native/lanes.ispc)

One gang handles 32 starts in a complete block. Adjacent byte loads use consecutive lane indices and share the uniform key. Two equality conjunctions feed packmask. Fused calls add an LF mask in the upper 32 bits. One uniform store writes the combined result. The caller guarantees the final lookahead byte.
