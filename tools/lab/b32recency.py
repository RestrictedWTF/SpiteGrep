import os
import subprocess
import sys
from collections import defaultdict
from itertools import pairwise
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read
from b32 import CASES, TREES, timing
from b32buffers import rotate
from b32cycles import validate
from b32pair import FIELDS
from b32prepare import programs
from b32stores import POLICIES, samples
from b32trace import join

GAPS = (2, 8, 32, 64)
MIXED = (0, 2, 0, 8, 0, 32, 0, 64, 0, 250, 0, 0)


def previous(path, tree):
    rows = read(path / f"{tree}.client.csv")
    return {int(y["serial"]): x for x, y in pairwise(rows)}


def attach(row, prior):
    assert row["serial"] == int(prior["serial"]) + 1
    assert row["round"] == int(prior["round"]) + 1
    row["previous"] = int(prior["query"])
    row["gap"] = row["sent"] - int(prior["sent"])
    assert row["gap"] >= row["idle_ns"]


def sweep(root, endpoints):
    out = []
    paired = []
    for pause in (0, *GAPS, 250):
        base = root if pause in GAPS else endpoints
        mode = {0: "warm", 250: "idle"}.get(pause, f"ms{pause}_")
        matches = defaultdict(dict)
        groups = defaultdict(list)
        for offset in range(4):
            path = base / f"{mode}{offset}trace"
            for tree in TREES:
                prev = previous(path, tree)
                rows = list(samples(path, tree, offset, pause_ms=pause or None))
                assert len(rows) == (216 if pause else 720)
                for case, r in rows:
                    attach(r, prev[r["serial"]])
                    sample = matches[tree, case, r["seed"], r["round"]]
                    policy = r["policy"]
                    assert policy not in sample
                    sample[policy] = r
                    for q, p in (
                        ("all", "all"),
                        (r["query"], "all"),
                        (r["query"], r["previous"]),
                    ):
                        groups[policy, q, p].append(r)
        assert len(matches) == (648 if pause else 2160)
        for sample in matches.values():
            assert set(sample) == set(range(4))
            assert (
                len(
                    {
                        tuple(r[k] for k in (*FIELDS, "previous") if k != "case")
                        for r in sample.values()
                    }
                )
                == 1
            )
        for (policy, q, p), rows in groups.items():
            out.append(
                (
                    pause,
                    POLICIES[policy],
                    q,
                    p,
                    len(rows),
                    sum(r["gap"] < 600000 for r in rows),
                    sum(r["full"] >= 100000 for r in rows),
                    *(
                        v
                        for k in ("gap", "staging", "finish", "full", "transaction")
                        for v in timing(r[k] for r in rows)
                    ),
                )
            )
            if policy:
                continue
            left, right = rows, groups[1, q, p]
            assert len(left) == len(right)
            pairs = [
                (s[0], s[1])
                for s in matches.values()
                if q in ("all", s[0]["query"]) and p in ("all", s[0]["previous"])
            ]
            assert len(pairs) == len(left)
            for k in ("staging", "finish", "full"):
                changes = [b[k] - a[k] for a, b in pairs]
                paired.append(
                    (
                        pause,
                        q,
                        p,
                        k,
                        len(changes),
                        sum(x < 0 for x in changes),
                        sum(x == 0 for x in changes),
                        median(changes) / 1000,
                    )
                )
    header = " ".join(
        f"{k}_{p}_us"
        for k in ("gap", "staging", "finish", "full", "transaction")
        for p in ("median", "p95", "p99")
    )
    write(
        root / "intervals.csv",
        "pause_ms policy query previous n recent misses " + header,
        out,
    )
    write(
        root / "pairs.csv",
        "pause_ms query previous clock n faster equal median_change_us",
        paired,
    )


def collect(root, release):
    root.mkdir(parents=True)
    programs(root, release)
    for tree in TREES:
        env = dict(
            os.environ,
            SPITE_CATALOG_TIMELINE=str((root / f"{tree}.host.csv").resolve()),
        )
        with (root / f"{tree}.client.csv").open("xb") as f:
            subprocess.run(
                [release / "examples/edits.exe", tree, "prime", "mixed", "36"],
                check=True,
                env=env,
                stdout=f,
                timeout=80,
            )
        print(tree, flush=True)


def coverage(root):
    groups = defaultdict(list)
    for tree in TREES:
        prev = previous(root, tree)
        rows = list(join(root, tree, pause_ms="mixed"))
        assert len(rows) == 216
        for case, r in rows:
            validate(r)
            prior = prev[r["serial"]]
            attach(r, prior)
            r["staging"] = r["stage_end"] - r["sent"]
            ms = r["requested_ms"]
            assert ms == MIXED[r["round"] % len(MIXED)]
            assert r["cached"] in (0, 1)
            if r["cached"]:
                assert r["sent"] - int(prior["stage_end"]) < 600000
            groups["all", "all", ms].append(r)
            groups[tree, case, ms].append(r)
    out = []
    for (tree, case, ms), rows in sorted(groups.items()):
        assert len(rows) == (9 if tree == "all" else 1) * 6 * MIXED.count(ms)
        out.append(
            (
                tree,
                case,
                ms,
                len(rows),
                sum(r["cached"] for r in rows),
                sum(r["cached"] and r["query"] != r["previous"] for r in rows),
                sum(r["full"] >= 100000 for r in rows),
                *timing(r["gap"] for r in rows),
                *timing(r["full"] for r in rows),
            )
        )
    assert len(groups) == (1 + len(TREES) * len(CASES)) * len(set(MIXED))
    write(
        root / "coverage.csv",
        "tree case pause_ms n cached changed_query_cached misses gap_median_us gap_p95_us gap_p99_us full_median_us full_p95_us full_p99_us",
        out,
    )


if __name__ == "__main__":
    dest = Path(sys.argv[1])
    if dest.name == "gaps":
        if len(sys.argv) == 4:
            rotate(
                dest,
                Path(sys.argv[3]).resolve(),
                "SPITE_STORE_PASS",
                samples,
                pauses=GAPS,
            )
        sweep(dest, Path(sys.argv[2]))
    else:
        assert dest.name == "mixed"
        if len(sys.argv) == 3:
            collect(dest, Path(sys.argv[2]).resolve())
        coverage(dest)
