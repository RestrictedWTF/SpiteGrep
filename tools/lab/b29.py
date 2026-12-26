import csv
import math
import statistics
import sys
from pathlib import Path

import b23

TREES = {"cpython": 3196, "blood": 6228}
WIDTHS = (12, 16, 18)
ROUNDS = 32


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f))


def center(samples):
    assert len(samples) == ROUNDS and min(samples) >= 0
    return (
        statistics.median(samples) / 1000,
        sorted(samples)[math.ceil(0.95 * len(samples)) - 1] / 1000,
    )


def report(root):
    expected = {}
    cases = []
    mapping = []
    build = []
    for tree, n in TREES.items():
        for bits in WIDTHS:
            folder = root / f"{tree}-{bits}"
            facts = read(folder / "build.csv")
            assert len(facts) == 1
            f = facts[0]
            assert int(f["files"]) == n and int(f["bits"]) == bits
            build.append(
                (
                    tree,
                    bits,
                    n,
                    f["bytes"],
                    f["archive_bytes"],
                    *(
                        int(f[key]) / 1e6
                        for key in ("read_ns", "signature_ns", "create_ns")
                    ),
                )
            )
            stages = {}
            for r in read(folder / "reopen.csv"):
                if int(r["round"]) < 0:
                    continue
                values = {k: int(v) for k, v in r.items() if k != "round"}
                base = sum(values[k] for k in ("map_ns", "validate_ns"))
                values["open_query_ns"] = (
                    base + values["snapshot_ns"] + values["query_ns"]
                )
                values["open_live_ns"] = (
                    base + values["reconcile_ns"] + values["live_ns"]
                )
                for k, v in values.items():
                    series = stages.setdefault(k, [])
                    assert int(r["round"]) == len(series)
                    series.append(v)
            assert len(stages) == 8
            for k, samples in stages.items():
                mapping.append((tree, bits, k.removesuffix("_ns"), *center(samples)))
            groups = {}
            for r in read(folder / "search.csv"):
                i = int(r["round"])
                if i < 0:
                    continue
                case = r["case"]
                arm = r["arm"]
                answer = (int(r["hits"]), int(r["bytes"]))
                assert expected.setdefault((tree, case), answer) == answer
                key = case, arm
                data = groups.setdefault(key, [])
                assert len(data) == i and answer[0] >= 0
                data.append(r)
            assert len(groups) == 28
            for (case, arm), data in groups.items():
                candidates = {int(d["candidates"]) for d in data}
                assert len(candidates) == 1
                c = candidates.pop()
                assert 0 <= c <= n and (arm != "all" or c == n)
                times = [
                    center([int(d[key]) for d in data])
                    for key in ("filter_ns", "count_ns", "lines_ns")
                ]
                cases.append(
                    (
                        tree,
                        bits,
                        case,
                        arm,
                        c,
                        *expected[tree, case],
                        *times[0],
                        *times[1],
                        *times[2],
                    )
                )
    b23.write(
        root / "summary.csv",
        "tree bits case arm candidates hits bytes filter_us filter_p95_us count_us count_p95_us lines_us lines_p95_us",
        cases,
    )
    b23.write(root / "restart.csv", "tree bits stage median_us p95_us", mapping)
    b23.write(
        root / "cost.csv",
        "tree bits files bytes archive_bytes read_ms signature_ms create_ms",
        build,
    )


if __name__ == "__main__":
    report(Path(sys.argv[1]))
