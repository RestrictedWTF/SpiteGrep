# Lab build

[Source](../../../tools/lab/build.rs)

Compile the scalar Rust file as a separate object with loop and SLP vectorization disabled. Use ISPC for 32 lanes of 8-bit AVX2 and Clang for the Highway static AVX2 target. Link these objects to the Rust test and benchmark executables. Pass the MSVC linker a map request and disable identical code folding. No production crate needs these compilers.

Use a clean build when changing toolchain versions or flags. Cargo watches the native source tree, the Highway headers and the two external tool locations.
