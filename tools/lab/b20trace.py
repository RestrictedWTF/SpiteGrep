import csv
import re
import subprocess
import sys
from bisect import bisect_right
from pathlib import Path
from statistics import mean, median

from b12 import digest
from b12service import PHASES, instrument
from b12stats import pct, rows, write
from b20plot import chart
from host import topology

ROOT = Path("target/b20")
RUNS = {"trace": "b19trace.exe", "updated": "b20trace.exe"}


def capture(root):
    names = ("launch.exe", RUNS[root.name])
    binaries = [ROOT / n for n in names]
    cpus = topology()
    levels = {c: e for c, _, e in cpus}
    if set(levels.values()) != {0, 1}:
        raise ValueError(cpus)
    stats = (root / "stats.txt").read_text(errors="replace")
    for key in ("Buffers", "Events"):
        if not re.search("Total # Lost " + key + r"\s*:\s*0\b", stats):
            raise ValueError("ETW loss")
    starts = {}
    threads = {}
    stream = root / "dump.csv"
    with stream.open(errors="replace") as f:
        for line in f:
            if line.lstrip().startswith(("P-Start,", "T-Start,")):
                kind, t, proc, thread, *_ = map(str.strip, line.split(","))
                for name in names:
                    if proc.startswith(name + " "):
                        if kind == "P-Start":
                            starts[name] = (
                                int(re.search(r"\(\s*(\d+)\)", proc)[1]),
                                int(t),
                            )
                        else:
                            threads.setdefault(name, thread)
            if len(threads) == 2:
                break
    client, server = (threads[n] for n in names)
    raw = subprocess.check_output(
        [
            "target/b5/clock.exe",
            root / "kernel.etl",
            *[str(p) for p, _ in starts.values()],
        ]
    )
    qpc = {int(p): int(t) for p, t in (s.split(b",") for s in raw.splitlines())}
    app = list(rows(root, "client"))
    samples = list(rows(root, "service"))
    if len(app) != 132 or len(samples) != 135:
        raise ValueError("sample count")
    freq = int(app[0]["frequency"])
    offsets = [qpc[p] * 1_000_000 / freq - t for p, t in starts.values()]
    if len(offsets) != 2 or max(offsets) - min(offsets) > 1:
        raise ValueError(offsets)
    points = [
        round(int(r["close_qpc"]) * 1_000_000 / freq - median(offsets), 2)
        for r in app[12:]
    ]
    bins = [[] for _ in points]
    invalid = []
    service_name = names[1].encode()
    with stream.open("rb") as f:
        for line in f:
            if not (
                service_name in line
                or b"launch.exe" in line
                or line.lstrip().startswith(
                    (
                        b"DPC,",
                        b"TimerDPC,",
                        b"Interrupt,",
                        b"ThreadDPC,",
                        b"InvalidEvent/",
                        b"DiskRead,",
                    )
                )
            ):
                continue
            head = line.split(b",", 2)
            if len(head) < 3 or not head[1].strip().isdigit():
                continue
            t = int(head[1])
            if head[0].strip().startswith(b"InvalidEvent/"):
                if (
                    any(name.encode() in line for name in names)
                    or points[0] - 5000 <= t <= points[-1] + 5000
                ):
                    raise ValueError(
                        "undecoded event inside campaign or from benchmark process"
                    )
                invalid.append(t)
            i = bisect_right(points, t + 5000) - 1
            if i < 0 or t > points[i] + 5000:
                continue
            r = [
                x.strip()
                for x in next(
                    csv.reader([line.decode(errors="replace")], skipinitialspace=True)
                )
            ]
            bins[i].append((t, r))
    print(
        root,
        "clock spread",
        max(offsets) - min(offsets),
        "invalid event timestamps",
        invalid,
    )
    write(
        root,
        "programs",
        "arm bytes sha256",
        [(p.stem, p.stat().st_size, digest(p.read_bytes())) for p in binaries],
    )
    records = []
    for i, (close, events) in enumerate(zip(points, bins, strict=True)):
        records.append(
            join(
                i,
                close,
                events,
                app[i + 12],
                samples[i + 12],
                freq,
                client,
                server,
                names[1],
                levels,
            )
        )
    write(root, "timeline", " ".join(records[0]), [r.values() for r in records])


def join(i, close, events, row, sample, freq, client, server, name, levels):
    if (
        (
            row["tree"],
            row["case"],
            row["arm"],
            row["seed"],
            row["repeat_ns"],
            row["sleeping"],
        )
        != ("cpython", "resize", "idle-split-burst", "2000", "0", "1")
        or int(row["frequency"]) != freq
        or int(row["round"]) != i
        or int(row["pause_ns"]) < 249000000
    ):
        raise ValueError(row)
    ph = instrument(row, sample)
    start = close + ph["send"] / 1000
    ready = close + int(row["ready_ns"]) / 1000
    full = close + int(row["owned_ns"]) / 1000
    save = close - int(row["write_ns"]) / 1000
    stop = ready - ph["receive"] / 1000

    def events_of(kind):
        return [(t, r) for t, r in events if r[0] == kind and save - 2 <= t <= full + 2]

    def switches(tid, j):
        return [(t, r) for t, r in events_of("CSwitch") if r[j] == tid]

    def overlap(a, b, c, d):
        return max(0, min(b, d) - max(a, c))

    def offcpu(tid, lo, hi):
        out = save - 2 if tid == server else None
        total = 0
        for t, r in events_of("CSwitch"):
            if r[9] == tid:
                out = t
            if r[3] == tid and out is not None:
                total += overlap(out, t, lo, hi)
                out = None
        if out is not None:
            total += overlap(out, full + 2, lo, hi)
        return total

    wakes = [t for t, r in events_of("ReadyThread") if r[5] == server]
    entries = switches(server, 3)
    notes = [
        t
        for t, r in events_of("FileIoOpEnd")
        if r[12] == "FileIoDirNotify" and name in r[2]
    ]
    reads = [(t, r) for t, r in events_of("FileIoRead") if r[3] == server]
    if len(reads) != 1:
        raise ValueError((i, len(reads)))
    a, req = reads[0]
    b, end = next(
        (t, r)
        for t, r in events_of("FileIoOpEnd")
        if r[12] == "FileIoRead" and r[7:9] == req[7:9] and t >= a
    )
    read_start = (
        start
        + sum(ph[k] for k in ("watch", "resolve", "parent", "open", "stat")) / 1000
    )
    read_end = read_start + ph["read"] / 1000
    if not (
        read_start - 2 <= a <= b <= read_end + 2
        and int(req[10], 16) == int(row["input_bytes"]) == int(end[11], 16)
        and int(end[10], 16) == 0
    ):
        raise ValueError((i, read_start, a, b, read_end))
    cpu = int(req[6])
    disks = [
        r
        for t, r in events_of("DiskRead")
        if r[3] == server or r[14] == req[8] or r[15].lower() == req[14].lower()
    ]
    hard = [r for t, r in events_of("HardFault") if r[3] == server]
    irqs = [
        (t, r)
        for t, r in events
        if r[0] in ("DPC", "TimerDPC", "Interrupt", "ThreadDPC")
        and int(r[3]) == cpu
        and a <= t <= b
    ]
    wake = wakes[0] if wakes else None
    scheduled = next((t for t, _ in entries if wake is not None and t >= wake), None)
    if not notes or wake is None or scheduled is None:
        raise ValueError(("atypical wake", i, notes, wakes, [t for t, _ in entries]))
    first = next(r for t, r in entries if t == scheduled)
    source = next(
        r for t, r in events_of("ReadyThread") if r[5] == server and t == wake
    )
    initial = int(first[16])
    if not save - 2 <= wake <= scheduled <= start + 2:
        raise ValueError((i, save, wake, scheduled, start))
    if int(next(r for t, r in reversed(entries) if t <= a)[16]) != cpu:
        raise ValueError(("read CPU", i))
    intervals = []
    waiting = None
    for t, r in events:
        if t < save - 2 or t > full + 2:
            continue
        if r[0] == "ReadyThread" and r[5] == server:
            waiting = t
        elif r[0] == "CSwitch" and r[3] == server and waiting is not None:
            intervals.append((waiting, t))
            waiting = None
    ready_delay = sum(overlap(lo, hi, close, start) for lo, hi in intervals)

    values = dict(
        round=i,
        edit=row["edit"],
        query=row["query"],
        input_bytes=row["input_bytes"],
        mask=row["mask"],
        matches=row["matches"],
        answer_bytes=row["bytes"],
        save_us=int(row["write_ns"]) / 1000,
        client_cpu=row["cpu_before"],
        server_cpu=cpu,
        dispatch_cpu=initial,
        dispatch_class=levels[initial],
        read_class=levels[cpu],
        prev_cstate=first[20],
        dispatch_priority=first[4],
        wakes=len(wakes),
        from_client=int(source[3] == client),
        waker_cpu=source[8],
        unwait_increment=source[7],
        replaced_idle=int(first[8].startswith("Idle ")),
        read_flags=int(req[11], 16),
        ready_wait_us=ready_delay,
        notify_rel_us=notes[0] - close,
        ready_rel_us=wake - close,
        dispatch_rel_us=scheduled - close,
        dispatch_delay_us=scheduled - wake,
        postclose_dispatch_us=overlap(wake, scheduled, close, start),
        request_offcpu_us=offcpu(server, close, start),
        handler_offcpu_us=offcpu(server, start, stop),
        client_offcpu_us=offcpu(client, close, full),
        file_offcpu_us=offcpu(server, a, b),
        file_us=int(end[9]),
        file_start_rel_us=a - close,
        file_end_rel_us=b - close,
        disk_reads=len(disks),
        hard_faults=len(hard),
        irq_records=len(irqs),
        **{k + "_us": v / 1000 for k, v in ph.items()},
        pages_us=int(row["ready_ns"]) / 1000,
        full_us=int(row["owned_ns"]) / 1000,
    )
    return values


def summarize(folder):
    traces = []
    samples = []
    for sub in RUNS:
        data = [
            {k: float(v) for k, v in r.items()} for r in rows(folder / sub, "timeline")
        ]
        if len(data) != 120:
            raise ValueError(sub)
        for i, r in enumerate(data):
            if (
                r["round"] != i
                or r["pages_us"] > r["full_us"]
                or abs(sum(r[k + "_us"] for k in PHASES) - r["pages_us"]) > 0.01
                or abs(
                    r["dispatch_rel_us"] - r["ready_rel_us"] - r["dispatch_delay_us"]
                )
                > 0.01
                or r["file_us"] > r["read_us"] + 2
            ):
                raise ValueError((i, r))
        samples.append(data)
        groups = {"all": data, "late": [r for r in data if r["pages_us"] >= 100]}
        for cl, tag in ((0, "E"), (1, "P")):
            for key in ("dispatch", "read"):
                groups[key + "_" + tag] = [r for r in data if r[key + "_class"] == cl]
            for slot in (1, 2, 4, 8):
                groups[f"read_{tag}_{slot}"] = [
                    r for r in groups["read_" + tag] if r["edit"] == slot
                ]
        for key, g in groups.items():
            if not g:
                continue
            counts = {
                "run": sub,
                "group": key,
                "n": len(g),
                "late": sum(r["pages_us"] >= 100 for r in g),
                "late_full": sum(r["full_us"] >= 100 for r in g),
                "before_close": sum(r["dispatch_rel_us"] < 0 for r in g),
                "moved": sum(r["server_cpu"] != r["dispatch_cpu"] for r in g),
                "read_descheduled": sum(r["file_offcpu_us"] > 0 for r in g),
            }
            for field in (
                "replaced_idle",
                "from_client",
                "disk_reads",
                "hard_faults",
                "irq_records",
            ):
                counts[field] = int(sum(r[field] for r in g))
            for field in (
                "dispatch_delay",
                "ready_wait",
                "postclose_dispatch",
                "request_offcpu",
                "send",
                "handler_offcpu",
                "stat",
                "read",
                "file",
                "file_offcpu",
                "verify",
                "commit",
                "scan",
                "receive",
                "client_offcpu",
                "pages",
                "full",
            ):
                values = [r[field + "_us"] for r in g]
                counts[field + "_avg"] = mean(values)
                counts[field + "_median"] = median(values)
                counts[field + "_p95"] = pct(values)
            traces.append(counts)
    for a, b in zip(*samples, strict=True):
        if any(
            a[k] != b[k]
            for k in (
                "round",
                "edit",
                "query",
                "input_bytes",
                "mask",
                "matches",
                "answer_bytes",
            )
        ):
            raise ValueError("mismatched trace schedules")
    write(folder, "groups", " ".join(traces[0]), [r.values() for r in traces])
    chart(folder, samples)


if __name__ == "__main__":
    if len(sys.argv) == 1:
        for sub in RUNS:
            capture(ROOT / sub)
        summarize(ROOT)
    else:
        summarize(Path(sys.argv[1]))
