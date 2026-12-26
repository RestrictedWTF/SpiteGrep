import math
import sys
from collections import defaultdict
from pathlib import Path
from statistics import mean, median

import b13
import b14
from b12 import RELEASE
from b12service import PHASES
from b12stats import pct, rows, service, write

ROOT = Path("target/b15")
ARMS = {
    "B14": ("B14", "idle-park", 14),
    "watched": ("B15", "idle-park", 14),
    "editor": ("B15", "idle-editor", 14),
    "diff": ("B15", "idle-diff", 14),
    "four": ("B15", "idle-editor", None),
    "watched_profile": ("profile", "idle-park", 14),
    "editor_profile": ("profile", "idle-editor", 14),
}
PROGRAMS = {
    "B14": ROOT / "spitegrep.exe",
    "B15": RELEASE / "spitegrep.exe",
    "profile": ROOT / "newprofile.exe",
    "launcher": RELEASE / "launch.exe",
}
SEEDS = (1501, 1502)


def plan(arms=ARMS):
    yield from b13.plan(arms, SEEDS)


def summarize(root, schedule=plan, arms=ARMS):
    service(root, schedule, b14.profiles(arms))
    groups = defaultdict(list)
    oracle = {
        (r["tree"], int(r["query"]), int(r["mask"])): r["sha256"]
        for r in rows(Path("docs/research/b10"), "fixtures")
    }
    for r in rows(root, "edits"):
        if int(r["pause_ns"]) < 1 or r["sleeping"] not in ("0", "1"):
            raise ValueError(r)
        if int(r["round"]) < 0:
            continue
        mask = int(r["mask"])
        query = r["tree"], int(r["query"])
        changed = oracle[*query, mask] != oracle[*query, mask ^ int(r["edit"])]
        for seed in ("all", r["seed"]):
            groups[r["arm"], r["tree"], r["case"], seed].append((r, changed))
    records = []
    tails = []
    queries = []
    for key, data in sorted(groups.items()):
        owned = [int(r["owned_ns"]) / 1000 for r, _ in data]
        changed = [int(r["owned_ns"]) / 1000 for r, diff in data if diff]
        asleep = [int(r["owned_ns"]) / 1000 for r, _ in data if r["sleeping"] == "1"]
        if key[-1] == "all":
            for q in ("0", "1", "2"):
                sample = [r for r, _ in data if r["query"] == q]
                sizes = [int(r["bytes"]) for r in sample]
                totals = [int(r["owned_ns"]) / 1000 for r in sample]
                queries.append(
                    [
                        *key[:3],
                        q,
                        len(sample),
                        min(sizes),
                        max(sizes),
                        median(totals),
                        pct(totals),
                        pct(totals, 0.99),
                        sum(v < 100 for v in totals),
                    ]
                )
        if key[-1] == "all" and key[0] in b14.profiles(arms):
            ranked = sorted((r for r, _ in data), key=lambda r: int(r["owned_ns"]))
            for label, samples in [
                ("all", ranked),
                ("slowest5", ranked[-math.ceil(len(data) * 0.05) :]),
            ]:
                tails.append(
                    [
                        *key[:3],
                        label,
                        len(samples),
                        *[mean(int(r[p]) for r in samples) / 1000 for p in PHASES],
                        mean(int(r["owned_ns"]) - int(r["ready_ns"]) for r in samples)
                        / 1000,
                        mean(int(r["owned_ns"]) for r in samples) / 1000,
                    ]
                )
        records.append(
            [
                *key,
                len(data),
                len(asleep),
                median(int(r["pause_ns"]) / 1000 for r, _ in data),
                pct([int(r["write_ns"]) / 1000 for r, _ in data]),
                pct([int(r["ready_ns"]) / 1000 for r, _ in data]),
                pct(
                    [(int(r["owned_ns"]) - int(r["ready_ns"])) / 1000 for r, _ in data]
                ),
                median(owned),
                pct(owned),
                pct(owned, 0.99),
                max(owned),
                sum(v < 100 for v in owned),
                pct(asleep) if asleep else "",
                len(changed),
                pct(changed) if changed else "",
                pct(
                    [(int(r["write_ns"]) + int(r["owned_ns"])) / 1000 for r, _ in data]
                ),
            ]
        )
    write(
        root,
        "queries",
        "arm tree case query n min_bytes max_bytes total_p50_us total_p95_us total_p99_us under_100us",
        queries,
    )
    write(
        root,
        "ownership",
        "arm tree case sample n " + " ".join(PHASES) + " copy total",
        tails,
    )
    write(
        root,
        "cells",
        "arm tree case seed n parked pause_us write_p95_us ready_p95_us copy_only_p95_us total_p50_us total_p95_us total_p99_us max_us under_100us parked_p95_us changed_n changed_p95_us with_write_p95_us",
        records,
    )


if __name__ == "__main__":
    if sys.argv[1] == "run":
        b14.campaign(
            ROOT,
            ARMS,
            PROGRAMS,
            {"B14": "0.14.0", "B15": "0.15.0", "profile": "0.15.0"},
            plan,
        )
        summarize(ROOT)
    else:
        summarize(Path(sys.argv[1]))
