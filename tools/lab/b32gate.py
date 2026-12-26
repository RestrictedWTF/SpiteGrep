import os
import subprocess
import sys
from collections import Counter, defaultdict
from itertools import permutations
from pathlib import Path

from b23 import write
from b29 import read
from b32 import CASES, TREES, timing
from b32notify import phases, report, traces
from b32prepare import programs
from b32trace import join
from b32window import run

ARMS = ("signal", "prime")
EVENTS = (
    "armed",
    "signals",
    "wakes",
    "parked_breaks",
    "probe",
    "success",
    "probe_overlap",
    "early",
)


def warm_trace(root, release):
    root.mkdir(parents=True)
    programs(root, release)
    for i, tree in enumerate(TREES):
        for arm in ARMS[:: 1 - 2 * (i % 2)]:
            trial = root / f"warm{arm}trace"
            trial.mkdir(exist_ok=True)
            env = dict(
                os.environ, SPITE_CATALOG_TIMELINE=str(trial / f"{tree}.host.csv")
            )
            with (trial / f"{tree}.client.csv").open("xb") as out:
                subprocess.run(
                    [release / "examples/edits.exe", tree, arm, "0"],
                    env=env,
                    stdout=out,
                    check=True,
                    timeout=60,
                )


def inspect(root, parked):
    reference = {}
    events = []
    breakdown = []
    misses = []
    fields = [
        "seed",
        "round",
        "query",
        "edit",
        "input",
        "bytes",
        "early",
        "client_start",
        "host_start",
        "host_end",
        "client_end",
        "lead",
        "probe_time",
        "probe_overlap",
        "dispatch",
        "drain",
        "transfer",
        "file_overhead",
        "compare",
        "update",
        "publish",
        "apply",
        "finish",
        "full",
        "transaction",
    ]
    prefix = "idle" if parked else "warm"
    for arm in ARMS:
        trial = root / f"{prefix}{arm}trace"
        groups = {tree: [] for tree in TREES}
        for tree in TREES:
            assert all(r["arm"] == arm for r in read(trial / f"{tree}.client.csv"))
            for row in read(trial / f"{tree}.host.csv"):
                r = {k: int(v) for k, v in row.items()}
                assert r["parked_breaks"] <= min(r["signals"], r["wakes"])
                if r["probe"]:
                    assert arm == "prime" and r["parked_breaks"] and r["callbacks"]
                    assert (
                        r["wake"]
                        <= r["probe"]
                        <= r["probed"]
                        <= r["prepared"]
                        <= r["enter"]
                    )
                    assert r["success"] in (0, 1)
                else:
                    assert not r["probed"] and not r["success"]
            for case, r in join(trial, tree):
                key = tree, case, r["seed"], r["round"]
                dims = tuple(
                    r[k]
                    for k in (
                        "edit",
                        "mask",
                        "query",
                        "input",
                        "hits",
                        "bytes",
                        "payload",
                    )
                )
                assert reference.setdefault(key, dims) == dims
                assert r["collected"] <= r["prepared"] <= r["enter"]
                r["probe_time"] = r["probed"] - r["probe"]
                r["probe_overlap"] = max(0, r["probed"] - max(r["probe"], r["closed"]))
                r["prepare"] = r["prepared"] - r["collected"]
                r["file_overhead"] = r["read"] - r["transfer"]
                r["lead"] = r["closed"] - r["prepared"] if r["prepared"] else ""
                if r["full"] >= 100000:
                    misses.append((arm, tree, case, *(r[k] for k in fields)))
                groups[tree].append(r)
            assert len(groups[tree]) == (216 if parked else 720)
        groups["all"] = [r for batch in groups.values() for r in batch]
        for tree, rows in groups.items():
            counts = Counter(k for r in rows for k in EVENTS if r[k])
            events.append(
                (
                    arm,
                    tree,
                    len(rows),
                    *(counts[k] for k in EVENTS),
                    sum(r["full"] >= 100000 for r in rows),
                    *timing(r["full"] for r in rows),
                )
            )
            for label in ("all", "probed", "skipped", "miss"):
                group = [
                    r
                    for r in rows
                    if label in ("all", "probed" if r["probe"] else "skipped")
                    or (label == "miss" and r["full"] >= 100000)
                ]
                for metric in (
                    "save",
                    "probe_time",
                    "probe_overlap",
                    "prepare",
                    "dispatch",
                    "read",
                    "transfer",
                    "file_overhead",
                    "compare",
                    "full",
                    "transaction",
                ):
                    values = [
                        r[metric]
                        for r in group
                        if r["probe"] or not metric.startswith("probe_")
                    ]
                    if values:
                        breakdown.append(
                            (arm, tree, label, metric, len(values), *timing(values))
                        )
    write(
        root / "events.csv",
        "arm tree n armed signals wakes parked_breaks probes success overlap early misses median_us p95_us p99_us",
        events,
    )
    write(
        root / "breakdown.csv",
        "arm tree group stage n median_us p95_us p99_us",
        breakdown,
    )
    write(root / "misses.csv", "arm tree case " + " ".join(fields), misses)
    if parked:
        phases(root, ARMS)


def release_report(root):
    report(root, ARMS)
    groups = defaultdict(list)
    for folder in sorted(p for p in root.iterdir() if p.is_dir()):
        for arm in ARMS:
            for tree in TREES:
                batch = read(folder / f"{tree}-{arm}.csv")
                assert all(r["arm"] == arm and r["tree"] == tree for r in batch)
                for r in batch:
                    if int(r["round"]) < 0:
                        continue
                    for group, label in (
                        ("pass", folder.name),
                        ("file", r["edit"]),
                        ("query", r["query"]),
                    ):
                        for t in (tree, "all"):
                            groups[arm, group, label, t].append(r)
    out = []
    for key, rows in sorted(groups.items()):
        arm, group, label, tree = key
        other = groups[ARMS[1 - ARMS.index(arm)], group, label, tree]
        assert len(rows) == len(other)
        values = [int(r["full_ns"]) for r in rows]
        sizes = [int(r["input"]) for r in rows]
        out.append(
            (
                *key,
                len(values),
                min(sizes),
                max(sizes),
                *timing(values),
                sum(v >= 100000 for v in values),
                max(values) / 1000,
                timing(r["transaction_ns"] for r in rows)[2],
            )
        )
    write(
        root / "groups.csv",
        "arm group label tree n min_input max_input median_us p95_us p99_us misses max_us transaction_p99_us",
        out,
    )


def compare(root):
    for trials in (("warm", "reverse", "idle"), ("burst", "phases")):
        binaries = [read(root / t / "programs.csv") for t in trials]
        assert all(b == binaries[0] and len(b) == 2 for b in binaries)
    groups = defaultdict(list)
    for trial in ("warm", "reverse"):
        for i, trees in enumerate(permutations(TREES)):
            for j, tree in enumerate(trees):
                first = (i + j + int(trial == "reverse")) % 2
                for k, arm in enumerate(ARMS):
                    path = root / trial / f"warm{i + 1}" / f"{tree}-{arm}.csv"
                    order = "first" if k == first else "second"
                    for row in read(path):
                        if int(row["round"]) < 0:
                            continue
                        assert row["arm"] == arm and row["tree"] == tree
                        for position in ("both", order):
                            for t, c in ((tree, row["case"]), ("all", "all")):
                                groups[arm, position, t, c].append(row)
    assert len(groups) == len(ARMS) * 3 * (1 + len(TREES) * len(CASES))
    out = []
    for key, rows in sorted(groups.items()):
        _, position, tree, case = key
        assert case in (*CASES, "all")
        assert len(rows) == 1440 * (2 if position == "both" else 1) * (
            9 if tree == "all" else 1
        )
        for clock in ("write_close", "full", "transaction"):
            values = [int(r[clock + "_ns"]) for r in rows]
            out.append(
                (
                    *key,
                    clock,
                    len(values),
                    *timing(values),
                    sum(v >= 100000 for v in values),
                    max(values) / 1000,
                )
            )
    write(
        root / "order.csv",
        "arm order tree case clock n median_us p95_us p99_us misses max_us",
        out,
    )


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    if len(sys.argv) == 4:
        release = Path(sys.argv[2]).resolve()
        mode = sys.argv[3]
        if mode == "phases":
            traces(root, release, ARMS)
        elif mode == "burst":
            warm_trace(root, release)
        else:
            assert mode in ("warm", "idle", "reverse")
            run(
                root, release, mode == "idle", ARMS[::-1] if mode == "reverse" else ARMS
            )
    else:
        assert len(sys.argv) == 2
    if (root / "warm").is_dir() and (root / "reverse").is_dir():
        compare(root)
    elif (root / "idlesignaltrace").exists():
        inspect(root, True)
    elif (root / "warmsignaltrace").exists():
        inspect(root, False)
    else:
        release_report(root)
