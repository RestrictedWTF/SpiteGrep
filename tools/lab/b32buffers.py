import os
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read
from b32 import CASES, TREES, timing
from b32cores import capture
from b32cycles import validate
from b32pair import FIELDS
from b32prepare import programs
from b32trace import join

POLICIES = {
    "inputs": ("none", "source", "scratch", "both"),
    "order": ("source_first", "scratch_first", "reverse", "alternating"),
}
CLOCKS = ("prepare", "handoff", "read", "transfer", "compare", "full", "transaction")


def samples(path, tree, offset):
    assert all(row["arm"] == "prime" for row in read(path / f"{tree}.client.csv"))
    for case, r in join(path, tree):
        validate(r)
        n = r["serial"] - 1
        base = 4 if path.parent.name == "order" else 0
        assert r["hints"] == base + (n + (n >> 2) + offset) % 4
        for bit, key in enumerate(("source_bytes", "scratch_bytes")):
            assert 0 <= r[key] <= 256 * 1024
            if r[key] and base == 0:
                assert r["hints"] & (1 << bit)
        r["prepare"] = r["prepared"] - r["collected"] if r["prepared"] else 0
        assert r["prepare"] >= 0
        yield case, r


def collect(root, release):
    assert root.name in POLICIES
    rotate(root, release, "SPITE_HINT_PASS", samples)


def rotate(root, release, variable, inspect, *, pauses=(0, 250)):
    root.mkdir(parents=True)
    capture(root / "cpus.csv")
    programs(root, release)
    for pause in pauses:
        mode = {0: "warm", 250: "idle"}.get(pause, f"ms{pause}_")
        for offset in range(4):
            path = root / f"{mode}{offset}trace"
            path.mkdir()
            pivot = offset % 3
            for tree in TREES[pivot:] + TREES[:pivot]:
                env = dict(
                    os.environ,
                    SPITE_CATALOG_TIMELINE=str((path / f"{tree}.host.csv").resolve()),
                )
                env[variable] = str(offset)
                with (path / f"{tree}.client.csv").open("xb") as f:
                    subprocess.run(
                        [
                            release / "examples/edits.exe",
                            tree,
                            "prime",
                            str(pause),
                            "36" if pause else "120",
                        ],
                        check=True,
                        stdout=f,
                        timeout=125,
                        env=env,
                    )
                options = {} if pause in (0, 250) else {"pause_ms": pause}
                rows = list(inspect(path, tree, offset, **options))
                assert len(rows) == (216 if pause else 720)
                print(
                    mode,
                    offset,
                    tree,
                    len(rows),
                    sum(r["full"] >= 100000 for _, r in rows),
                    flush=True,
                )


def stats(groups, labels):
    out = []
    for key, rows in groups.items():
        out.append(
            (
                *key,
                len(rows),
                sum(r["success"] for r in rows),
                sum(r["source_bytes"] > 0 for r in rows),
                sum(r["scratch_bytes"] > 0 for r in rows),
                sum(r["prep_overlap"] > 0 for r in rows),
                sum(r["full"] >= 100000 for r in rows),
                *(x for k in CLOCKS for x in timing(r[k] for r in rows)),
            )
        )
    names = " ".join(f"{k}_{p}_us" for k in CLOCKS for p in ("median", "p95", "p99"))
    return labels + " n probes source scratch after_submit misses " + names, out


def report(root):
    policies = POLICIES[root.name]
    cpus = {int(r["cpu"]): int(r["efficiency"]) for r in read(root / "cpus.csv")}
    summaries = defaultdict(list)
    workloads = defaultdict(list)
    shifts = defaultdict(list)
    for mode in ("warm", "idle"):
        pairs = defaultdict(dict)
        n = 216 if mode == "idle" else 720
        for offset in range(4):
            path = root / f"{mode}{offset}trace"
            for tree in TREES:
                data = list(samples(path, tree, offset))
                assert len(data) == n
                for case, r in data:
                    h = r["hints"] % 4
                    r["class"] = cpus[r["host_start"]]
                    row = pairs[tree, case, r["seed"], r["round"]]
                    assert h not in row
                    row[h] = r
                    workloads[mode, policies[h], tree, case].append(r)
                    for edit in ("all", r["edit"]):
                        for level in ("all", r["class"]):
                            summaries[mode, policies[h], edit, level].append(r)
        assert len(pairs) == 3 * n
        for row in pairs.values():
            assert set(row) == set(range(4))
            assert (
                len({tuple(r[k] for k in FIELDS if k != "case") for r in row.values()})
                == 1
            )
            for control, candidate in ((3, 1), (3, 2), (3, 0), (1, 0), (2, 0)):
                a, b = row[control], row[candidate]
                for group in ("all", "same_class"):
                    if group == "same_class" and a["class"] != b["class"]:
                        continue
                    for edit in ("all", a["edit"]):
                        shifts[
                            mode, policies[control], policies[candidate], edit, group
                        ].append((a, b))
        for policy in policies:
            assert len(summaries[mode, policy, "all", "all"]) == 3 * n
            for tree in TREES:
                for case in CASES:
                    assert len(workloads[mode, policy, tree, case]) == n // 3
    write(root / "buffers.csv", *stats(summaries, "mode policy edit class"))
    write(root / "workloads.csv", *stats(workloads, "mode policy tree case"))
    comparisons = []
    for key, pairs in shifts.items():
        for k in CLOCKS:
            changes = [b[k] - a[k] for a, b in pairs]
            comparisons.append(
                (
                    *key,
                    k,
                    len(pairs),
                    sum(x < 0 for x in changes),
                    sum(x == 0 for x in changes),
                    median(changes) / 1000,
                )
            )
    write(
        root / "paired.csv",
        "mode control candidate edit group clock n faster equal median_change_us",
        comparisons,
    )


if __name__ == "__main__":
    assert len(sys.argv) in (2, 3)
    root = Path(sys.argv[1])
    if len(sys.argv) == 3:
        collect(root, Path(sys.argv[2]))
    report(root)
