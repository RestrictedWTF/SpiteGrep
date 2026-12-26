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

Only live-count and live-lines read the current directory. Live operations compare the new bytes to the saved ones, including replacements of the same size. They do not update the archive. Snapshot-count, snapshot-lines and snapshot-session continue to see the original generation until the application opens a new one. The reader skips dot-prefixed names and reparse points. It requires UTF-8 names and treats file contents as bytes. It does not implement ignore files or binary detection.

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

The query runs again for each request. Only the documents, indexes and scratch allocations are retained. For the Rust API, see the [line index](../../docs/tools/catalog/src/words.md) and [timings](../../docs/research/b31/README.md).
