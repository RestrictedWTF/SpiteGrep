import csv
import io
import os
import subprocess
import sys
from pathlib import Path

import b19
from b12 import digest
from b12stats import pct, rows, write

ROOT = Path("target/b20")
BASE = Path("docs/research/b19/burst")


def check(root):
    here = root / "burst"
    b19.summarize(here)
    compare = [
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
    for a, b in zip(rows(BASE, "edits"), rows(here, "edits"), strict=True):
        if any(a[k] != b[k] for k in compare):
            raise ValueError((a, b))
    if (root / "control.csv").exists():
        control_summary(root, compare)
    for folder in (BASE, here):
        program = next(r for r in rows(folder, "programs") if r["arm"] == "launcher")
        if folder == BASE:
            launcher = program
        elif launcher != program:
            raise ValueError("launcher changed")


CONTROL = [("b19", 1901), ("b20", 1901), ("b20", 1902), ("b19", 1902)]


def control():
    b19.verify()
    env = {k: v for k, v in os.environ.items() if not k.startswith("SPITE_")}
    env.update(
        SPITE_OBSERVE_PARK="1",
        SPITE_NO_REPEAT="1",
        SPITE_IDLE_ALL="1",
        SPITE_LARGE_IDLE_MS="250",
    )
    data = []
    for label, seed in CONTROL:
        service = ROOT / (label + ".exe")
        programs = {
            r["arm"]: r["sha256"]
            for r in rows(BASE if label == "b19" else ROOT / "burst", "programs")
        }
        launcher = ROOT / "launch.exe"
        if (
            digest(launcher.read_bytes()) != programs["launcher"]
            or digest(service.read_bytes()) != programs["burst"]
        ):
            raise ValueError("unexpected control binary")
        raw = subprocess.check_output(
            [
                launcher,
                "free",
                "60",
                str(seed),
                "delivery",
                service,
                "cpython",
                "idle-split-burst",
                "resize",
            ],
            env=env,
            timeout=90,
            text=True,
        )
        for r in csv.DictReader(io.StringIO(raw)):
            if r["arm"] != "idle-split-burst":
                raise ValueError(r)
            r["arm"] = label
            data.append(r)
        print(label, seed, flush=True)
    b19.verify()
    write(ROOT, "control", " ".join(data[0]), [r.values() for r in data])
    check(ROOT)


def control_summary(root, compare):
    ref = {
        (int(r["seed"]), int(r["round"])): r
        for r in rows(BASE, "edits")
        if r["tree"] == "cpython" and r["case"] == "resize"
    }
    records = list(rows(root, "control"))
    schedule = [(label, seed, i) for label, seed in CONTROL for i in range(-12, 60)]
    for (label, seed, i), r in zip(schedule, records, strict=True):
        if (
            r["arm"] != label
            or any(r[k] != ref[seed, i][k] for k in compare)
            or int(r["owned_ns"]) < int(r["ready_ns"])
            or int(r["ready_ns"]) < 1
            or (i >= 0 and (int(r["pause_ns"]) < 249000000 or r["sleeping"] != "1"))
        ):
            raise ValueError(r)
    groups = []
    for label in ("b19", "b20"):
        g = [r for r in records if r["arm"] == label and int(r["round"]) >= 0]
        groups.append([label, len(g), sum(int(r["cpu_before"]) >= 16 for r in g)])
        for k in ("ready_ns", "owned_ns"):
            values = [int(r[k]) / 1000 for r in g]
            groups[-1].extend(
                [pct(values), pct(values, 0.99), sum(v >= 100 for v in values)]
            )
    write(
        root,
        "crossover",
        "arm n client_before_E ready_p95 ready_p99 ready_misses full_p95 full_p99 full_misses",
        groups,
    )


if __name__ == "__main__":
    if sys.argv[1:] == ["control"]:
        control()
        sys.exit(0)
    if sys.argv[1:] == ["measure"]:
        b19.measure(ROOT, "burst", ROOT / "launch.exe", ROOT / "b20.exe", "0.20.0")
        check(ROOT)
    else:
        check(Path(sys.argv[1]))
