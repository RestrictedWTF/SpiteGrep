# Disassembly export

[Source](../../../tools/lab/assembly.py)

Read the MSVC map from the release build directory. Use LLVM objdump on the linked executable between each named entry and the next mapped function. Keep the executable addresses in the Intel syntax listing. Remove INT3 alignment padding. The library listing covers the wrapper only.

The index counts static instructions, including setup and remainder paths. It does not count dynamic events. The comparison digest removes instruction addresses and comments, makes local jump destinations relative and replaces RIP-relative constant displacements. It does not establish identical machine bytes or constants. Differential checks cover the observed behavior.

The paired run adds the rust_zip, archmage_zip and fearless_zip exports. Use the build and extractor from the same revision.
