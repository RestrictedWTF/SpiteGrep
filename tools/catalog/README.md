# SpiteGrep catalog

This experimental Windows x64 v3 program searches snapshots of source code. The normal CLI and SDK operate independently. Use private archives on stable local storage. **Each archive contains a copy of all selected source bytes.** Keep it outside your repository. Use a new output path for each generation.

## Try it

From a checkout, use the [build instructions](../../docs/tools/lab/README.md#b29). From a binary distribution, run these examples from the directory containing catalog.exe and replace the input path. Use a modest directory. The archive size limit is 1 GiB and construction can use several times the input size in memory.

```powershell
$root = 'C:\path\to\your\source'
$file = Join-Path $env:TEMP ("sg-" + [guid]::NewGuid() + ".sgx")
./catalog.exe build $root $file
./catalog.exe snapshot-count $file 'TODO|FIXME'
./catalog.exe live-count $file 'TODO|FIXME' $root
"count`tTODO", "count`tFIXME", "count`tTODO|FIXME", "quit" | ./catalog.exe snapshot-session $file
```

The live-count, live-lines and watch-session commands read the current directory. Live operations compare the new bytes to the saved ones, including replacements of the same size. They do not update the archive. Snapshot-count, snapshot-lines and snapshot-session continue to see the original generation until the application opens a new one. The reader skips dot-prefixed names and reparse points. It requires UTF-8 names and treats file contents as bytes. It does not implement ignore files or binary detection.

## Keep a snapshot open

`catalog snapshot-session ARCHIVE [words|rows]` reads requests from standard input and writes replies to standard output. The default words mode builds a line index in memory before sending `ready`. Rows mode opens just the saved trigram filter. Use a trusted pipe client. Each request is one UTF-8 line with a mode, a tab and a regex. Send `quit` or close the input to exit.

A successful reply starts with decimal line count, tab, decimal byte count and LF. Count has no body. For lines, read exactly that many bytes, including relative filenames, colons and LF terminators. Output may include raw non-UTF-8 bytes. An invalid request or pattern yields `error` and a tab followed by `request` or `pattern` and LF. No body follows errors.

```python
import subprocess

with subprocess.Popen(
    ["./catalog.exe", "snapshot-session", "my.sgx"],
    stdin=subprocess.PIPE, stdout=subprocess.PIPE
) as proc:
    assert proc.stdout.readline() == b"ready\n"
    for pattern in (b"TODO", b"FIXME", b"TODO|FIXME"):
        proc.stdin.write(b"lines\t" + pattern + b"\n")
        proc.stdin.flush()
        hits, size = map(int, proc.stdout.readline().split())
        body = proc.stdout.read(size)
        print(hits, len(body))
    proc.stdin.close()
```

In snapshot sessions the query runs again for each request. Only the documents, indexes and scratch allocations are retained. For the Rust API, see the [line index](../../docs/tools/catalog/src/words.md) and [timings](../../docs/research/b31/README.md).

## Save the occurrence index

Build once with `build`, then run `index` once per archive. Both outputs require new paths. Keep the pair on trusted local storage outside the source tree. Treat the .sgp file as private too. The format is experimental. Checksums catch accidental corruption. They cannot establish who created these files.

```powershell
$table = "$file.sgp"
./catalog.exe index $file $table
"lines`tTODO|FIXME", "quit" | ./catalog.exe mapped-session $file $table
"track`tTODO", "count`tTODO", "lines`tTODO", "quit" | ./catalog.exe watch-session $file $table $root
```

A mapped session validates both files, borrows the occurrence tables and keeps searching the saved generation. A watched session also queues Windows directory notifications, reads the current tree once and reconciles any differences before `ready`. Leave the process open and send queries after saving. The live overlay is local to that process. To compact accumulated edits, build a new pair from the current tree and switch sessions.

Both modes use the framing above. Watched sessions offer these additional requests.

| Request | Response and effect |
|---|---|
| `track<TAB>pattern` | `tracked<TAB>id` followed by LF. Compile and retain a full answer. Repeat the same registration to retrieve its ID. Maximum 64 patterns per process. |
| `count<TAB>pattern` or `lines<TAB>pattern` | Matching a registered pattern updates that result. Other patterns search the live view directly. Always use the pattern text in a query. |
| `clear` | Forget all registrations and reply `ready`. |
| `resync` | Read the whole tree again, invalidate retained answers and reply `ready`. |

Each query drains available events. A batch of concurrent changes may still be in flight. Send `resync` after unreported changes or when an exact reread of a quiescent tree matters. Use local directories with reliable change notifications. A process reading multiple files cannot promise an atomic filesystem snapshot.

By default each refresh opens the changed file and excludes writers during that read. The optional final argument `retain` keeps up to eight shared readers, checking size and timestamps around each read. Use it when writers allow shared reads and issue requests after saving. **Leave retain off for editors using atomic replacement.** Python os.replace returned Windows error 5 while the host held the target open, even with delete sharing. The default mode passed. A resync released the reader and allowed replacement. Retention can also interfere with exclusive opens. A concurrent writer can still race the checks. Handle I/O failures and restart a failed pipe session.

See the [Rust API](../../docs/tools/catalog/src/live.md), [storage format](../../docs/tools/catalog/src/postings.md) and [measurements](../../docs/research/b32/README.md).

## Receive only changed results from a separate process

The independent Windows host accepts one trusted local client at a time. Start it with a unique endpoint name on a trusted machine and wait for the ready line. The following example reopens each changed file. Add retain only for a compatible writer.

```powershell
./catalog.exe serve $file $table $root my-catalog
```

Use the workspace `ipc` crate from Rust. This example returns every matching line to a private vector and then stops the host.

```rust
let mut client = ipc::Channel::overlap("my-catalog")?;
let mut lines = ipc::Lines::default();
let mut out = Vec::new();
for _ in 0..2 {
    let reply = client.stage_copy("TODO|FIXME", &mut lines, out)?;
    let count = reply.matches();
    out = reply.finish().bytes;
    println!("{count} matches in {} bytes", out.len());
}
drop(client);
ipc::request("my-catalog", "stop", std::io::sink())?;
```

Overlap allows a bounded 600 µs wait for the next request. Use Channel::burst for immediate parking after a reply or Channel::parked for simple event waits. Retain one Lines per pattern for efficient incremental delivery. Initial requests, out-of-date clients and generation changes get full records. The server automatically tracks up to 64 patterns, clearing that working set on the next distinct pattern. Each client keeps its own copy. Request `resync` on the connected channel to reread the tree. Close the channel before sending the standalone stop command. See the [protocol](../../docs/tools/catalog/src/live.md#shared-memory-host).

When large replies change length near the front, the Rust client can use `stage_window` with the same host. This returns a complete, independently owned contiguous answer. Keep the object as long as the bytes are needed. Recycling gives the allocation back to the next request.

```rust
let mut client = ipc::Channel::overlap("my-catalog")?;
let mut lines = ipc::Lines::default();
let mut spare = Vec::with_capacity(512 * 1024 + 1024);
for _ in 0..2 {
    let pending = client.stage_window("TODO|FIXME", &mut lines, spare)?;
    let count = pending.matches();
    let answer = pending.finish();
    println!("{count} matches in {} bytes", answer.bytes().len());
    spare = answer.recycle();
}
```

The [window API](../../docs/crates/ipc/src/lines.md#owned-replies-with-a-movable-start) can keep a shifted suffix in place. Use stage_copy when the result must start at the beginning of a Vec.

### Early notifications for compatible writers

On local fixed NTFS storage, run `catalog.exe serve SOURCE POSTINGS ROOT NAME signal` and connect with `ipc::Channel::overlap`. This opt-in mode includes retained readers and up to eight asynchronous read notifications. Use it for compatible in-place saves. It can wake a parked service before the ordinary directory notification arrives. It still drains the directory watcher and reads the saved bytes after the query arrives. Unsupported roots fail at startup. Per-file failures leave that file to the directory queue.

Use the ordinary serve command without a final option for editors that replace files or need exclusive access. Retained handles can interfere with those saves. Read signals can also cost extra work during bursts. See [the comparison](../../docs/research/b32/notify/README.md).

### Optional preparation on wake

Run `catalog.exe serve SOURCE POSTINGS ROOT NAME prime` with the same client and storage requirements as `signal`. When the host wakes for a single eligible change it can query metadata on the saved source archive before the client requests the next answer. The result of this query never replaces a live read. A synchronous query can finish after the save and delay a waiting client. See the [paired experiments](../../docs/research/b32/gate/README.md) before enabling this mode. Prefer ordinary serve for atomic saves or exclusive opens.

## Experimental client staging

The default movable-output client uses streaming stores for eligible vector copies. To try the [B32 experiment](../../docs/research/b32/recency/README.md), build from the repository root with the lab's x86-64-v3 settings.

```powershell
cargo build --locked --release --manifest-path tools/catalog/Cargo.toml --features experimental-staging --bin catalog --example edits
```

This enables the IPC crate's feature of the same name. During speculative staging, the client uses cached AVX2 writes when the same output address returns within 600 µs. It still produces a fresh private answer. Fixed-start copies, final assembly and the search service retain their existing policies. Omit the feature to build the default client. See the [lab guide](../../docs/tools/lab/README.md#b32-recent-output-buffers) for diagnostic and comparison runs.
