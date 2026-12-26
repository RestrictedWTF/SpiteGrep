# Saved occurrence tables

[Source](../../../../tools/catalog/src/postings.rs) · [Lookup](words.md)

Build a separate private file using `catalog index SOURCE.sgx TABLES.sgp`. Both generations are immutable. The command uses exclusive creation, streams the header and four arrays, appends an XXH3-128 digest of those bytes and syncs the file. A partial file cannot replace a previous generation. Use a fresh path if an interrupted write leaves a file behind. Keep both files outside the watched tree.

The little-endian Windows x64 format starts with the eight bytes SGPOST01, the 16-byte checksum of the exact source archive payload, then four u64 element counts. Keys are u64. Each term contains five u32 fields for source file, byte start, exclusive end, posting offset and posting count. Each line contains three u32 fields for source file, start and end. Each posting is one u32 line ID. The final checksum occupies 16 bytes. The same 1 GiB payload cap applies independently to each file.

Open both files with read sharing only and keep both handles and mappings alive. First verify the saved source and checked rkyv schema. Then validate the occurrence header, generation identity, checksum, array alignment and lengths, key ordering and IDs, source bounds, non-overlapping line order, complete posting partitions and strictly increasing line IDs within each list. All casts use checked bytemuck operations on plain data. The two checksums detect accidental damage. A malicious writer could recompute both and falsify search semantics. Use only archives built locally by a trusted writer.

The resulting Words borrows all four arrays and source bytes and allocates only mutable query scratch. Reopening performs linear validation. It never re-tokenizes or sorts terms, constructs a hash table or allocates a vector per term. An invalid file returns an error without silently rebuilding.
