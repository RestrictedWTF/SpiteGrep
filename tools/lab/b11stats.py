import csv
import hashlib
import io
import math
import os
import random
import statistics
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

import b10
from b10stats import KEYS, SIZES
from host import affinity

base = Path("target/b11")
fixtures = Path("docs/research/b10/fixtures.csv")
programs = {
    "B10": base / "spitegrep.exe",
    "B11": Path("target/release/spitegrep.exe"),
    "launcher": Path("target/release/launch.exe"),
}


def plan(colocated):
    jobs = []
    for tree in SIZES:
        for case in ("hot", "mixed", "resize", "cold", "churn"):
            cold = case in ("cold", "churn")
            for arm in ["B10", "B11", "indexed", "trigram"] if cold else ["B10", "B11"]:
                jobs.append((tree, case, arm, 96 if cold else 360))
    for seed, order in [(1101, jobs), (1102, jobs[::-1])]:
        for job in order:
            if not colocated or (
                job[1] in ("hot", "mixed", "resize") and job[2] == "B11"
            ):
                yield *job, seed


def samples(root, name):
    with (root / f"{name}.csv").open() as f:
        yield from csv.DictReader(f)


def run(colocated=False):
    b10.verify()
    if (b10.ROOT / "fixtures.csv").read_text() != fixtures.read_text():
        raise ValueError("prepare B10 fixtures")
    digests = {r["program"]: r["sha256"] for r in samples(base, "programs")}
    for arm, path in programs.items():
        if hashlib.sha256(path.read_bytes()).hexdigest() != digests[arm]:
            raise ValueError(path)
    with (base / ("colocated.csv" if colocated else "samples.csv")).open(
        "w", newline=""
    ) as f:
        w = csv.DictWriter(f, [*KEYS, "load_ns"], lineterminator="\n")
        w.writeheader()
        for tree, case, arm, n, seed in plan(colocated):
            mode = "shared" if arm in ("B10", "B11") else arm
            cmd = [
                programs["launcher"],
                "8" if colocated else "8,10,12,14",
                str(n),
                str(seed),
                "delivery",
                programs.get(arm, programs["B11"]),
                tree,
                mode,
                case,
            ]
            p = subprocess.run(
                cmd,
                check=False,
                capture_output=True,
                text=True,
                env=dict(os.environ, SPITE_REPORT_LOAD="1"),
            )
            if p.returncode:
                raise ValueError((cmd, p.stderr))
            load = int(p.stderr)
            rows = list(csv.DictReader(io.StringIO(p.stdout)))
            for r in rows:
                if r["arm"] != mode:
                    raise ValueError(r)
                w.writerow(dict(r, arm=arm, load_ns=load))
            f.flush()
            v = sorted(int(r["ready_ns"]) for r in rows[12:])
            print(
                seed,
                tree,
                case,
                arm,
                statistics.median(v) / 1000,
                v[math.ceil(0.95 * n) - 1] / 1000,
                flush=True,
            )
    b10.verify()


def pct(v, q=0.95):
    return sorted(v)[math.ceil(len(v) * q) - 1]


def fresh(root):
    groups = defaultdict(dict)
    cases = ["log_count_1t", "log_regex_1t", "tree_count_1t", "tree_count_mt"]
    rows = iter(samples(root, "fresh"))
    for suite, order in enumerate([cases, cases[::-1]]):
        for name in order:
            for i in range(-3, 18 if name.startswith("tree") else 48):
                arms = ["bgrep", "B10", "B11"]
                j = i // 2 % 3
                arms = arms[j:] + arms[:j]
                if (i % 2) ^ suite:
                    arms.reverse()
                for slot, arm in enumerate(arms):
                    r = next(rows)
                    if (
                        r["name"],
                        r["arm"],
                        int(r["suite"]),
                        int(r["round"]),
                        int(r["slot"]),
                    ) != (name, arm, suite, i, slot) or int(r["ns"]) <= 0:
                        raise ValueError(r)
                    if i >= 0:
                        for label in [str(suite), "all"]:
                            groups[name, label, arm][suite, i] = int(r["ns"]) / 1e6
    if next(rows, None):
        raise ValueError("extra fresh samples")
    with (root / "process.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            [
                "case",
                "suite",
                "arm",
                "n",
                "median_ms",
                "p95_ms",
                "ratio_vs_bgrep",
                "paired_bgrep_minus_arm_ms",
                "low95",
                "high95",
                "wins",
            ]
        )
        rng = random.Random(1100)
        for (case, suite, arm), data in groups.items():
            bg = groups[case, suite, "bgrep"]
            v = list(data.values())
            m = statistics.median(v)
            delta = [bg[i] - t for i, t in data.items()]
            ci = [statistics.median(rng.choices(delta, k=len(v))) for _ in range(5000)]
            w.writerow(
                [
                    case,
                    suite,
                    arm,
                    len(v),
                    *[
                        round(t, 5)
                        for t in (
                            m,
                            pct(v),
                            statistics.median(bg.values()) / m,
                            statistics.median(delta),
                            pct(ci, 0.025),
                            pct(ci, 0.975),
                        )
                    ],
                    sum(t > 0 for t in delta),
                ]
            )


def service(root, colocated=False):
    with fixtures.open() as f:
        oracle = {
            (r["tree"], int(r["query"]), int(r["mask"])): r for r in csv.DictReader(f)
        }
    groups = defaultdict(list)
    seq = {}
    rows = iter(samples(root, "colocated" if colocated else "samples"))
    for tree, case, arm, n, seed in plan(colocated):
        mask = 0
        init = None
        for i in range(-12, n):
            r = next(rows)
            q, bits = int(r["query"]), int(r["edit"])
            if i % 12 == 0:
                block = Counter()
            block[q, bits] += 1
            if i % 12 == 11:
                if case in ("cold", "churn"):
                    if sorted(j for j, b in block.elements()) != list(range(12)):
                        raise ValueError(r)
                else:
                    edits = [1] * 4 if case == "hot" else [1, 2, 4, 8]
                    if block != Counter((j, b) for j in range(3) for b in edits):
                        raise ValueError(r)
            key = tree, case, seed, i
            if seq.setdefault(key, (q, bits)) != (q, bits):
                raise ValueError(r)
            if (case == "cold" and bits) or (
                case != "cold" and bits not in (1, 2, 4, 8)
            ):
                raise ValueError(r)
            size = sum(s for j, s in enumerate(SIZES[tree]) if bits & (1 << j))
            old = oracle[tree, q, mask]
            mask ^= bits
            if case == "resize" and mask & bits:
                size += bits.bit_length()
            ref = oracle[tree, q, mask]
            if (tree, case, arm, seed, i, mask, size, ref["matches"], ref["bytes"]) != (
                r["tree"],
                r["case"],
                r["arm"],
                int(r["seed"]),
                int(r["round"]),
                int(r["mask"]),
                int(r["input_bytes"]),
                r["matches"],
                r["bytes"],
            ):
                raise ValueError(r)
            vals = tuple(
                int(r[k])
                for k in [
                    "ready_ns",
                    "owned_ns",
                    "repeat_ns",
                    "write_ns",
                    "load_ns",
                    "setup_ns",
                ]
            )
            if not init:
                init = vals[-2:]
            if (
                init != vals[-2:]
                or min(vals) < 0
                or vals[0] > vals[1]
                or min(vals[:3]) <= 0
            ):
                raise ValueError(r)
            if i >= 0:
                groups[tree, case, arm].append(vals)
                groups["all", case, arm].append(vals)
                if old["sha256"] != ref["sha256"]:
                    groups["changed", case, arm].append(vals)
    if next(rows, None):
        raise ValueError("extra service samples")
    with (root / ("control.csv" if colocated else "summary.csv")).open(
        "w", newline=""
    ) as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(
            [
                "tree",
                "case",
                "arm",
                "n",
                "ready_us",
                "p95_us",
                "p99_us",
                "owned_us",
                "repeat_us",
                "load_ms",
                "setup_us",
                "below_100us",
            ]
        )
        for key, rows in sorted(groups.items()):
            ready, owned, repeat, _write, load, setup = zip(*rows)
            med = statistics.median
            w.writerow(
                [
                    *key,
                    len(rows),
                    *[
                        round(t / 1000, 3)
                        for t in (
                            med(ready),
                            pct(ready),
                            pct(ready, 0.99),
                            med(owned),
                            med(repeat),
                            med(load) / 1000,
                            med(setup),
                        )
                    ],
                    sum(t < 100000 for t in ready),
                ]
            )


if __name__ == "__main__":
    if sys.argv[1] == "run":
        run()
        root = base
    elif sys.argv[1] == "colocated":
        with affinity(8):
            run(True)
        root = base
    else:
        root = Path(sys.argv[1])
    fresh(root)
    service(root)
    if (root / "colocated.csv").exists():
        service(root, True)
