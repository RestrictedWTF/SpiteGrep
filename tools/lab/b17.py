import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

import b13
import b14
from b12 import RELEASE
from b12stats import pct, rows, service, write

ROOT = Path("target/b17")
REMOTE = ("B17", "idle-split-retain", 14)
LOCAL = ("B17", "idle-local", 14)
ARMS = {
    "B16": ("B16", "idle-split-retain", 14),
    "service": REMOTE,
    "library": LOCAL,
    "service_single": REMOTE,
    "library_single": LOCAL,
    "rearm": LOCAL,
    "service_idle": REMOTE,
    "rearm_idle": LOCAL,
}
PROGRAMS = {
    "B16": ROOT / "spitegrep.exe",
    "B17": RELEASE / "spitegrep.exe",
    "launcher": RELEASE / "launch.exe",
}


CHECK = {a: ARMS[a] for a in ("service", "library", "rearm")}


def plan(arms):
    yield from b13.plan(arms, (1703, 1704) if arms == CHECK else (1701, 1702))


def options(arm):
    env = {}
    if arm.endswith("_idle"):
        env["SPITE_IDLE_SWEEP"] = "1"
    if arm.startswith("rearm"):
        env["SPITE_REARM"] = "1"
    if env or arm.endswith("_single"):
        env["SPITE_NO_REPEAT"] = "1"
    return env


def summarize(root):
    binaries = {r["arm"]: r["sha256"] for r in rows(root, "programs")}
    prior = next(
        r for r in rows(Path("docs/research/b16"), "programs") if r["arm"] == "B16"
    )
    if binaries.keys() != PROGRAMS.keys() or binaries["B16"] != prior["sha256"]:
        raise ValueError("unexpected program manifest")
    arms = CHECK if next(rows(root, "edits"))["seed"] == "1703" else ARMS
    singles = {arm for arm in arms if "SPITE_NO_REPEAT" in options(arm)}
    service(root, lambda: plan(arms), set(), singles=singles)
    groups = defaultdict(list)
    oracle = {
        (r["tree"], int(r["query"]), int(r["mask"])): r["sha256"]
        for r in rows(Path("docs/research/b10"), "fixtures")
    }
    for r in rows(root, "edits"):
        arm = r["arm"]
        embedded = ARMS[arm] == LOCAL
        if r["sleeping"] not in ("0", "1") or (
            embedded and (r["sleeping"] != "0" or r["ready_ns"] != r["owned_ns"])
        ):
            raise ValueError(r)
        if (
            bool(r["rearm_ns"]) != arm.startswith("rearm")
            or int(r["rearm_ns"] or 0) < 0
            or int(r["write_ns"]) <= 0
        ):
            raise ValueError(r)
        i = int(r["round"])
        q = int(r["query"])
        delay = 2
        if i >= 0 and arm.endswith("_idle") and q == 0:
            delay = [10, 50, 10, 50, 10, 50, 10, 50, 10, 250][(i // 12) % 10]
        if int(r["pause_ns"]) < (delay - 1) * 1000000:
            raise ValueError(r)
        if i < 0:
            continue
        key = r["tree"], q
        mask = int(r["mask"])
        changed = oracle[*key, mask] != oracle[*key, mask ^ int(r["edit"])]
        for seed in ("all", r["seed"]):
            for query in [str(q), "all"] if not arm.endswith("_idle") else [str(q)]:
                groups[arm, r["tree"], r["case"], seed, query, delay].append(
                    (r, changed)
                )
    data = []
    for key, items in sorted(groups.items()):

        def times(k, items=items):
            return [int(r[k]) / 1000 for r, _ in items]

        n = len(items)
        expected = {2: 120, 10: 60, 50: 48, 250: 12}[key[-1]]
        if n != expected * (2 if key[3] == "all" else 1) * (
            3 if key[4] == "all" else 1
        ):
            raise ValueError(key)
        totals = times("owned_ns")
        refill = [int(r["rearm_ns"] or 0) / 1000 for r, _ in items]
        changed = [v for v, (_, diff) in zip(totals, items) if diff]
        sizes = [int(r["bytes"]) for r, _ in items]
        data.append(
            [
                *key,
                n,
                min(sizes),
                max(sizes),
                sum(int(r["sleeping"]) for r, _ in items),
                median(times("pause_ns")),
                pct(times("write_ns")),
                pct(times("ready_ns")),
                pct([v - t for v, t in zip(totals, times("ready_ns"))])
                if ARMS[key[0]] != LOCAL
                else "",
                median(totals),
                pct(totals),
                pct(totals, 0.99),
                max(totals),
                sum(v < 100 for v in totals),
                len(changed),
                pct(changed) if changed else "",
                pct([w + t for w, t in zip(times("write_ns"), totals)]),
                pct(times("repeat_ns")) if key[0] not in singles else "",
                pct(refill) if key[0].startswith("rearm") else "",
                pct([x + t for x, t in zip(refill, totals)])
                if key[0].startswith("rearm")
                else "",
            ]
        )
    write(
        root,
        "cells",
        "arm tree case seed query idle_ms n min_bytes max_bytes parked pause_us write_p95_us ready_p95_us copy_p95_us total_p50_us total_p95_us total_p99_us max_us under_100us changed_n changed_p95_us with_write_p95_us repeat_p95_us rearm_p95_us with_rearm_p95_us",
        data,
    )
    for arm in arms:
        for ms in [10, 50, 250] if arm.endswith("_idle") else [2]:
            values = [
                float(r["total_p95_us"])
                for r in rows(root, "cells")
                if r["arm"] == arm
                and r["seed"] == "all"
                and r["query"] == "0"
                and int(r["idle_ms"]) == ms
            ]
            if len(values) != 9:
                raise ValueError(arm)
            print(arm, ms, sum(v < 100 for v in values), min(values), max(values))


if __name__ == "__main__":
    if sys.argv[1] in ("run", "check"):
        check = sys.argv[1] == "check"
        root = ROOT / "check" if check else ROOT
        b14.campaign(
            root,
            CHECK if check else ARMS,
            PROGRAMS,
            {"B16": "0.16.0", "B17": "0.17.0"},
            plan,
            options=options,
        )
        summarize(root)
    else:
        summarize(Path(sys.argv[1]))
