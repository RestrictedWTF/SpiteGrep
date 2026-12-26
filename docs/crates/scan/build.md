# Native classifiers

[Source](../../../crates/scan/build.rs)

The default build needs only Rust. The native feature compiles two Windows x64 objects and uses llvm-lib to link them into classifiers.lib. Set HIGHWAY_DIR to a Highway checkout and optionally ISPC to a compiler path. Use Clang C++17 with static AVX2, AES and PCLMUL enabled and ISPC with avx2-i8x32. Both use -O3. Changes to the sources, Highway header tree and environment selections trigger a rebuild.
