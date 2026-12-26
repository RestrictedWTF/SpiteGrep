import subprocess
import sys
from collections import defaultdict
from pathlib import Path

from b23 import write
from b29 import read
from b32 import TREES, timing
from b32prepare import programs

ARMS = ("prime", "duet")


def capture(root, release, pause, limit):
    root.mkdir(parents=True)
    programs(root, release)
    for i, tree in enumerate(TREES):
        for arm in ARMS[:: 1 - 2 * (i % 2)]:
            with (root / f"{tree}-{arm}.csv").open("xb") as out:
                subprocess.run(
                    [release / "examples/edits.exe", tree, arm, str(pause), str(limit)],
                    stdout=out,
                    check=True,
                    timeout=300,
                )


def summarize(root):
    reference = read(Path("docs/research/b21/burst/edits.csv"))
    groups = defaultdict(list)
    for tree in TREES:
        arms = [read(root / f"{tree}-{arm}.csv") for arm in ARMS]
        rounds = max(int(r["round"]) for r in arms[0]) + 1
        assert rounds in (36, 120)
        schedule = [
            r for r in reference if r["tree"] == tree and int(r["round"]) < rounds
        ]
        for ref, left, right in zip(schedule, *arms, strict=True):
            assert left["bytes"] == right["bytes"]
            for arm, row in zip(ARMS, (left, right), strict=True):
                assert row["arm"] == arm and row["tree"] == tree
                assert all(
                    ref[k] == row[k]
                    for k in ("case", "query", "round", "seed", "edit", "mask")
                )
                assert (
                    row["input"] == ref["input_bytes"] and row["hits"] == ref["matches"]
                )
                assert (int(row["idle_ns"]) >= 249000000) == root.name.startswith(
                    "idle"
                )
                assert int(row["payload"]) >= 16 and 0 <= int(row["kept"]) <= min(
                    int(row["bytes"]), int(row["staged"])
                )
                first = int(row["available_ns"])
                end = int(row["full_ns"])
                save = int(row["write_close_ns"])
                assert (
                    0 < first <= end
                    and 0 < save
                    and save + end == int(row["transaction_ns"])
                )
                assert row["secondary"] in ("0", "1")
                if arm == "prime":
                    assert first == end and row["secondary"] == "0"
                if int(row["round"]) < 0:
                    continue
                for name, case in ((tree, row["case"]), (tree, "all"), ("all", "all")):
                    for q in ("all", row["query"]):
                        for metric, value in (
                            ("first", first),
                            ("complete", end),
                            ("retire", end - first),
                            ("save", save),
                            ("save_first", save + first),
                            ("transaction", save + end),
                        ):
                            groups[arm, name, case, q, metric].append(
                                (value, int(row["secondary"]))
                            )
    out = []
    for key, items in sorted(groups.items()):
        arm, tree, case, q, metric = key
        expected = (
            2 * rounds * (3 if case == "all" else 1) * (3 if tree == "all" else 1)
        )
        assert len(items) == expected // (1 if q == "all" else 3)
        values, wins = zip(*items, strict=True)
        out.append(
            (
                *key,
                len(values),
                sum(wins),
                *timing(values),
                sum(v >= 100000 for v in values),
                max(values) / 1000,
            )
        )
    write(
        root / "times.csv",
        "arm tree case query clock n secondary median_us p95_us p99_us misses max_us",
        out,
    )


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    if len(sys.argv) == 5:
        capture(folder, Path(sys.argv[2]).resolve(), int(sys.argv[3]), int(sys.argv[4]))
    else:
        assert len(sys.argv) == 2
    summarize(folder)
