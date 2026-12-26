# Differential checks and timing

[Source](../../../../tools/lab/src/main.rs)

Input limits the native prefix to full 32-byte blocks within a signed 32-bit length. P reserves the lookahead byte. Every arm uses the same Rust tail. A canary after the output detects an extra mask store. All functions are private to the benchmark binary.

Check lengths 0 through 129 plus 255, 256, 257, 1024 and 4033 at 32 offsets. Check each real input before calibration. The corpus contains unrelated data, NUL, invalid UTF-8, adjacent hits and newline bytes. These are byte-level tests.

Build synthetic records of 96 bytes including LF. Every hundredth record alternates ERROR and WARN. The others contain INFO. The padding and leftover bytes are lowercase a. The 1 MiB fixture contains 219 uppercase R bytes, 10,922 line feeds and 109 positive records. The 4 KiB fixture contains no uppercase R. Both synthetic inputs have zero P hits.

Double the repetition count until calibration exceeds four milliseconds. Scale toward 24 milliseconds per sample. Preserve the actual iteration count and time. Shuffle arms within each round. The timer covers calls and reductions. Input construction, correctness checks and CSV writes occur outside the sample.
