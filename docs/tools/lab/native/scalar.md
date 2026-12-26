# Scalar control

[Source](../../../../tools/lab/native/scalar.rs)

Build separately with Rust loop vectorization and SLP disabled. The compiler can still unroll loops. The entry receives the same bounded ranges and P lookahead as the accelerated backends. Only count modes call it.
