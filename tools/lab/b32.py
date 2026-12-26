import itertools
import math
import re
import subprocess
import sys
import time
from collections import defaultdict
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read

TREES = ("python", "cpython", "blood")
CASES = ("hot", "mixed", "resize")


def timing(samples):
    s = sorted(int(v) / 1000 for v in samples)
    return (
        round(median(s), 4),
        s[math.ceil(len(s) * 0.95) - 1],
        s[math.ceil(len(s) * 0.99) - 1],
    )


def startup(root):
    rows = []
    for tree in TREES:
        data = read(root / tree / "start.csv")
        assert len(data) == 16
        assert (
            len(
                {
                    tuple(
                        r[k] for k in ("terms", "hits", "bytes", "archive", "sidecar")
                    )
                    for r in data
                }
            )
            == 1
        )
        for i, s in enumerate(data):
            assert int(s["round"]) == i // 2
            assert s["arm"] == ("mapped" if (i + i // 2) % 2 == 0 else "rebuilt")
            assert sum(
                int(s[c]) for c in ("source_ns", "attach_ns", "first_ns")
            ) == int(s["total_ns"])
        for arm in ("rebuilt", "mapped"):
            group = [r for r in data if r["arm"] == arm]
            row = group[0]
            rows.append(
                (
                    tree,
                    arm,
                    *[
                        row[k]
                        for k in (
                            "terms",
                            "hits",
                            "bytes",
                            "heap",
                            "archive",
                            "sidecar",
                        )
                    ],
                    *(
                        median(int(r[k]) for r in group) / 1e6
                        for k in ("source_ns", "attach_ns", "first_ns", "total_ns")
                    ),
                )
            )
    write(
        root / "restart.csv",
        "tree arm terms hits bytes heap archive sidecar source_ms attach_ms first_ms total_ms",
        rows,
    )


def edits(root):
    reference = read(Path("docs/research/b21/burst/edits.csv"))
    expected = {}
    groups = defaultdict(list)
    trials = defaultdict(set)
    for path in sorted(root.glob("*/*-*.csv")):
        if not any(path.name.startswith(t + "-") for t in TREES):
            continue
        values = read(path)
        tree, arm = path.stem.split("-")
        assert tree in TREES and arm in (
            "tracked",
            "retained",
            "direct",
            "pipe",
            "shared",
            "adaptive",
            "overlap",
            "window",
            "signal",
            "prime",
            "strict",
            "stream",
        )
        limit = max(int(r["round"]) for r in values) + 1
        assert limit in (36, 120)
        sessions = [
            r for r in reference if r["tree"] == tree and int(r["round"]) < limit
        ]
        idle = path.parent.name.startswith("idle")
        trial = path.parent.name
        series = re.sub(r"\d+$", "", trial)
        trials[series, arm, tree].add(trial)
        for row, b in zip(values, sessions, strict=True):
            assert row["arm"] == arm
            for k in ("tree", "case", "seed", "round", "query", "edit", "mask"):
                assert row[k] == b[k]
            assert int(row["input"]) == int(b["input_bytes"])
            assert int(row["hits"]) == int(b["matches"])
            assert (int(row["idle_ns"]) >= 249000000) == idle
            if arm in (
                "pipe",
                "shared",
                "adaptive",
                "overlap",
                "window",
                "signal",
                "prime",
                "strict",
            ):
                assert not row["watch_ns"] and int(row["full_ns"]) > 0
            else:
                assert 0 < int(row["watch_ns"]) <= int(row["full_ns"])
            if arm in (
                "shared",
                "adaptive",
                "overlap",
                "window",
                "signal",
                "prime",
                "strict",
            ):
                assert int(row["payload"]) >= 16
                assert (
                    0 <= int(row["kept"]) <= min(int(row["bytes"]), int(row["staged"]))
                )
            if "write_close_ns" in row or "transaction_ns" in row:
                saved = int(row["write_close_ns"])
                assert saved > 0 and saved + int(row["full_ns"]) == int(
                    row["transaction_ns"]
                )
            key = tree, row["query"], row["mask"]
            dimensions = row["hits"], row["bytes"]
            assert expected.setdefault(key, dimensions) == dimensions
            if int(row["round"]) >= 0:
                groups[series, tree, arm, row["case"]].append(row)
    totals = []
    phases = []
    traffic = []
    clocks = []
    for (series, arm, tree), runs in sorted(trials.items()):
        assert all(trials.get((series, arm, t)) == runs for t in TREES)
        for case in CASES:
            group = groups[series, tree, arm, case]
            limit = max(int(r["round"]) for r in group) + 1
            assert len(group) == limit * 2 * len(runs)
            for query in ["all", "0", "1", "2"]:
                data = [r for r in group if query in ("all", r["query"])]
                assert len(data) == len(group) // (1 if query == "all" else 3)
                watch = [""] * 3
                after = [""] * 3
                if arm not in (
                    "pipe",
                    "shared",
                    "adaptive",
                    "overlap",
                    "window",
                    "signal",
                    "prime",
                    "strict",
                ):
                    watch = timing(r["watch_ns"] for r in data)
                    after = timing(int(r["full_ns"]) - int(r["watch_ns"]) for r in data)
                if arm in (
                    "shared",
                    "adaptive",
                    "overlap",
                    "window",
                    "signal",
                    "prime",
                    "strict",
                ):
                    traffic.append(
                        (
                            series,
                            arm,
                            tree,
                            case,
                            query,
                            len(data),
                            *(
                                sum(int(r[col]) for r in data)
                                for col in ("bytes", "payload", "staged", "kept")
                            ),
                        )
                    )
                if any("write_close_ns" in r for r in data):
                    for field in ("write_close_ns", "full_ns", "transaction_ns"):
                        values = [int(r[field]) for r in data]
                        clocks.append(
                            (
                                series,
                                tree,
                                arm,
                                case,
                                query,
                                field.removesuffix("_ns"),
                                len(values),
                                *timing(values),
                                sum(v >= 100000 for v in values),
                                max(values) / 1000,
                            )
                        )
                if "save_ns" in data[0]:
                    assert arm in ("retained", "stream")
                    for row in data:
                        assert int(row["read_ns"]) > 0 and int(row["save_ns"]) > 0
                        row["delta_ns"] = (
                            int(row["watch_ns"])
                            - int(row["drain_ns"])
                            - int(row["read_ns"])
                        )
                        row["update_ns"] = (
                            int(row["full_ns"])
                            - int(row["watch_ns"])
                            - int(row["copy_ns"])
                        )
                        row["overhead_ns"] = int(row["read_ns"]) - int(
                            row["transfer_ns"]
                        )
                        assert (
                            min(row["delta_ns"], row["update_ns"], row["overhead_ns"])
                            >= 0
                        )
                    for phase in (
                        "save",
                        "drain",
                        "read",
                        "transfer",
                        "overhead",
                        "delta",
                        "update",
                        "copy",
                        "full",
                    ):
                        phased = [int(r[phase + "_ns"]) for r in data]
                        phases.append(
                            (
                                series,
                                tree,
                                arm,
                                case,
                                query,
                                phase,
                                len(phased),
                                *timing(phased),
                                sum(v >= 100000 for v in phased),
                            )
                        )
                totals.append(
                    (
                        series,
                        tree,
                        arm,
                        case,
                        query,
                        len(data),
                        *watch,
                        *after,
                        *timing(r["full_ns"] for r in data),
                        sum(int(r["full_ns"]) >= 100000 for r in data),
                        max(int(r["full_ns"]) for r in data) / 1000,
                    )
                )
    assert totals
    if clocks:
        assert len(clocks) == 3 * len(totals)
        write(
            root / "clocks.csv",
            "trial tree arm case query clock n median_us p95_us p99_us misses max_us",
            clocks,
        )
    if traffic:
        write(
            root / "traffic.csv",
            "trial arm tree case query n output payload staged kept",
            traffic,
        )
    if phases:
        write(
            root / "phases.csv",
            "trial tree arm case query phase n median_us p95_us p99_us misses",
            phases,
        )
    write(
        root / "edits.csv",
        "trial tree arm case query n watch_us watch_p95_us watch_p99_us render_us render_p95_us render_p99_us median_us p95_us p99_us misses max_us",
        totals,
    )


def launches(root, exe):
    from b31 import answers

    data = []
    for tree in TREES[1:]:
        _, _, frame, hits, expected = answers(tree)[-1]
        a = root / tree / "index.sgx"
        b = root / tree / "index.sgp"
        commands = {
            "rebuilt": ["snapshot-session", a, "words"],
            "mapped": ["mapped-session", a, b],
            "watched": ["watch-session", a, b, root / tree / "src"],
        }
        for turn, order in enumerate(itertools.permutations(commands)):
            for slot, arm in enumerate(order):
                start = time.perf_counter_ns()
                with subprocess.Popen(
                    [exe, *commands[arm]], stdin=subprocess.PIPE, stdout=subprocess.PIPE
                ) as child:
                    assert child.stdout.readline() == b"ready\n"
                    ready = time.perf_counter_ns()
                    child.stdin.write(frame)
                    child.stdin.flush()
                    n, size = map(int, child.stdout.readline().split())
                    buf = child.stdout.read(size)
                    end = time.perf_counter_ns()
                    assert (n, size, buf) == (hits, len(expected), expected)
                    child.stdin.write(b"quit\n")
                    child.stdin.close()
                    assert child.wait(timeout=10) == 0
                data.append(
                    (
                        tree,
                        turn,
                        slot,
                        arm,
                        n,
                        size,
                        ready - start,
                        end - ready,
                        end - start,
                    )
                )
    write(
        root / "open.csv",
        "tree turn slot arm hits bytes ready_ns reply_ns total_ns",
        data,
    )


def host(root):
    data = read(root / "open.csv")
    rows = []
    assert len(data) == 36
    arms = ("rebuilt", "mapped", "watched")
    for tree in TREES[1:]:
        expected = read(root / tree / "start.csv")[0]
        docs = [s for s in data if s["tree"] == tree]
        for turn, order in enumerate(itertools.permutations(arms)):
            for slot, arm in enumerate(order):
                s = docs[3 * turn + slot]
                assert (int(s["turn"]), int(s["slot"]), s["arm"]) == (turn, slot, arm)
                assert all(s[k] == expected[k] for k in ("hits", "bytes"))
                assert int(s["total_ns"]) == int(s["ready_ns"]) + int(s["reply_ns"])
        for arm in arms:
            group = [s for s in docs if s["arm"] == arm]
            rows.append(
                (
                    tree,
                    arm,
                    *(
                        median(int(s[k]) for s in group) / 1e6
                        for k in ("ready_ns", "reply_ns", "total_ns")
                    ),
                )
            )
    write(root / "host.csv", "tree arm ready_ms reply_ms total_ms", rows)


def check_patterns(root):
    for tree in TREES[1:]:
        base = Path("docs/research/b31") / tree
        now = root / "mapped" / tree
        assert (
            read(base / "build.csv")[0]["query_digest"]
            == read(now / "build.csv")[0]["query_digest"]
        )
        raw = read(now / "times.csv")
        assert len(raw) == 11376
        for a, b in zip(read(base / "times.csv"), raw, strict=True):
            assert int(a.pop("ns")) >= 0 and int(b.pop("ns")) >= 0
            assert a == b


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    if len(sys.argv) == 3:
        launches(folder, Path(sys.argv[2]))
    host(folder)
    check_patterns(folder)
    startup(folder)
    edits(folder)
