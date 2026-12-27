import sys
from collections import defaultdict
from itertools import permutations
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read
from b32 import CASES, TREES, timing
from b32buffers import rotate
from b32cycles import validate
from b32pair import ARMS, FIELDS
from b32pair import report as check_pair
from b32trace import join

POLICIES = ("stream", "stage", "finish", "both")
CLOCKS = ("staging", "overrun", "finish", "full", "transaction")
VOLUMES = (
    "bytes",
    "staged",
    "kept",
    "replaced",
    "remaining",
    "stage_vector",
    "finish_vector",
)


def samples(path, tree, offset, *, pause_ms=None):
    assert all(r["arm"] == "prime" for r in read(path / f"{tree}.client.csv"))
    for case, r in join(path, tree, pause_ms=pause_ms):
        validate(r)
        n = r["serial"] - 1
        assert r["policy"] == (n + (n >> 2) + offset) % 4
        r.update(
            staging=r["stage_end"] - r["sent"],
            replaced=r["staged"] - r["kept"],
            remaining=r["bytes"] - r["kept"],
        )
        for key, limit in (("stage_vector", "staged"), ("finish_vector", "remaining")):
            assert r[key] % 256 == 0 and 0 <= r[key] <= r[limit]
        yield case, r


def report(root):
    cpus = {int(r["cpu"]): int(r["efficiency"]) for r in read(root / "cpus.csv")}
    assert len(read(root / "programs.csv")) == 2
    groups = defaultdict(list)
    pairs = defaultdict(list)
    for mode in ("warm", "idle"):
        matches = defaultdict(dict)
        n = 216 if mode == "idle" else 720
        for offset in range(4):
            path = root / f"{mode}{offset}trace"
            for tree in TREES:
                rows = list(samples(path, tree, offset))
                assert len(rows) == n
                for case, r in rows:
                    policy = r["policy"]
                    r["cpu_class"] = cpus[r["client_end"]]
                    match = matches[tree, case, r["seed"], r["round"]]
                    assert policy not in match
                    match[policy] = r
                    for t, c in (("all", "all"), (tree, case)):
                        for q in ("all", r["query"]):
                            groups[mode, POLICIES[policy], t, c, q].append(r)
        assert len(matches) == 3 * n
        for row in matches.values():
            assert set(row) == set(range(4))
            assert (
                len({tuple(r[k] for k in FIELDS if k != "case") for r in row.values()})
                == 1
            )
            for a, b in ((0, 1), (0, 2), (0, 3), (1, 3), (2, 3)):
                left, right = row[a], row[b]
                for group in ("all", "same_class"):
                    if (
                        group == "same_class"
                        and left["cpu_class"] != right["cpu_class"]
                    ):
                        continue
                    for q in ("all", left["query"]):
                        pairs[mode, POLICIES[a], POLICIES[b], group, q].append(
                            (left, right)
                        )
        for name in POLICIES:
            for tree in TREES:
                for case in CASES:
                    for query in range(3):
                        assert len(groups[mode, name, tree, case, query]) == n // 9

    out = []
    for key, rows in groups.items():
        out.append(
            (
                *key,
                len(rows),
                sum(r["full"] >= 100000 for r in rows),
                sum(r["stage_vector"] > 0 for r in rows),
                sum(r["finish_vector"] > 0 for r in rows),
                *(sum(r[k] for r in rows) for k in VOLUMES),
                *(v for k in CLOCKS for v in timing(r[k] for r in rows)),
            )
        )
    write(
        root / "stores.csv",
        "mode policy tree case query n misses stage_calls finish_calls "
        + " ".join(VOLUMES)
        + " "
        + " ".join(f"{k}_{p}_us" for k in CLOCKS for p in ("median", "p95", "p99")),
        out,
    )
    out = []
    for key, rows in pairs.items():
        for k in CLOCKS:
            diffs = [b[k] - a[k] for a, b in rows]
            out.append(
                (
                    *key,
                    k,
                    len(rows),
                    sum(d < 0 for d in diffs),
                    sum(d == 0 for d in diffs),
                    median(diffs) / 1000,
                )
            )
    write(
        root / "paired.csv",
        "mode control candidate group query clock n faster equal median_change_us",
        out,
    )


def release(root):
    tree_order = list(permutations(TREES))
    totals = []
    passes = []
    for mode, count in (("warm", 6), ("idle", 1)):
        path = root / mode
        check_pair(path)
        assert (path / "schedule.csv").is_file()
        programs = read(path / "programs.csv")
        if mode == "warm":
            reference = programs
        assert reference == programs
        for arm in ARMS:
            pooled = defaultdict(list)
            for i in range(count):
                run = path / f"{mode}{arm}{i + 1}"
                for tree in TREES:
                    rows = [
                        r
                        for r in read(run / f"{tree}-prime.csv")
                        if int(r["round"]) >= 0
                    ]
                    assert len(rows) == 720
                    for query in ("all", "0", "1", "2"):
                        selected = [r for r in rows if query in ("all", r["query"])]
                        pooled[query].extend(selected)
                        full = [int(r["full_ns"]) for r in selected]
                        first = (i + tree_order[i].index(tree)) % 2
                        passes.append(
                            (
                                mode,
                                i + 1,
                                tree,
                                arm,
                                1 + int(arm != ARMS[first]),
                                query,
                                len(full),
                                sum(t >= 100000 for t in full),
                                *timing(full),
                            )
                        )
            for q, rows in pooled.items():
                output, staged, kept = (
                    sum(int(r[k]) for r in rows) for k in ("bytes", "staged", "kept")
                )
                if q == "2":
                    assert staged == kept == 0
                totals.append(
                    (
                        mode,
                        arm,
                        q,
                        len(rows),
                        output,
                        staged,
                        kept,
                        staged - kept,
                        output - kept,
                        output + staged - kept,
                    )
                )
    write(
        root / "passes.csv",
        "mode pass tree arm position query n misses median_us p95_us p99_us",
        passes,
    )
    write(
        root / "volumes.csv",
        "mode arm query n output staged kept replaced remaining writes",
        totals,
    )


if __name__ == "__main__":
    assert len(sys.argv) in (2, 3)
    root = Path(sys.argv[1])
    if len(sys.argv) == 3:
        rotate(root, Path(sys.argv[2]).resolve(), "SPITE_STORE_PASS", samples)
    if (root / "warm/schedule.csv").is_file():
        release(root)
    else:
        report(root)
