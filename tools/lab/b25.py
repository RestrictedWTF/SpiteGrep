import csv
import math
import statistics
import sys
from pathlib import Path

import b23


def resident(folder):
    groups = {}
    shapes = {}
    with (folder / "kernel.csv").open() as f:
        for r in csv.DictReader(f):
            case = r["case"]
            signature = (int(r["bytes"]), int(r["hits"]))
            assert signature == shapes.setdefault(case, signature)
            by_arm = groups.setdefault(case, {})
            times = by_arm.setdefault(r["arm"], [])
            if int(r["round"]) < 0:
                continue
            assert int(r["round"]) == len(times)
            times.append(int(r["ns"]))
    rows = []
    assert len(groups) == 13
    for name, arms in groups.items():
        assert set(arms) == {"auto", "control"}
        medians = []
        for arm in ("auto", "control"):
            values = arms[arm]
            assert len(values) == 100
            medians.append(statistics.median(values) / 1e6)
            medians.append(sorted(values)[94] / 1e6)
        rows.append((name, *shapes[name], *medians, round(medians[2] / medians[0], 4)))
    b23.write(
        folder / "resident.csv",
        "case bytes hits auto_ms auto_p95_ms control_ms control_p95_ms speedup",
        rows,
    )


def paired(folder):
    groups = {}
    with (folder / "fresh.csv").open() as f:
        for r in csv.DictReader(f):
            if int(r["round"]) < 0:
                continue
            pair = int(r["pass"]), int(r["round"])
            arms = groups.setdefault(r["case"], {}).setdefault(pair, {})
            assert r["arm"] not in arms
            arms[r["arm"]] = int(r["ns"])
    rows = []
    assert set(groups) == set(b23.NAMES)
    for case, samples in groups.items():
        keys = set(next(iter(samples.values())))
        assert all(set(arms) == keys for arms in samples.values())
        assert len(samples) == 64
        for arm in sorted(keys - {"B25"}):
            left = [a["B25"] for a in samples.values()]
            right = [a[arm] for a in samples.values()]
            differences = [b - a for a, b in zip(left, right, strict=True)]
            p = math.ceil(0.95 * len(samples)) - 1
            rows.append(
                (
                    case,
                    arm,
                    len(samples),
                    sum(d > 0 for d in differences),
                    round(statistics.median(right) / statistics.median(left), 4),
                    round(sorted(right)[p] / sorted(left)[p], 4),
                    statistics.median(differences) / 1e6,
                )
            )
    b23.write(
        folder / "pairs.csv",
        "case other rounds b25_wins median_ratio p95_ratio paired_saving_ms",
        rows,
    )


if __name__ == "__main__":
    root = Path(sys.argv[1])
    resident(root)
    paired(root)
