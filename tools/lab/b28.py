import csv
import hashlib
import math
import os
import random
import statistics
import subprocess
import sys
import time
from pathlib import Path

import b12
import b23

SAMPLES = {
    "literal": 200,
    "regex_null": 50,
    "tree_serial": 25,
    "tree_default": 50,
    "regex_pipe": 50,
    "compiler_pipe": 50,
    "fold": 40,
    "fold_absent": 40,
    "fold_long": 40,
    "glob": 40,
    "cpy_lines": 40,
    "short": 40,
}
PASSES = 4
ARMS = ["control", "pgo", "bgrep", "rg14", "rg16"]


def launch(exe, case, answer, verify):
    if case in b12.CASES:
        args, pipe, _ = b12.CASES[case]
        cwd = b12.ROOT
    else:
        cwd, args = b23.CASES[case]
        pipe = True
    capture = pipe or verify
    start = time.perf_counter_ns()
    p = subprocess.run(
        [exe, *args],
        cwd=cwd,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE if capture else subprocess.DEVNULL,
        stderr=subprocess.PIPE if verify or pipe else subprocess.DEVNULL,
        timeout=30,
        check=False,
    )
    duration = time.perf_counter_ns() - start
    if p.returncode != int(not answer) or p.stderr:
        raise ValueError((exe, case, p.returncode, p.stderr))
    if capture:
        data = p.stdout
        if isinstance(answer, list):
            data = sorted(data.removesuffix(b"\n").split(b"\n")) if data else []
        if data != answer:
            raise ValueError((exe, case, len(data), p.stdout[:120]))
    return duration


def run(out, programs, comparisons=None):
    os.environ["BGREP_NO_CACHE"] = "1"
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    out.mkdir(parents=True, exist_ok=True)
    answers = b23.reference([case for case in SAMPLES if case not in b12.CASES])
    answers.update(b12.prepare())
    b23.write(
        out / "programs.csv",
        "arm sha256 bytes",
        [
            (arm, hashlib.sha256(exe.read_bytes()).hexdigest(), exe.stat().st_size)
            for arm, exe in programs.items()
        ],
    )
    for case in SAMPLES:
        for exe in programs.values():
            launch(exe, case, answers[case], True)
    print("preflight passed", flush=True)
    rows = []
    for turn in range(PASSES):
        direction = 1 - 2 * (turn % 2)
        order = list(SAMPLES)
        if turn >= 2:
            order = order[6:] + order[:6]
        for case in order[::direction]:
            n = SAMPLES[case]
            values = {a: [] for a in ARMS}
            for i in range(-2, n):
                k = (turn + i // 2) % len(ARMS)
                for slot, arm in enumerate(
                    (ARMS[k:] + ARMS[:k])[:: direction * (1 - 2 * (i % 2))]
                ):
                    t = launch(programs[arm], case, answers[case], i < 0)
                    rows.append((case, arm, turn, i, slot, t))
                    if i >= 0:
                        values[arm].append(t)
            for exe in programs.values():
                launch(exe, case, answers[case], True)
            b23.write(out / "fresh.csv", "case arm pass round slot ns", rows)
            print(
                turn,
                case,
                *[round(statistics.median(values[a]) / 1e6, 3) for a in ARMS],
                flush=True,
            )
    report(out, comparisons)


def interval(groups, rng):
    samples = []
    for _ in range(2000):
        series = [v for g in groups for v in rng.choices(g, k=len(g))]
        samples.append(statistics.median(series) / 1e6)
    samples.sort()
    return samples[49], samples[1949]


def report(out, comparisons=None):
    groups = {}
    with (out / "fresh.csv").open() as f:
        for row in csv.DictReader(f):
            if int(row["round"]) < 0:
                continue
            g = groups.setdefault(
                (row["case"], row["arm"]), [[] for _ in range(PASSES)]
            )[int(row["pass"])]
            assert len(g) == int(row["round"])
            g.append(int(row["ns"]))
    rng = random.Random(280122)
    summary = []
    pairs = []
    for case, n in SAMPLES.items():
        for arm in ARMS:
            runs = groups[case, arm]
            assert all(len(g) == n for g in runs)
            values = sorted(v / 1e6 for g in runs for v in g)
            summary.append(
                (
                    case,
                    arm,
                    len(values),
                    statistics.median(values),
                    values[math.ceil(len(values) * 0.95) - 1],
                    *[statistics.median(g) / 1e6 for g in runs],
                )
            )
        for base, other in comparisons or (
            ("control", "pgo"),
            ("control", "bgrep"),
            ("pgo", "bgrep"),
        ):
            deltas = [
                [b - a for a, b in zip(x, y, strict=True)]
                for x, y in zip(groups[case, base], groups[case, other], strict=True)
            ]
            all_deltas = [d for turn in deltas for d in turn]
            pairs.append(
                (
                    case,
                    base,
                    other,
                    len(all_deltas),
                    sum(v > 0 for v in all_deltas),
                    statistics.median(all_deltas) / 1e6,
                    *interval(deltas, rng),
                )
            )
    b23.write(
        out / "summary.csv",
        "case arm n median_ms p95_ms pass0 pass1 pass2 pass3",
        summary,
    )
    b23.write(
        out / "pairs.csv",
        "case base other n base_wins median_saving_ms lo_ms hi_ms",
        pairs,
    )


if __name__ == "__main__":
    if len(sys.argv) == 2:
        report(Path(sys.argv[1]))
    else:
        folder, bg, rg14, rg16 = map(Path, sys.argv[1:])
        apps = [folder / "control.exe", folder / "pgo.exe", bg, rg14, rg16]
        run(
            folder / "validation",
            {a: p.resolve() for a, p in zip(ARMS, apps, strict=True)},
        )
