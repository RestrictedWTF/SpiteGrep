import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read


def replay(root, before, after):
    assert before.resolve() != after.resolve()
    root.mkdir(parents=True, exist_ok=True)
    for i in range(10):
        for tag, path in (("fixed", before), ("line", after))[:: 1 - 2 * (i % 2)]:
            with (root / f"{tag}{i}.csv").open("xb") as out:
                subprocess.run([path], stdout=out, check=True, timeout=60)


def analyze(root):
    timing = defaultdict(list)
    detail = []
    for tag in ("fixed", "line"):
        for i in range(10):
            rows = read(root / f"{tag}{i}.csv")
            assert len(rows) == 40
            seen = set()
            for r in rows:
                key = (r["tree"], int(r["file"]), r["shape"])
                assert key not in seen
                seen.add(key)
                assert 0 <= int(r["covered"]) <= int(r["after"])
                assert int(r["elapsed_ns"]) > 0
                timing[tag, key].append(
                    (
                        tuple(
                            int(r[x])
                            for x in ("before", "after", "rounds", "patches", "covered")
                        ),
                        int(r["elapsed_ns"]),
                    )
                )
    for key in sorted({k for _, k in timing}):

        def result(tag, key=key):
            values = timing[tag, key]
            assert len(values) == 10 and len({v[0] for v in values}) == 1
            dimensions = values[0][0]
            return dimensions, median(t / dimensions[2] for _, t in values)

        a, old = result("fixed")
        b, new = result("line")
        assert a[:3] == b[:3]
        detail.append(
            (
                *key,
                *a[:2],
                *a[3:],
                *b[3:],
                round(old, 2),
                round(new, 2),
                round(old / new, 3),
            )
        )
    write(
        root / "summary.csv",
        "tree file shape before after fixed_patches fixed_bytes line_patches line_bytes fixed_ns line_ns speedup",
        detail,
    )
    for shape in sorted({d[2] for d in detail}):
        group = [d for d in detail if d[2] == shape]
        print(
            shape,
            len(group),
            sum(d[6] for d in group),
            sum(d[8] for d in group),
            round(median(d[-1] for d in group), 3),
            sum(d[-1] > 1 for d in group),
        )


if __name__ == "__main__":
    location = Path(sys.argv[1])
    if len(sys.argv) == 4:
        replay(location, Path(sys.argv[2]), Path(sys.argv[3]))
    analyze(location)
