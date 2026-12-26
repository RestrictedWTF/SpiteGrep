import re
import subprocess
import sys
from bisect import bisect_right
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median

from b12 import digest
from b12service import PHASES, instrument
from b12stats import rows, write

ROOT = Path("target/b21")
RUNS = {"dense": (6000, 1), "idle": (120, 250)}
FIELDS = {
    "read_syscall": "!ntreadfile",
    "fast_read": "!ntfscopyreada",
    "cached": "!ccmapandcopyfromcache",
    "copy": "!cccopybytestouserbuffer",
    "fetch": "!ccfetchdataforread",
    "ntfs": "ntfs.sys!",
    "filters": "fltmgr.sys!",
    "metadata": "!ntqueryinformationfile",
    "memcpy": "!memcpy",
}


def capture(root):
    n, delay = RUNS[root.name]
    names = ("launch.exe", "b20trace.exe")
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

    if len(app) != n + 12 or len(samples) != n + 15:
        raise ValueError("sample count")
    freq = int(app[0]["frequency"])
    offsets = [qpc[p] * 1_000_000 / freq - t for p, t in starts.values()]
    if len(offsets) != 2 or max(offsets) - min(offsets) > 1:
        raise ValueError(offsets)
    bounds = []
    for i, r in enumerate(app[12:]):
        if (
            r["tree"],
            r["case"],
            r["arm"],
            r["seed"],
            int(r["round"]),
            int(r["frequency"]),
            int(r["repeat_ns"]),
        ) != ("cpython", "resize", "idle-split-burst", "2100", i, freq, 0) or int(
            r["pause_ns"]
        ) < delay * 1000000 - 50000:
            raise ValueError(r)
        close = int(r["close_qpc"]) * 1_000_000 / freq - median(offsets)
        ph = instrument(r, samples[i + 12])
        cursor = close
        ends = []
        for k in PHASES:
            cursor += ph[k] / 1000
            ends.append(cursor)
        bounds.append((close, ends, close + int(r["owned_ns"]) / 1000))
    times = [b[0] for b in bounds]
    stacks = defaultdict(list)
    hits = []
    issues = 0
    intervals = set()
    with stream.open("rb") as f:
        for line in f:
            if not line.lstrip().startswith(
                (
                    b"SampledProfile,",
                    b"Stack,",
                    b"InvalidEvent/",
                    b"ProfileFreq-DCStart,",
                )
            ):
                continue
            cols = line.split(b",", 4)
            if len(cols) < 5 or not cols[1].strip().isdigit():
                continue
            kind = cols[0].strip()
            t = int(cols[1])
            if kind.startswith(b"InvalidEvent/"):
                if times[0] <= t <= bounds[-1][2] or any(
                    x.encode() in line for x in names
                ):
                    raise ValueError("undecoded benchmark event")
                issues += 1
                continue
            if kind == b"ProfileFreq-DCStart":
                intervals.add(int(cols[4].split(b",")[1]))
                continue
            stack = kind == b"Stack"
            tid = cols[2 if stack else 3].strip().decode()
            if tid not in (client, server):
                continue
            idx = bisect_right(times, t) - 1
            if idx < 0:
                continue
            close, ends, full = bounds[idx]
            if t >= full:
                continue
            if stack:
                stacks[tid, t].append(
                    cols[4].split(b",")[1].strip().decode(errors="replace")
                )
                continue
            role = "server" if tid == server else "client"
            if role == "server":
                if t >= ends[-2]:
                    continue
                phase = PHASES[bisect_right(ends, t)]
            else:
                phase = "waiting" if t < ends[-1] else "copy"
            cpu = int(cols[4].split(b",")[1])
            hits.append((tid, t, idx, role, phase, cpu))
    if intervals != {10000}:
        raise ValueError(intervals)
    observed = []
    for tid, t, i, role, phase, cpu in hits:
        frames = stacks[tid, t]
        joined = " ".join(frames).lower()
        r = app[i + 12]
        keep = [
            v
            for v in frames
            if re.fullmatch(
                r"(?i)(?:ntoskrnl\.exe|ntfs\.sys|fltmgr\.sys|ntdll\.dll|kernelbase\.dll)![A-Za-z_][A-Za-z_0-9]*",
                v,
            )
        ]
        observed.append(
            [
                i,
                r["query"],
                r["edit"],
                role,
                phase,
                cpu,
                round(t - times[i], 2),
                r["ready_ns"],
                r["owned_ns"],
                len(frames),
                *[int(token in joined) for token in FIELDS.values()],
                ">".join(keep),
            ]
        )
    write(
        root,
        "samples",
        "round query edit role phase cpu relative_us ready_ns owned_ns depth "
        + " ".join(FIELDS)
        + " symbols",
        observed,
    )
    write(
        root,
        "quality",
        "edits delay_ms clock_spread_us invalid_outside lost_events lost_buffers samples",
        [[n, delay, max(offsets) - min(offsets), issues, 0, 0, len(hits)]],
    )
    print(root, len(hits), Counter((v[3], v[4]) for v in observed), issues)
    write(
        root,
        "programs",
        "arm bytes sha256",
        [
            (name, p.stat().st_size, digest(p.read_bytes()))
            for name in names
            for p in [Path("target/b20") / name]
        ],
    )


def summarize(folder):
    records = []
    for run, (count, delay) in RUNS.items():
        stream = list(rows(folder / run, "samples"))
        (quality,) = rows(folder / run, "quality")
        if (
            int(quality["edits"]) != count
            or int(quality["delay_ms"]) != delay
            or not 0 <= float(quality["clock_spread_us"]) <= 1
            or int(quality["samples"]) != len(stream)
            or int(quality["lost_events"]) + int(quality["lost_buffers"]) != 0
        ):
            raise ValueError(run)
        groups = defaultdict(list)
        for r in stream:
            if (
                not 0 <= int(r["round"]) < count
                or (r["role"], r["phase"])
                not in {
                    ("client", "copy"),
                    ("client", "waiting"),
                    *(("server", k) for k in PHASES[:-1]),
                }
                or any(
                    int(r[k]) != int(token in r["symbols"].lower())
                    for k, token in FIELDS.items()
                )
                or not 0 <= float(r["relative_us"]) < int(r["owned_ns"]) / 1000 + 0.01
            ):
                raise ValueError(r)
            groups[r["role"], r["phase"]].append(r)
        if run == "dense" and not any(
            int(r["read_syscall"]) for r in groups["server", "read"]
        ):
            raise ValueError("No resolved NtReadFile stack")
        for keys, data in sorted(groups.items()):
            records.append(
                [
                    run,
                    *keys,
                    len(data),
                    sum(int(r["depth"]) > 0 for r in data),
                    sum(int(r["ready_ns"]) >= 100000 for r in data),
                    *[sum(int(r[k]) for r in data) for k in FIELDS],
                ]
            )
    write(
        folder,
        "stacks",
        "run role phase samples walked late_pages " + " ".join(FIELDS),
        records,
    )


if __name__ == "__main__":
    if len(sys.argv) == 1:
        for run in RUNS:
            capture(ROOT / run)
        summarize(ROOT)
    else:
        summarize(Path(sys.argv[1]))
