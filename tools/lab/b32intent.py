import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read
from b32 import TREES, timing
from b32cycles import validate
from b32frame import report
from b32pair import ARMS
from b32trace import join


def summarize(root):
    classes = {int(r["cpu"]): int(r["efficiency"]) for r in read(root / "cpus.csv")}
    identities = {}
    stats = []
    shifts = []
    for mode in ("warm", "idle"):
        d = root / mode
        report(d)
        pairs = defaultdict(dict)
        for arm in ARMS:
            path = d / f"{mode}{arm}trace"
            programs = read(path / "programs.csv")
            assert identities.setdefault(arm, programs) == programs
            groups = defaultdict(list)
            for tree in TREES:
                for case, r in join(path, tree):
                    validate(r)
                    assert ("exclusive_bytes" in r) == (arm == "after")
                    amount = r.get("exclusive_bytes", 0)
                    assert 0 <= amount <= 256 * 1024
                    if amount:
                        assert r["probe"] and r["edit"] in (1, 8)
                    r["amount"] = amount
                    r["class"] = classes[r["host_start"]]
                    r["prep"] = r["prepared"] - r["collected"] if r["prepared"] else 0
                    r["late"] = int(r["full"] >= 100000)
                    groups["all", "all"].append(r)
                    for label in ("all", r["class"]):
                        groups[r["edit"], label].append(r)
                    key = (tree, case, r["seed"], r["round"])
                    assert arm not in pairs[key]
                    pairs[key][arm] = r
            for (edit, level), rows in groups.items():
                reached = [r["amount"] for r in rows if r["amount"]]
                stats.append(
                    (
                        mode,
                        arm,
                        edit,
                        level,
                        len(rows),
                        sum(r["success"] for r in rows),
                        len(reached) if arm == "after" else "",
                        median(reached) if reached else "",
                        sum(r["prep_overlap"] > 0 for r in rows),
                        sum(r["late"] for r in rows),
                        *(
                            value
                            for k in (
                                "prep",
                                "transfer",
                                "read",
                                "compare",
                                "full",
                                "transaction",
                            )
                            for value in timing(r[k] for r in rows)
                        ),
                    )
                )
        comparisons = defaultdict(list)
        for matched in pairs.values():
            left, right = (matched[a] for a in ARMS)
            levels = ["all"]
            if left["class"] == right["class"]:
                levels.append("same_class")
                if right["amount"]:
                    levels.append("same_class_reached")
            for level in levels:
                comparisons[right["edit"], level].append((left, right))
        for (edit, level), rows in sorted(comparisons.items()):
            for field in ("transfer", "read", "compare", "full", "transaction"):
                delta = [b[field] - a[field] for a, b in rows]
                shifts.append(
                    (
                        mode,
                        edit,
                        level,
                        field,
                        len(delta),
                        sum(x < 0 for x in delta),
                        sum(x == 0 for x in delta),
                        median(delta) / 1000,
                    )
                )
    clocks = " ".join(
        f"{k}_{p}_us"
        for k in ("prep", "transfer", "read", "compare", "full", "transaction")
        for p in ("median", "p95", "p99")
    )
    write(
        root / "buffers.csv",
        "mode arm edit class n probes reached median_bytes prep_after_submit misses "
        + clocks,
        stats,
    )
    write(
        root / "paired.csv",
        "mode edit group field n faster equal median_change_us",
        shifts,
    )


if __name__ == "__main__":
    summarize(Path(sys.argv[1]))
