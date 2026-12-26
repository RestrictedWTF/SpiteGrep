import os
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

from b23 import write
from b29 import read
from b32 import TREES, edits, timing
from b32cores import analyze, capture, sensitivity
from b32prepare import programs
from b32trace import join, summarize
from b32window import run

ARMS = ("window", "signal")


def traces(root, release, arms=ARMS):
    root.mkdir(parents=True)
    programs(root, release)
    capture(root / "cpus.csv")
    for i, tree in enumerate(("blood", "python", "cpython")):
        for arm in arms[:: 2 * (i % 2) - 1]:
            trial = root / f"idle{arm}trace"
            trial.mkdir(exist_ok=True)
            env = dict(
                os.environ, SPITE_CATALOG_TIMELINE=str(trial / f"{tree}.host.csv")
            )
            with (trial / f"{tree}.client.csv").open("xb") as out:
                subprocess.run(
                    [release / "examples/edits.exe", tree, arm, "250", "36"],
                    stdout=out,
                    env=env,
                    check=True,
                    timeout=125,
                )
            assert len(list(join(trial, tree))) == 216


def phases(root, arms=ARMS):
    coverage = []
    for arm in arms:
        trial = root / f"idle{arm}trace"
        by_tree = {t: [r for _, r in join(trial, t)] for t in TREES}
        by_tree["all"] = [r for batch in by_tree.values() for r in batch]
        for tree, rows in by_tree.items():
            assert len(rows) == (648 if tree == "all" else 216)
            if arm == "window":
                assert all(r["armed"] == r["signals"] == 0 for r in rows)
            coverage.append(
                (
                    arm,
                    tree,
                    len(rows),
                    sum(r["armed"] > 0 for r in rows),
                    sum(r["signals"] > 0 for r in rows),
                    sum(r["early"] for r in rows),
                    sum(r["full"] >= 100000 for r in rows),
                    sum(r["early"] and r["full"] >= 100000 for r in rows),
                    *(
                        timing(r["closed"] - r["collected"] for r in rows if r["early"])
                        if any(r["early"] for r in rows)
                        else ("", "", "")
                    ),
                )
            )
    analyze(root)
    summarize(root)
    sensitivity(root)
    write(
        root / "coverage.csv",
        "arm tree n armed breaks early misses early_misses lead_us lead_p95_us lead_p99_us",
        coverage,
    )


def report(root, arms=ARMS):
    edits(root)
    groups = defaultdict(list)
    extra = defaultdict(list)
    key = [
        "tree",
        "case",
        "seed",
        "round",
        "query",
        "edit",
        "mask",
        "input",
        "hits",
        "bytes",
        "payload",
    ]
    runs = sorted(path for path in root.iterdir() if path.is_dir())
    assert len(runs) in (1, 6)
    for folder in runs:
        for tree in TREES:
            old, new = [read(folder / f"{tree}-{arm}.csv") for arm in arms]
            assert len(old) == len(new) == 792
            for a, b in zip(old, new, strict=True):
                assert all(a[k] == b[k] for k in key)
                if int(a["round"]) < 0:
                    continue
                for r in (a, b):
                    for t in ("all", tree):
                        for q in ("all", r["query"]):
                            groups[r["arm"], t, q].append(int(r["full_ns"]))
                            if "transaction_ns" in r:
                                for clock in ("write_close", "full", "transaction"):
                                    extra[r["arm"], t, q, clock].append(
                                        int(r[clock + "_ns"])
                                    )
    output = []
    for (arm, tree, q), values in sorted(groups.items()):
        assert len(values) == len(runs) * 240 * (3 if tree == "all" else 1) * (
            3 if q == "all" else 1
        )
        output.append(
            (
                arm,
                tree,
                q,
                len(values),
                *timing(values),
                sum(v >= 100000 for v in values),
                max(values) / 1000,
            )
        )
    if extra:
        assert len(extra) == 3 * len(groups)
        clocks = []
        for (arm, tree, q, clock), values in sorted(extra.items()):
            assert len(values) == len(groups[arm, tree, q])
            clocks.append(
                (
                    arm,
                    tree,
                    q,
                    clock,
                    len(values),
                    *timing(values),
                    sum(v >= 100000 for v in values),
                    max(values) / 1000,
                )
            )
        write(
            root / "pooled.csv",
            "arm tree query clock n median_us p95_us p99_us misses max_us",
            clocks,
        )
    write(
        root / "summary.csv",
        "arm tree query n median_us p95_us p99_us misses max_us",
        output,
    )


if __name__ == "__main__":
    dest = Path(sys.argv[1]).resolve()
    if len(sys.argv) == 4:
        release = Path(sys.argv[2]).resolve()
        if sys.argv[3] == "phases":
            traces(dest, release)
        else:
            assert sys.argv[3] in ("warm", "idle")
            run(dest, release, sys.argv[3] == "idle", ARMS)
    else:
        assert len(sys.argv) == 2
    if (dest / "cpus.csv").exists():
        phases(dest)
    else:
        report(dest)
