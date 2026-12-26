# C and C++ declarations

[Header](../../../../crates/native/include/spitegrep.h) · [Ownership and examples](../../../../crates/native/README.md)

ABI 1 uses x64 C calling conventions, opaque handles, fixed-width status and match counts and pointer-sized lengths. Use default struct packing. Check the version before opening. The same declarations work for both link modes.

## B26

[Fresh search](../../../../crates/native/README.md#fresh-file-or-directory-search) adds sg_search_path, sg_bytes_free and a distinct owned sg_bytes type to ABI v1. The pointer and length belong together. Existing sg_result pointers remain session-owned.
