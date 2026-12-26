import math
import sys
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read

FIXED = ("absent", "rare", "symbol", "pair", "common", "changed", "insert")
CHANGING = ("whole", "inside", "miss", "union")
MODES = [(a, b) for a in ("rows", "postings") for b in ("count", "lines")]
N = 256


def summarize(folder):
    result = []
    for tree in ("cpython", "blood"):
        root = folder / tree
        (build,) = read(root / "build.csv")
        assert int(build["distinct"]) == len(CHANGING) * N
        expected = {(c, i) for c in FIXED for i in range(-4, N)} | {
            (CHANGING[i % 4], i) for i in range(4 * N)
        }
        samples = defaultdict(dict)
        groups = defaultdict(list)
        slots = defaultdict(Counter)
        for row in read(root / "times.csv"):
            case = row["case"]
            i = int(row["round"])
            key = row["arm"], row["mode"]
            series = (case, *key)
            answer = (int(row["hits"]), int(row["bytes"]))
            ns = int(row["ns"])
            slot = int(row["slot"])
            run = samples[case, i]
            assert key in MODES and key not in run and ns >= 0
            assert slot in range(4)
            offset = i if case in FIXED else i // 4
            assert MODES[([0, 1, 3, 2][slot] + offset) % 4] == key
            run[key] = (answer, slot)
            if i >= 0:
                slots[series][slot] += 1
                groups[series].append((ns, *answer))
                if case in CHANGING:
                    groups["mixed", *key].append((ns, *answer))
        assert samples.keys() == expected
        for (case, _), run in samples.items():
            assert set(run) == set(MODES)
            assert len({a for a, _ in run.values()}) == 1
            assert {s for _, s in run.values()} == set(range(4))
            assert (next(iter(run.values()))[0][0] == 0) == (case in ("absent", "miss"))
        for counts in slots.values():
            assert sorted(counts.values()) == [N // 4] * 4
        for (case, arm, mode), data in groups.items():
            if case in FIXED:
                assert len({(h, b) for _, h, b in data}) == 1
            times = sorted(t for t, _, _ in data)
            n = len(times)
            result.append(
                (
                    tree,
                    case,
                    arm,
                    mode,
                    n,
                    median(h for _, h, _ in data),
                    median(b for _, _, b in data),
                    median(times) / 1000,
                    times[math.ceil(n * 0.95) - 1] / 1000,
                    times[math.ceil(n * 0.99) - 1] / 1000,
                    sum(t < 100000 for t in times),
                    max(times) / 1000,
                )
            )
    write(
        folder / "summary.csv",
        "tree case arm mode n median_hits median_line_bytes median_us p95_us p99_us under_100us max_us",
        result,
    )


if __name__ == "__main__":
    summarize(Path(sys.argv[1]))
