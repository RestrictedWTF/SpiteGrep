import itertools
import subprocess
import sys
from pathlib import Path

from b23 import write
from b29 import read
from b32 import CASES, TREES, edits, timing
from b32prepare import programs
from b32trace import join


def run(root, release, parked, arms=("overlap", "window")):
    root.mkdir(parents=True)
    programs(root, release)
    for i, order in enumerate(itertools.permutations(TREES)):
        dest = root / (("idle" if parked else "warm") + str(i + 1))
        dest.mkdir()
        for j, tree in enumerate(order):
            for arm in arms[:: 1 - 2 * ((i + j) % 2)]:
                with (dest / f"{tree}-{arm}.csv").open("xb") as out:
                    subprocess.run(
                        [
                            release / "examples/edits.exe",
                            tree,
                            arm,
                            "250" if parked else "0",
                        ],
                        stdout=out,
                        check=True,
                    )
        if parked:
            break


def series(root):
    edits(root)
    paths = sorted(root.glob("*/*-overlap.csv"))
    if any(root.glob("*/*-window.csv")):
        for path in paths:
            yield "fixed", path
            yield "window", path.with_name(path.name.replace("overlap", "window"))
    else:
        for path in paths:
            yield path.parent.name.rstrip("0123456789"), path


def summarize(root):
    groups = {"fixed": [], "window": []}
    if (root / "idlewindowtrace").exists():
        for mode, rows in groups.items():
            for tree in TREES:
                trial = root / f"idle{mode}trace"
                for case, r in join(trial, tree):
                    rows.append(dict(r, case=case, tree=tree))
    else:
        for mode, path in series(root):
            for row in read(path):
                if int(row["round"]) >= 0:
                    groups[mode].append(row)
    keys = (
        "tree",
        "case",
        "seed",
        "round",
        "query",
        "mask",
        "edit",
        "input",
        "hits",
        "bytes",
        "payload",
    )

    def identity(r):
        return tuple(str(r[k]) for k in keys)

    assert sorted(map(identity, groups["fixed"])) == sorted(
        map(identity, groups["window"])
    )
    out = []
    for mode, rows in groups.items():
        assert len(rows) in (648, 2160, 12960)
        for tree in ("all", *TREES):
            for case in ("all", *CASES):
                for query in ("all", "0", "1", "2"):
                    data = [
                        r
                        for r in rows
                        if tree in ("all", r["tree"])
                        and case in ("all", r["case"])
                        and query in ("all", str(r["query"]))
                    ]
                    assert len(data) == len(rows) // 3 ** sum(
                        x != "all" for x in (tree, case, query)
                    )
                    total, staged, kept = [
                        sum(int(r[k]) for r in data)
                        for k in ("bytes", "staged", "kept")
                    ]
                    values = [int(r["full_ns"]) for r in data]
                    finish = (
                        timing(r["finish"] for r in data)
                        if "finish" in data[0]
                        else [""] * 3
                    )
                    out.append(
                        (
                            mode,
                            tree,
                            case,
                            query,
                            len(data),
                            total,
                            staged,
                            kept,
                            total - kept,
                            *timing(values),
                            sum(x >= 100000 for x in values),
                            *finish,
                        )
                    )
    write(
        root / "copies.csv",
        "mode tree case query n output staged kept remaining median_us p95_us p99_us misses finish_us finish_p95_us finish_p99_us",
        out,
    )


if __name__ == "__main__":
    dest = Path(sys.argv[1])
    if len(sys.argv) == 4:
        assert sys.argv[3] in ("warm", "idle")
        run(dest, Path(sys.argv[2]), sys.argv[3] == "idle")
    else:
        assert len(sys.argv) == 2
    summarize(dest)
