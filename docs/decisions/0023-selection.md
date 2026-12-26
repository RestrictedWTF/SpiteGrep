# 0023 · File selection and output compatibility

Adopt familiar defaults for one-shot directory searches. Respect ignore rules, skip hidden entries, detect binary input and preserve explicit file overrides. Keep the existing Rust, C, watched service and editor contracts stable. Their caches represent unfiltered byte snapshots and cannot silently inherit newly changing ignore rules.

Keep the native SpiteGrep engine for ordinary line output and counts. Use ripgrep's open-source Rust crates for complex formatting and matching, and the ignore crate for file selection. Document these routes so benchmark claims distinguish code we implemented from features inherited from the ecosystem. A shared implementation can also share behavior, so compare to explicit byte examples as well as another executable.

Capture a compatibility baseline before optimizing. Measure the relative cost of checking rules and binary data independently on identical records. Preserve the new defaults when tuning the scanner or walker. Users can explicitly request raw text or disable ignore processing.
