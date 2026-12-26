import csv
import io
import os
import subprocess
import sys
import tempfile
from collections import defaultdict
from pathlib import Path
from statistics import median

import b10
import b13
from b10stats import KEYS
from b12 import RELEASE, digest
from b12service import PHASES, instrument
from b12stats import pct, rows, service, write
from b19plot import chart

ROOT = Path("target/b19")
ARMS = {
    "base": ("pages", ROOT / "base.exe", 60),
    "burst": ("burst", RELEASE / "spitegrep.exe", 120),
    "trace": ("burst", ROOT / "profile.exe", 60),
    "reftrace": ("pages", ROOT / "baseprofile.exe", 60),
    "short": ("burst", RELEASE / "spitegrep.exe", 300),
}
PROFILES = {"trace", "reftrace"}
FIELDS = ["pause_ns", "sleeping", "payload_bytes", "allowed", "cpu_before", "cpu_after"]


def plan(arm):
    if arm in PROFILES:
        for seed in (1903, 1904):
            yield "cpython", "resize", arm, seed
    else:
        yield from b13.plan([arm], (1901, 1902))


def verify():
    b10.verify()
    fixtures = Path("docs/research/b10/fixtures.csv")
    if (b10.ROOT / "fixtures.csv").read_bytes() != fixtures.read_bytes():
        raise ValueError("fixtures")
    for row in rows(fixtures.parent, "fixtures"):
        if int(row["query"]) < 3:
            path = (
                b10.ROOT
                / (row["tree"] + "-oracle")
                / (row["query"] + "-" + row["mask"])
            )
            if digest(path.read_bytes()) != row["sha256"]:
                raise ValueError(path)


def run(arm):
    version = "0.18.0" if arm in ("base", "reftrace") else "0.19.0"
    measure(ROOT, arm, RELEASE / "launch.exe", ARMS[arm][1], version)


def measure(folder, arm, launcher, exe, version, *, overlap=False):
    mode, _, rounds = ARMS[arm]
    root = folder / arm
    root.mkdir(parents=True, exist_ok=True)
    verify()
    if (
        subprocess.check_output([exe, "--version"], text=True).strip()
        != "spitegrep " + version
    ):
        raise ValueError(exe)
    write(
        root,
        "programs",
        "arm bytes sha256",
        [
            (name, p.stat().st_size, digest(p.read_bytes()))
            for name, p in [(arm, exe), ("launcher", launcher)]
        ],
    )
    transport = "idle-split-" + mode
    env = {k: v for k, v in os.environ.items() if not k.startswith("SPITE_")}
    env.update(
        SPITE_OBSERVE_PARK="1",
        SPITE_NO_REPEAT="1",
        SPITE_IDLE_ALL="1",
        SPITE_LARGE_IDLE_MS="2" if arm == "short" else "250",
    )
    extra = []
    if overlap:
        env["SPITE_OVERLAP"] = "1"
        extra = ["staged", "retained", "cpu_ready", "cpu_owned"]
    with (
        (root / "edits.csv").open("w", newline="") as out,
        tempfile.TemporaryDirectory(dir=root) as tmp,
    ):
        writer = csv.DictWriter(
            out, [*KEYS, *FIELDS, *PHASES, *extra], lineterminator="\n"
        )
        writer.writeheader()
        for tree, case, _, seed in plan(arm):
            cmd = [
                launcher,
                "free",
                str(rounds),
                str(seed),
                "delivery",
                exe,
                tree,
                transport,
                case,
            ]
            trace = Path(tmp) / f"{seed}.csv"
            if arm in PROFILES:
                env["SPITE_PHASES"] = str(trace.resolve())
            result = subprocess.check_output(cmd, env=env, timeout=120, text=True)
            data = list(csv.DictReader(io.StringIO(result)))
            if len(data) != rounds + 12:
                raise ValueError(cmd)
            if arm in PROFILES:
                with trace.open() as src:
                    samples = list(csv.DictReader(src))
                if len(samples) != len(data) + 3:
                    raise ValueError(trace)
            for i, r in enumerate(data):
                if r["arm"] != transport:
                    raise ValueError(r)
                r["arm"] = arm
                if arm in PROFILES:
                    r.update(instrument(r, samples[i]))
                writer.writerow(r)
            out.flush()
            print(
                arm,
                tree,
                case,
                seed,
                *[
                    pct([int(r[k]) / 1000 for r in data[12:]], 0.99)
                    for k in ("ready_ns", "owned_ns")
                ],
                flush=True,
            )
    verify()
    summarize(root)


def summarize(root):
    arm = root.name
    rounds = ARMS[arm][2]
    ids = {r["arm"]: r["sha256"] for r in rows(root, "programs")}
    if set(ids) != {arm, "launcher"} or len(set(ids.values())) != 2:
        raise ValueError(ids)
    if arm in ("base", "reftrace") and ids[arm] != next(
        r["sha256"]
        for r in rows(Path("docs/research/b18"), "programs")
        if r["arm"] == ("B18" if arm == "base" else "profile")
    ):
        raise ValueError(ids)
    service(root, lambda: plan(arm), PROFILES, singles=ARMS, rounds=rounds)
    groups = defaultdict(list)
    for r in rows(root, "edits"):
        i = int(r["round"])
        mask = int(r["allowed"])
        if (
            mask < 1
            or any(not ((1 << int(r[c])) & mask) for c in ("cpu_before", "cpu_after"))
            or r["sleeping"] not in ("0", "1")
            or int(r["write_ns"]) <= 0
            or int(r["payload_bytes"]) < 16
            or int(r["pause_ns"])
            < (249000000 if i >= 0 and arm != "short" else 1000000)
        ):
            raise ValueError(r)
        if i < 0:
            continue
        for seed in [r["seed"], "all"]:
            for q in [r["query"], "all"]:
                groups[r["tree"], r["case"], seed, q].append(r)
    cells = []
    for key, data in sorted(groups.items()):

        def us(k, data=data):
            return [int(r[k]) / 1000 for r in data]

        n = len(data)
        if n != rounds * (2 if key[2] == "all" else 1) // (1 if key[3] == "all" else 3):
            raise ValueError(key)
        ready, full, save = map(us, ("ready_ns", "owned_ns", "write_ns"))
        copy = [x - y for x, y in zip(full, ready, strict=True)]
        cells.append(
            [
                *key,
                n,
                sum(int(r["sleeping"]) for r in data),
                sum(r["cpu_before"] != r["cpu_after"] for r in data),
                min(us("pause_ns")),
                median(us("pause_ns")),
                *[
                    v
                    for values in (ready, full)
                    for v in (
                        median(values),
                        pct(values),
                        pct(values, 0.99),
                        max(values),
                        sum(x >= 100 for x in values),
                    )
                ],
                pct(copy),
                pct(copy, 0.99),
                pct(save, 0.99),
                pct([x + y for x, y in zip(save, ready, strict=True)], 0.99),
                pct([x + y for x, y in zip(save, full, strict=True)], 0.99),
            ]
        )
    write(
        root,
        "cells",
        "tree case seed query n parked cpu_changed pause_min_us pause_median_us ready_p50 ready_p95 ready_p99 ready_max ready_misses full_p50 full_p95 full_p99 full_max full_misses copy_p95 copy_p99 save_p99 inclusive_p99 inclusive_full_p99",
        cells,
    )
    for q in ("all", "0"):
        data = [
            r for r in rows(root, "cells") if r["seed"] == "all" and r["query"] == q
        ]
        for col in ("ready_p95", "ready_p99", "full_p95", "full_p99", "copy_p95"):
            values = [float(r[col]) for r in data]
            print(arm, q, col, sum(x < 100 for x in values), min(values), max(values))


def paired(root):
    def index(arm):
        return {
            (r["tree"], r["case"], r["seed"], int(r["round"])): r
            for r in rows(root / arm, "edits")
            if int(r["round"]) < ARMS["base"][2]
        }

    baseline = index("base")
    updated = index("burst")
    if baseline.keys() != updated.keys():
        raise ValueError("schedule")
    launchers = set()
    for arm in ARMS:
        summarize(root / arm)
        launchers.add(
            next(
                r["sha256"]
                for r in rows(root / arm, "programs")
                if r["arm"] == "launcher"
            )
        )
    if len(launchers) != 1:
        raise ValueError("launcher identity")
    groups = defaultdict(list)
    for key, a in baseline.items():
        b = updated[key]
        if any(
            a[k] != b[k]
            for k in (
                "query",
                "edit",
                "mask",
                "input_bytes",
                "matches",
                "bytes",
                "allowed",
                "payload_bytes",
            )
        ):
            raise ValueError(key)
        tree, case, _, i = key
        if i >= 0:
            for arm, r in (("base", a), ("burst", b)):
                groups[tree, case, arm].append(r)

    result = []
    for key, items in sorted(groups.items()):
        ready = [int(r["ready_ns"]) / 1000 for r in items]
        full = [int(r["owned_ns"]) / 1000 for r in items]
        copy = [x - y for x, y in zip(full, ready, strict=True)]
        late = sum(x >= 100 for x in ready)
        extra = sum(x >= 100 for x in full) - late
        result.append(
            [
                *key,
                len(items),
                *[
                    v
                    for xs in (ready, full, copy)
                    for v in (median(xs), pct(xs), pct(xs, 0.99))
                ],
                late,
                extra,
                late + extra,
            ]
        )
    write(
        root,
        "paired",
        "tree case arm n ready_p50 ready_p95 ready_p99 full_p50 full_p95 full_p99 copy_p50 copy_p95 copy_p99 ready_misses copy_crossings full_misses",
        result,
    )
    chart(root)


if __name__ == "__main__":
    for arg in sys.argv[1:]:
        if arg == "compare":
            paired(ROOT)
        elif Path(arg).name == "b19":
            paired(Path(arg))
        elif arg in ARMS:
            run(arg)
        else:
            summarize(Path(arg))
