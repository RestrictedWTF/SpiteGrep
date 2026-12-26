# Embedding SpiteGrep on Windows x64

Use the [Rust API](../cli/README.md) directly when the host is Rust. Keep one `Searcher` per open directory. Choose a stable absolute root and keep the object and output vector between calls. This crate wraps that implementation for C and C++.

Run `cargo build --locked --profile embed -p spitegrep-native` at the repository root. Use [the header](include/spitegrep.h) with either `target/embed/spitegrep_native.lib` (static) or `target/embed/spitegrep_native.dll.lib` (import library, deploy `spitegrep_native.dll` beside the application). Use an x64 MSVC-compatible toolchain with /MD. The static build also links kernel32, ntdll, userenv, ws2_32, dbghelp and synchronization. See the [two tested link commands](../../tools/lab/b22build.ps1). Use the embed profile for foreign hosts. It allows panic unwinding inside the Rust boundary. The lab artifacts target x86-64-v3.

```c
#include "spitegrep.h"
#include <stdio.h>

int main(void) {
    sg_session *session = NULL;
    sg_error error;
    sg_result result;
    if (sg_abi_version() != 1) return 2;
    int status = sg_open("src", 4, 16u << 20, &session, &error);
    if (status == SG_OK) {
        status = sg_search(session, "TODO|FIXME", SG_LINES, &result, &error);
        if (status == SG_OK && result.len)
            fwrite(result.data, 1, result.len, stdout);
    }
    if (status != SG_OK) fprintf(stderr, "%s\n", error.text);
    sg_close(session);
    return status;
}
```

## ABI 1

- Inputs are readable NUL-terminated UTF-8 strings. Root must name a directory. Use 1 through 64 workers. Zero cache bytes disables answer caching and keeps the snapshot and compiled queries. The watcher reconciles pending directory events before each query. Call `sg_refresh` for explicit metadata reconciliation. See [snapshot limits](../cli/README.md).
- Supply distinct, writable and aligned output objects. Error storage is optional. Its 512 bytes hold a possibly truncated NUL-terminated UTF-8 diagnostic. Status zero means success, including no matches. Invalid arguments or invalid input return 1, other ordinary errors return 2, and a caught panic returns 3. Close a poisoned handle. Invalid pointers, allocator exhaustion and aborts are outside recovery.
- Successful open transfers one opaque handle to the caller. Use it exclusively and serialize all access including reading the result and closing. One call may invalidate every earlier reply on that handle. Close exactly once before unloading the DLL, outside DllMain. Closing NULL is harmless. Do not mix handles between builds or free Rust allocations in the host.
- `SG_COUNT` returns a total number of selected lines. `SG_LINES` also exposes the complete path-prefixed bytes through a read-only session-owned pointer until the next operation. Use the explicit length, including possible embedded NULs. A zero-length reply uses NULL. Failed searches clear the reply. Copy it before the next call if needed.
- Open includes an initial directory scan, worker startup and snapshot allocation. A long-lived application amortizes these costs. Linking a library into a freshly launched program still incurs the host launch and initialization.

## Fresh file or directory search

```c
sg_bytes bytes = {0};
sg_error error;
int rc = sg_search_path("src", "todo", "*.rs",
                        SG_PATH_IGNORE_CASE | SG_PATH_NUMBER, 0, &bytes, &error);
if (rc == SG_OK && bytes.len) fwrite(bytes.data, 1, bytes.len, stdout);
sg_bytes_free(&bytes);
```

Use version 0.26 or later for these additive ABI v1 exports. Pass UTF-8 strings, a null pointer for no glob, flags from the header and zero for automatic scheduling or 1–64 workers. Directory output includes path prefixes. Count mode returns positive counts per file as LF-delimited records. Empty output means no matches. The path must be a regular file or directory. A file argument bypasses automatic filtering.

The output struct must be writable and have no outstanding allocation when passed in. A successful call transfers ownership to the caller. The data is a byte slice with no trailing NUL guarantee. Keep pointer and length intact. Release exactly once with the matching library's `sg_bytes_free(&bytes)`, which clears the struct. Do not free copied aliases. A failure clears the provided output and sets the optional error. Existing session results remain borrowed.
