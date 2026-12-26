# Command

[Source](../../../../crates/cli/src/command.rs)

Run `spitegrep [OPTIONS] PATTERN [PATH ...]`. Use `--` before a pattern starting with a dash. See [options](flags.md), [file filters](paths.md), [binary handling](plain.md) and [formatted output](output.md). The command buffers 128 KiB of output. Status is 0 for matches or a closed output pipe, 1 for no matches and 2 for errors.

The default selects Archmage when available and uses automatic planning. Select `--backend=scalar|archmage|ispc|highway` and `--strategy=auto|trigram|first|sparse|fused|filtered|regex` to compare engines. Auto chooses adaptive SIMD positions for eligible Archmage literal alternatives. First retains the B3 first-byte scan. External backends require the native feature. Use `-a` to treat binary input as text and `--no-ignore` to disable automatic ignore rules.

[Input](input.md) accepts files, directories and stdin. An explicit `-jN` uses 1 through 64 workers. Omit it to select up to 24 for directories and up to eight for large streamed files, subject to CPU availability. Stdin always runs serially. Set `--buffer-kib=N` for a starting capacity of 1 through 4096 KiB per worker. The default is 256. Use `--mmap` only on a stable, single file with one worker. `--no-mmap` selects streaming.

Directory searches with multiple workers default to `--schedule=queue`. Use `--schedule=static` to divide a sorted path list into contiguous groups. Both preserve per-file and path ordering. The scheduler option has no effect on stdin, serial searches or single-file partitioning.

Use `--session [--no-mmap] FILE` for [persistent requests](session.md). Supply one regular file, one worker and no positional pattern or `-c`. Send the pattern and output mode in each request. Sessions map by default. The last explicit mapping flag wins.

For a directory use `--session --tree [-jN] [--mmap] DIR`. The default copies regular files into an in-memory snapshot. `--no-mmap` also selects the snapshot for a tree. `--mmap` uses guarded views and requires stable files. `--schedule=bytes` balances input bytes by default. `--schedule=files` uses the B7 grouping. `--buffer-kib` has no effect on stored tree bytes. Use `--cache-counts` to reuse counts across unchanged documents. Use `--trigram-index` in a tree session or service to precompute per-file signatures for [cold queries](../../engine/src/index.md). See [tree search](tree.md).

## Local service

`--serve=NAME [-jN] [--no-watch] [--cache-counts] [--cache-lines] [--cache-mib=N] [--schedule=bytes|files] DIR` owns an editable tree snapshot. It prints `ready` when the named pipe is bound. Keep the process running. Use `--connect=NAME [-c] PATTERN` from another command. Output and match exit codes follow the directory CLI. Configure the backend, strategy and workers on the server. Use `--connect=NAME --stop` to shut it down.

Ordinary requests drain [filesystem events](watch.md) before searching. Use `--no-watch` on the server to poll metadata instead. An owned standard-input tree can opt into notifications with `--watch` and the automatic commands. Use `--cache-lines` for incremental responses with full text. Both [cache modes](results.md) share a 16 MiB budget. Set `--cache-mib=N` with either mode to select 1–4096 MiB. `--changed=relative/path` forces one existing file update and skips all other checks. `--cached` skips all refresh work. These options are mutually exclusive. See [examples](../../../decisions/0008-refresh.md) and the [local transport](../../ipc/src/lib.md).

## Shared client

Add `--shared` to `--connect=NAME` for a mapped result, or combine it with `--session` for an interactive client. The persistent form reads tab-separated [queries](session.md) and automatically refreshes the service on each one. The client holds the only connection until quit or EOF. Close it before sending `--stop`. A single CLI invocation pays process and mapping setup each time.

For a tree session or server, `--cache-queries=N` sets the number of compiled patterns retained, from 1 to 64. The default is eight. Retaining a pattern enables reuse of its line or count entry when that mode is enabled and the result still fits the byte budget.

A build with `phases` adds a [service recorder](phase.md) around request handling. The normal CLI and service use the uninstrumented native release.

Use `--connect=NAME --mailbox --session` to keep the client open with [mailbox delivery](../../ipc/src/mailbox.md). `--shared` selects pipe control with mapped results. The switches are mutually exclusive. Either can also run a single request. Use the plain client for shutdown. The parser and command runner are exposed only for the executable and entry timing harness.

Use `--connect=NAME --park --session` for an immediate event wait on both sides. `--park`, `--mailbox` and `--shared` are mutually exclusive client transport flags. Omit the flag for `--stop`. A parked client works with the usual `--serve` command.

`--adaptive` is a fourth, mutually exclusive client transport. It negotiates event-based waits with bounded polling. Use the same flag throughout the session. The server does not need separate configuration.

## Editor service

`spitegrep --serve=NAME --editor --cache-lines DIR` opens a host-controlled snapshot. It rejects watch flags and inherits the service restrictions on session and file mapping options. Choose `--connect=NAME --cached` to read the snapshot from the CLI or use the [edit protocol](../../ipc/src/edit.md) from a resident client. A regular `auto` request fails on this service to avoid silently returning an outdated disk view. Both services share listener startup, tracing and shutdown.

## B16 watcher options

- `--serve=NAME --cache-lines --retain DIR` keeps up to eight shared handles. Use only with writers that allow shared reads.
- `--eager` includes retention and lets an event connection drain notifications while parked. The service still refreshes on automatic queries.
- `--boost` requires `--eager`. The listener requests above-normal priority for its own command thread. The process affinity and machine power plan are unchanged.

All three require a watched service. They cannot be combined with editor mode or `--no-watch`. The [segmented channel](../../ipc/src/lib.md) is selected by a resident Rust client. The existing CLI transports continue to receive flat replies.

## B17 eager compatibility

The command passes eager mode into the tree at construction. A parked eager listener waits on one duplicated directory event, so it keeps one directory read. The queued `--retain` mode polls all five slots at request time. Neither flag changes priority. B17 benchmarks use `--retain` without `--eager` or `--boost`.

## B19 eager wait set

The eager service passes all five cloned notification events to [the listener](../../ipc/src/lib.md). Both the existing segmented and new burst clients can use the same flag. The server still selects its priority independently. The [unpinned study](../../../research/b19/README.md) uses `--eager --cache-lines -j1`, leaving `--boost` off.

## B20 · Interruptible preparation

The filesystem listener passes a pending-request check to the session on idle callbacks. The editor ignores it. Request timing still starts at handler entry and ends on return. Any directory work between file close and handler entry remains in the client's measured interval. There is no new scheduling option.

## B24

For directory searches `--schedule=walk|feed|queue|static` overrides the [automatic selector](../../../decisions/0024-walk.md). This choice is separate from session scheduling and has no effect on single-file partitioning.

## B26

The CLI and PathOptions use the same Search::compile function. The command still owns argument handling, terminal detection, optional stdin and stdout.
