import csv
import math
import random
import sys
from collections import Counter, defaultdict
from pathlib import Path
from statistics import mean, median

from b10stats import SIZES
from b12 import schedule
from b12service import PHASES, ROUNDS, plan


def rows(root, name):
    with (root / (name + ".csv")).open() as f:
        yield from csv.DictReader(f)


def pct(values, p=0.95):
    return sorted(values)[math.ceil(len(values) * p) - 1]


def write(root, name, header, records):
    with (root / (name + ".csv")).open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(header.split())
        for record in records:
            writer.writerow(round(v, 5) if isinstance(v, float) else v for v in record)


def process(root):
    data = iter(rows(root, "fresh"))
    groups = defaultdict(list)
    for suite, case, i, order in schedule():
        for slot, arm in enumerate(order):
            row = next(data)
            if (suite, case, i, slot, arm) != (
                int(row["suite"]),
                row["case"],
                int(row["round"]),
                int(row["slot"]),
                row["arm"],
            ) or int(row["ns"]) <= 0:
                raise ValueError(row)
            if i >= 0:
                for key in [str(suite), "all"]:
                    groups[case, key, arm].append(int(row["ns"]) / 1e6)
    if next(data, None):
        raise ValueError("extra rows")
    table = []
    for (case, suite, arm), v in groups.items():
        sg = groups[case, suite, "B12"]
        table.append(
            [
                case,
                suite,
                arm,
                len(v),
                median(v),
                pct(v),
                pct(v, 0.99),
                median(v) / median(sg),
                pct(v) / pct(sg),
                sum(x < y for x, y in zip(sg, v, strict=True)),
            ]
        )
    write(
        root,
        "process",
        "case suite arm n median_ms p95_ms p99_ms median_ratio p95_ratio b12_wins",
        table,
    )
    intervals = []
    rng = random.Random(1212)
    for name in ("B11", "bgrep"):
        pairs = list(
            zip(
                groups["literal", "all", name],
                groups["literal", "all", "B12"],
                strict=True,
            )
        )

        def delta(v):
            left, right = zip(*v, strict=True)
            return median(left) - median(right), pct(left) - pct(right)

        obs = delta(pairs)
        trials = [delta(rng.choices(pairs, k=len(pairs))) for _ in range(5000)]
        for i, key in enumerate(["median", "p95"]):
            values = [p[i] for p in trials]
            intervals.append(
                [name, key, obs[i], pct(values, 0.025), pct(values, 0.975)]
            )
    write(root, "literal", "reference metric saving_ms low95 high95", intervals)


def service(root, schedule_service=plan, profiles=None, *, singles=(), rounds=ROUNDS):
    is_multi = profiles is not None
    if profiles is None:
        profiles = {"profile"}
    oracle = {
        (r["tree"], int(r["query"]), int(r["mask"])): r
        for r in rows(Path("docs/research/b10"), "fixtures")
    }
    data = iter(rows(root, "edits"))
    groups = defaultdict(list)
    schedules = {}
    for tree, case, arm, seed in schedule_service():
        mask = 0
        for i in range(-12, rounds):
            r = next(data)
            if (tree, case, arm, seed, i) != (
                r["tree"],
                r["case"],
                r["arm"],
                int(r["seed"]),
                int(r["round"]),
            ):
                raise ValueError(r)
            q, bits = int(r["query"]), int(r["edit"])
            if i % 12 == 0:
                block = Counter()
            block[q, bits] += 1
            edits = [1] * 4 if case == "hot" else [1, 2, 4, 8]
            if i % 12 == 11 and block != Counter(
                (k, b) for k in range(3) for b in edits
            ):
                raise ValueError(block)
            if schedules.setdefault((tree, case, seed, i), (q, bits)) != (q, bits):
                raise ValueError(r)
            before = oracle[tree, q, mask]
            mask ^= bits
            ref = oracle[tree, q, mask]
            size = SIZES[tree][bits.bit_length() - 1]
            if case == "resize" and mask & bits:
                size += bits.bit_length()
            if (mask, size, ref["bytes"], ref["matches"]) != (
                int(r["mask"]),
                int(r["input_bytes"]),
                r["bytes"],
                r["matches"],
            ):
                raise ValueError(r)
            ready = int(r["ready_ns"])
            repeat = int(r["repeat_ns"])
            if (
                ready < 1
                or ready > int(r["owned_ns"])
                or (repeat != 0 if arm in singles else repeat < 1)
            ):
                raise ValueError(r)
            if arm in profiles:
                phases = [int(r[k]) for k in PHASES]
                if min(phases) < 0 or sum(phases) != ready:
                    raise ValueError(r)
            elif any(r[k] for k in PHASES):
                raise ValueError(r)
            if i >= 0:
                for t in [
                    tree,
                    "all",
                    *(["changed"] if before["sha256"] != ref["sha256"] else []),
                ]:
                    groups[t, case, arm].append(r)
    if next(data, None):
        raise ValueError("extra edits")
    summary = []
    timing = []
    for key, v in sorted(groups.items()):
        ready = [int(r["ready_ns"]) / 1000 for r in v]
        owned = [int(r["owned_ns"]) / 1000 for r in v]
        repeat = [int(r["repeat_ns"]) / 1000 for r in v]
        summary.append(
            [
                *key,
                len(v),
                median(ready),
                pct(ready),
                pct(ready, 0.99),
                max(ready),
                median(owned),
                pct(owned),
                median(repeat),
                pct(repeat),
                sum(t < 100 for t in ready),
            ]
        )
        if key[2] in profiles:
            slow = sorted(v, key=lambda r: int(r["ready_ns"]))[
                -math.ceil(len(v) * 0.05) :
            ]
            for label, sample in [("all", v), ("slowest5", slow)]:
                timing.append(
                    [
                        *(key if is_multi else key[:2]),
                        label,
                        len(sample),
                        *[
                            mean(int(r[k]) for r in sample) / 1000
                            for k in [*PHASES, "ready_ns"]
                        ],
                    ]
                )
    write(
        root,
        "service",
        "tree case arm n median_us p95_us p99_us max_us owned_us owned_p95_us repeat_us repeat_p95_us below_100us",
        summary,
    )
    write(
        root,
        "phases",
        ("tree case arm sample n " if is_multi else "tree case sample n ")
        + " ".join(PHASES)
        + " total",
        timing,
    )


if __name__ == "__main__":
    root = Path(sys.argv[1])
    process(root)
    service(root)
