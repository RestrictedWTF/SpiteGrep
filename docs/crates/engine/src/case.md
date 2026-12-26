# When ASCII folding is sufficient

[Source](../../../../crates/engine/src/case.rs)

For an eligible literal, create the set of its characters and apply simple Unicode case folding using the same regex-syntax dependency as the verifier. Collect the leading UTF-8 bytes of every non-ASCII alternative. With none, the ASCII matcher is sufficient on arbitrary source bytes. With one or two, use memchr or memchr2 to reject the shortcut whenever a possible alternative occurs. With more, require an ASCII block. A false alarm costs a fallback to the regex matcher. Long s and the Kelvin sign are examples that need this guard. No conversion or replacement of the input is required.
