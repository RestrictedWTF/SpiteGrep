import csv
import io
import os
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

import b19
from b12 import digest
from b12stats import pct, rows, write
from b21plot import chart
from b21stacks import summarize as stack_summary

ROOT = Path("target/b21")
BASE = Path("docs/research/b20/burst")
CHECK = [
    "tree",
    "case",
    "seed",
    "round",
    "query",
    "edit",
    "mask",
    "input_bytes",
    "matches",
    "bytes",
    "repeat_ns",
    "allowed",
    "payload_bytes",
]
EXTRA = ["staged", "retained", "cpu_ready", "cpu_owned"]
ORDER = [
    ("ordered", 1901),
    ("overlap", 1901),
    ("adaptive", 1901),
    ("adaptive", 1902),
    ("overlap", 1902),
    ("ordered", 1902),
]


def verify(a, b, overlap):
    if any(a[k] != b[k] for k in CHECK) or not 0 < int(b["ready_ns"]) <= int(
        b["owned_ns"]
    ):
        raise ValueError((a, b))
    if int(b["round"]) >= 0 and (
        int(b["pause_ns"]) < 249000000 or b["sleeping"] != "1"
    ):
        raise ValueError(b)
    if overlap:
        staged, retained, c1, c2 = (int(b[k]) for k in EXTRA)
        if not (
            0 <= retained <= min(staged, int(b["bytes"]))
            and staged <= 512 * 1024
            and all(int(b["allowed"]) & (1 << cpu) for cpu in (c1, c2))
        ):
            raise ValueError(b)
    elif any(b.get(k) for k in EXTRA):
        raise ValueError(b)


def report(folder):
    root = folder / "burst"
    b19.summarize(root)
    data = defaultdict(list)
    for a, b in zip(rows(BASE, "edits"), rows(root, "edits"), strict=True):
        verify(a, b, True)
        if int(b["round"]) < 0:
            continue
        for label, r in [("B20", a), ("B21", b)]:
            for tree, case in [
                ("all", "all"),
                (r["tree"], "all"),
                (r["tree"], r["case"]),
            ]:
                for query in ("all", r["query"]):
                    data[label, tree, case, query].append(r)
    records = []
    for key, group in sorted(data.items()):
        row = [*key, *metrics(group)]
        size = sum(int(r["bytes"]) for r in group)
        staged = sum(int(r.get("staged", 0)) for r in group)
        retained = sum(int(r.get("retained", 0)) for r in group)
        row.extend(
            [
                size,
                staged,
                retained,
                size - retained,
                staged - retained,
                size + staged - retained,
            ]
        )
        if key[0] == "B21":
            row.extend(
                [
                    sum(int(r["cpu_ready"]) >= 16 for r in group),
                    sum(r["cpu_ready"] != r["cpu_owned"] for r in group),
                ]
            )
        else:
            row.extend(["", ""])
        records.append(row)
    write(
        folder,
        "traffic",
        "version tree case query "
        + HEADER
        + " result_bytes staged_bytes retained_bytes finish_bytes discarded_bytes vector_writes ready_E copy_cpu_changed",
        records,
    )
    chart(folder)
    if (folder / "control.csv").exists():
        control_report(folder)


HEADER = "n before_E ready_p50 ready_p95 ready_p99 ready_misses full_p50 full_p95 full_p99 full_misses finish_p50 finish_p95 finish_p99 crossings"


def metrics(group):
    ready, full = ([int(r[k]) / 1000 for r in group] for k in ("ready_ns", "owned_ns"))
    finish = [b - a for a, b in zip(ready, full, strict=True)]
    values = [len(group), sum(int(r["cpu_before"]) >= 16 for r in group)]
    for collection in (ready, full):
        values.extend(
            [
                median(collection),
                pct(collection),
                pct(collection, 0.99),
                sum(v >= 100 for v in collection),
            ]
        )
    return [
        *values,
        median(finish),
        pct(finish),
        pct(finish, 0.99),
        sum(a < 100 <= b for a, b in zip(ready, full, strict=True)),
    ]


def control():
    b19.verify()
    launcher = ROOT / "control.exe"
    service = ROOT / "b21.exe"
    programs = {r["arm"]: r["sha256"] for r in rows(ROOT / "burst", "programs")}
    if digest(service.read_bytes()) != programs["burst"]:
        raise ValueError("control service")
    write(
        ROOT,
        "programs",
        "arm bytes sha256",
        [
            (p.stem, p.stat().st_size, digest(p.read_bytes()))
            for p in [launcher, service]
        ],
    )
    output = []
    for tree in ("cpython", "blood"):
        for mode, seed in ORDER:
            env = {k: v for k, v in os.environ.items() if not k.startswith("SPITE_")}
            env.update(
                SPITE_OBSERVE_PARK="1",
                SPITE_NO_REPEAT="1",
                SPITE_IDLE_ALL="1",
                SPITE_LARGE_IDLE_MS="250",
            )
            if mode != "ordered":
                env["SPITE_OVERLAP"] = mode
            raw = subprocess.check_output(
                [
                    launcher,
                    "free",
                    "60",
                    str(seed),
                    "delivery",
                    service,
                    tree,
                    "idle-split-burst",
                    "resize",
                ],
                text=True,
                timeout=90,
                env=env,
            )
            for r in csv.DictReader(io.StringIO(raw)):
                if r.pop("arm") != "idle-split-burst":
                    raise ValueError(r)
                r["arm"] = mode
                for k in EXTRA:
                    r.setdefault(k, "")
                output.append(r)
            print(tree, mode, seed, flush=True)
    b19.verify()
    keys = list(output[0])
    write(ROOT, "control", " ".join(keys), [[r[k] for k in keys] for r in output])
    control_report(ROOT)


def control_report(folder):
    ref = {
        (r["tree"], int(r["seed"]), int(r["round"])): r
        for r in rows(BASE, "edits")
        if r["case"] == "resize"
    }
    jobs = [
        (tree, mode, seed, i)
        for tree in ("cpython", "blood")
        for mode, seed in ORDER
        for i in range(-12, 60)
    ]
    programs = {r["arm"]: r["sha256"] for r in rows(folder, "programs")}
    if set(programs) != {"control", "b21"} or programs["b21"] != next(
        r["sha256"] for r in rows(folder / "burst", "programs") if r["arm"] == "burst"
    ):
        raise ValueError("control service hash")
    limits = defaultdict(lambda: 524288)
    groups = defaultdict(list)
    for (tree, mode, seed, i), r in zip(jobs, rows(folder, "control"), strict=True):
        if r["arm"] != mode:
            raise ValueError(r)
        verify(ref[tree, seed, i], r, mode != "ordered")
        if mode == "adaptive":
            key = (tree, seed, r["query"])
            limit = limits[key]
            staged, kept = int(r["staged"]), int(r["retained"])
            if staged > limit:
                raise ValueError("adaptive budget")
            if staged - kept > 8192:
                limits[key] = kept + 8192
            elif staged == limit == kept:
                limits[key] = min(limit + 8192, 524288)
        if i >= 0:
            groups[tree, mode].append(r)
    write(
        folder,
        "crossover",
        "tree mode " + HEADER + " result_bytes staged_bytes retained_bytes",
        [
            [
                *k,
                *metrics(g),
                *[
                    sum(int(r[j] or 0) for r in g)
                    for j in ("bytes", "staged", "retained")
                ],
            ]
            for k, g in groups.items()
        ],
    )


if __name__ == "__main__":
    arg = sys.argv[1]
    if arg == "measure":
        b19.measure(
            ROOT, "burst", ROOT / "launch.exe", ROOT / "b21.exe", "0.21.0", overlap=True
        )
        report(ROOT)
    elif arg == "control":
        control()
    else:
        report(Path(arg))
        stack_summary(Path(arg))
