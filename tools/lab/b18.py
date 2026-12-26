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
from host import affinity

ROOT = Path("target/b18")
ROUNDS = 48
CONFIRM_ROUNDS = 36
ARMS = {
    "B17": ("B17", "eager"),
    "fresh": ("B18", "eager"),
    "flat": ("B18", "flat"),
    "pages": ("B18", "pages"),
    "short": ("B18", "flat"),
    "trace": ("profile", "flat"),
}
PROGRAMS = {
    "B17": ROOT / "spitegrep.exe",
    "B18": RELEASE / "spitegrep.exe",
    "profile": ROOT / "profile.exe",
    "launcher": RELEASE / "launch.exe",
}


def plan():
    yield from b13.plan(ARMS, (1801, 1802))


def confirm_plan():
    yield from b13.plan(["pages"], (1803, 1804))


def pause(arm, i, q):
    if i < 0 or arm == "short":
        return 2
    if arm == "trace":
        return 25 if q == 0 else 2
    return 250 if arm == "flat" or q == 0 else 2


def validate_programs(root):
    ids = {r["arm"]: r["sha256"] for r in rows(root, "programs")}
    previous = next(
        r
        for r in rows(Path("docs/research/b17/check"), "programs")
        if r["arm"] == "B17"
    )
    if (
        ids.keys() != PROGRAMS.keys()
        or ids["B17"] != previous["sha256"]
        or len(set(ids.values())) != len(ids)
    ):
        raise ValueError(ids)


def wake_plan():
    for seed in (1801, 1802):
        yield "cpython", "resize", "trace", seed


def run(root, wake=False, confirm=False):
    rounds = CONFIRM_ROUNDS if confirm else ROUNDS
    schedule = confirm_plan if confirm else wake_plan if wake else plan
    root.mkdir(parents=True, exist_ok=True)
    b10.verify()
    if (b10.ROOT / "fixtures.csv").read_bytes() != Path(
        "docs/research/b10/fixtures.csv"
    ).read_bytes():
        raise ValueError("fixtures")
    for name, path in PROGRAMS.items():
        if name == "launcher":
            continue
        if subprocess.check_output([path, "--version"], text=True).strip() != (
            "spitegrep 0.17.0" if name == "B17" else "spitegrep 0.18.0"
        ):
            raise ValueError(path)
    write(
        root,
        "programs",
        "arm bytes sha256",
        [
            (name, path.stat().st_size, digest(path.read_bytes()))
            for name, path in PROGRAMS.items()
        ],
    )
    validate_programs(root)
    with (
        (root / "edits.csv").open("w", newline="") as f,
        tempfile.TemporaryDirectory(dir=root) as tmp,
    ):
        writer = csv.DictWriter(
            f,
            [*KEYS, "pause_ns", "sleeping", "payload_bytes", *PHASES],
            lineterminator="\n",
        )
        writer.writeheader()
        for tree, case, arm, seed in schedule():
            name, mode = ARMS[arm]
            transport = "idle-split-" + mode
            cmd = [
                PROGRAMS["launcher"],
                "14",
                str(rounds),
                str(seed),
                "delivery",
                PROGRAMS[name],
                tree,
                transport,
                case,
            ]
            env = {k: v for k, v in os.environ.items() if not k.startswith("SPITE_")}
            env.update(
                SPITE_OBSERVE_PARK="1",
                SPITE_NO_REPEAT="1",
                SPITE_LARGE_IDLE_MS=str(250 if wake else pause(arm, 0, 0)),
            )
            if confirm or wake or arm == "flat":
                env["SPITE_IDLE_ALL"] = "1"
            trace = Path(tmp) / f"{tree}-{case}-{seed}.csv"
            if arm == "trace":
                env["SPITE_PHASES"] = str(trace.resolve())
            with affinity(14):
                raw = subprocess.check_output(cmd, env=env, timeout=90, text=True)
            data = list(csv.DictReader(io.StringIO(raw)))
            if len(data) != rounds + 12:
                raise ValueError(cmd)
            if arm == "trace":
                with trace.open() as file:
                    samples = list(csv.DictReader(file))
                if len(samples) != len(data) + 3:
                    raise ValueError(trace)
            for i, r in enumerate(data):
                if r["arm"] != transport:
                    raise ValueError(r)
                r["arm"] = arm
                if arm == "trace":
                    r.update(instrument(r, samples[i]))
                writer.writerow(r)
            f.flush()
            print(tree, case, arm, seed, flush=True)
    b10.verify()


def wake_summary(root):
    validate_programs(root)
    service(root, wake_plan, {"trace"}, singles={"trace"}, rounds=ROUNDS)
    samples = defaultdict(list)
    for row in rows(root, "edits"):
        i = int(row["round"])
        if i < 0:
            continue
        if (
            int(row["pause_ns"]) < 249000000
            or int(row["payload_bytes"]) < 16
            or row["sleeping"] not in ("0", "1")
        ):
            raise ValueError(row)
        for name in ("all", "first" if i == 0 else "later", f"query{row['query']}"):
            samples[row["seed"], name].append(row)
    cols = [*PHASES, "ready_ns", "owned_ns", "write_ns"]
    write(
        root,
        "wake",
        "seed sample n " + " ".join(c.removesuffix("_ns") + "_us" for c in cols),
        [
            [*key, len(data), *[median(int(r[c]) for r in data) / 1000 for c in cols]]
            for key, data in sorted(samples.items())
        ],
    )


def summarize(root):
    validate_programs(root)
    confirm = next(rows(root, "edits"))["seed"] == "1803"
    rounds = CONFIRM_ROUNDS if confirm else ROUNDS
    mixed = ("pages",) if confirm else ("flat", "short")
    service(
        root, confirm_plan if confirm else plan, {"trace"}, singles=ARMS, rounds=rounds
    )
    groups = defaultdict(list)
    oracle = {
        (r["tree"], int(r["query"]), int(r["mask"])): r["sha256"]
        for r in rows(Path("docs/research/b10"), "fixtures")
    }
    for r in rows(root, "edits"):
        arm = r["arm"]
        i = int(r["round"])
        q = int(r["query"])
        ms = 250 if confirm and i >= 0 else pause(arm, i, q)
        update = ARMS[arm][1] in ("flat", "pages")
        if (
            r["sleeping"] not in ("0", "1")
            or int(r["write_ns"]) <= 0
            or int(r["pause_ns"]) < (ms - 1) * 1000000
        ):
            raise ValueError(r)
        if (
            bool(r["payload_bytes"]) != update
            or update
            and int(r["payload_bytes"]) < 16
        ):
            raise ValueError(r)
        if i < 0:
            continue
        r["primary_ns"] = r["ready_ns"] if update else r["owned_ns"]
        mask = int(r["mask"])
        r["changed"] = (
            oracle[r["tree"], q, mask] != oracle[r["tree"], q, mask ^ int(r["edit"])]
        )
        for seed in [r["seed"], "all"]:
            for query in [str(q), "all"] if arm in mixed else [str(q)]:
                groups[arm, r["tree"], r["case"], seed, query, ms].append(r)
    output = []
    for key, data in sorted(groups.items()):
        n = len(data)
        if n != rounds * (2 if key[3] == "all" else 1) // (1 if key[4] == "all" else 3):
            raise ValueError(key)

        def us(k, data=data):
            return [int(r[k]) / 1000 for r in data]

        changed = [r for r in data if r["changed"]]
        primary = us("primary_ns")
        full = us("owned_ns")
        sizes = [int(r["bytes"]) for r in data]
        payload = [int(r["payload_bytes"]) for r in data if r["payload_bytes"]]
        output.append(
            [
                *key,
                n,
                sum(int(r["sleeping"]) for r in data),
                min(sizes),
                max(sizes),
                median(us("pause_ns")),
                min(us("pause_ns")),
                pct(us("write_ns")),
                pct(us("ready_ns")),
                median(primary),
                pct(primary),
                pct(primary, 0.99),
                max(primary),
                sum(t < 100 for t in primary),
                len(changed),
                pct(us("primary_ns", changed)) if changed else "",
                median(full),
                pct(full),
                sum(t < 100 for t in full),
                pct([x - y for x, y in zip(full, us("ready_ns"))]),
                pct([x + y for x, y in zip(primary, us("write_ns"))]),
                pct([x + y for x, y in zip(full, us("write_ns"))]),
                median(payload) if payload else "",
                pct(payload) if payload else "",
                sum(payload) / sum(sizes) if payload else "",
            ]
        )
    write(
        root,
        "cells",
        "arm tree case seed query idle_ms n parked min_bytes max_bytes pause_median_us pause_min_us write_p95_us ready_p95_us primary_p50_us primary_p95_us primary_p99_us primary_max_us primary_under_100us changed_n changed_p95_us full_p50_us full_p95_us full_under_100us copy_p95_us with_write_p95_us full_with_write_p95_us payload_median_bytes payload_p95_bytes payload_ratio",
        output,
    )
    for arm in mixed if confirm else ARMS:
        for q in ("0", "all") if arm in mixed else ("0",):
            selected = [
                r
                for r in rows(root, "cells")
                if r["arm"] == arm and r["seed"] == "all" and r["query"] == q
            ]
            if len(selected) != 9:
                raise ValueError(arm)
            for name in ("primary_p95_us", "full_p95_us"):
                values = [float(r[name]) for r in selected]
                print(
                    arm, q, name, sum(v < 100 for v in values), min(values), max(values)
                )


if __name__ == "__main__":
    if sys.argv[1] == "run":
        run(ROOT)
        summarize(ROOT)
    elif sys.argv[1] == "check":
        run(ROOT / "check", confirm=True)
        summarize(ROOT / "check")
    elif sys.argv[1] == "wake":
        run(ROOT / "wake", wake=True)
        wake_summary(ROOT / "wake")
    elif Path(sys.argv[1]).name == "wake":
        wake_summary(Path(sys.argv[1]))
    else:
        summarize(Path(sys.argv[1]))
