import csv
import hashlib
import math
import os
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path

import b12
from baseline import PATTERNS

OUT = Path("target/b23")
LOG = "log50m.txt"
TREE = Path("target/b10")
ERS = "PyErr_SetString|PyErr_Format"
CHECK = r"Py[A-Za-z]+_Check\("
FOLD = "pyerr_setstring"
CASES = {
    "literal": (b12.ROOT, ["-j1", "-c", "ERROR", LOG]),
    "text": (b12.ROOT, ["-j1", "-a", "-c", "ERROR", LOG]),
    "regex": (b12.ROOT, ["-j1", PATTERNS["R"], LOG]),
    "compiler": (b12.ROOT, ["-j1", "-n", "pub fn", "compiler"]),
    "tree": (b12.ROOT, ["-c", "NEEDLE_A", "tree"]),
    "tree_raw": (b12.ROOT, ["--no-ignore", "-a", "-c", "NEEDLE_A", "tree"]),
    "cpy_lines": (TREE, ["-j4", ERS, "cpython"]),
    "cpy_regex": (TREE, ["-j4", "-c", CHECK, "cpython"]),
    "cpy_absent": (TREE, ["-j4", "-c", "PyErr_NoSuchSymbol_SG", "cpython"]),
    "fold": (b12.ROOT, ["-j1", "-ic", "error", LOG]),
    "fold_absent": (b12.ROOT, ["-j1", "-ic", "not-in-this-log", LOG]),
    "fold_long": (b12.ROOT, ["-j1", "-ic", "level=error svc", LOG]),
    "fold_cpy": (TREE, ["-j4", "-i", "-c", FOLD, "cpython"]),
    "glob": (TREE, ["-j4", "-g", "*.c", "-c", ERS, "cpython"]),
    "column": (TREE, ["-j4", "-n", "--column", "-g", "*.c", "PyList_Check", "cpython"]),
    "short": (b12.ROOT, ["-j1", "-c", "ms", LOG]),
    "two": (b12.ROOT, ["-j1", "-c", "zz", LOG]),
    "miss": (b12.ROOT, ["-j1", "-c", "NEEDLE_B", LOG]),
}
ADDED = {"fold", "fold_absent", "fold_long", "fold_cpy", "glob", "column"}
NAMES = tuple(CASES)


def reference(names):
    b = b12.prepare()
    answers = {
        "literal": b["literal"],
        "text": b["literal"],
        "regex": b["regex_pipe"],
        "compiler": b["compiler_pipe"],
        "tree": b["tree_default"],
        "tree_raw": b["tree_default"],
    }
    log = (b12.ROOT / LOG).read_bytes().split(b"\n")
    for name in names:
        if name in answers:
            continue
        cwd, args = CASES[name]
        pattern = args[-2].encode()
        fold = any(arg.startswith("-i") for arg in args)
        if cwd == b12.ROOT:
            if fold:
                count = sum(pattern in s.lower() for s in log)
            else:
                count = sum(pattern in s for s in log)
            answers[name] = str(count).encode() + b"\n" if count else b""
            continue
        records = []
        rule = re.compile(pattern, re.IGNORECASE if fold else 0)
        for path in (cwd / args[-1]).rglob("*"):
            if not path.is_file() or ("-g" in args and path.suffix != ".c"):
                continue
            prefix = str(path.relative_to(cwd)).encode() + b":"
            count = 0
            for n, line in enumerate(path.read_bytes().split(b"\n"), 1):
                hit = rule.search(line)
                if hit:
                    count += 1
                    if "--column" in args:
                        records.append(
                            prefix + f"{n}:{hit.start() + 1}:".encode() + line
                        )
                    elif "-c" not in args:
                        records.append(prefix + line)
            if count and "-c" in args:
                records.append(prefix + str(count).encode())
        answers[name] = sorted(records)
    return answers


def launch(exe, name, expected, extra=()):
    cwd, args = CASES[name]
    start = time.perf_counter_ns()
    p = subprocess.run(
        [exe, *extra, *args],
        cwd=cwd,
        stdin=subprocess.DEVNULL,
        capture_output=True,
        timeout=40,
        check=False,
    )
    elapsed = time.perf_counter_ns() - start
    val = p.stdout
    if isinstance(expected, list):
        val = sorted(val.removesuffix(b"\n").split(b"\n")) if val else []
    if val != expected or p.returncode != int(not expected) or p.stderr:
        raise ValueError(
            (
                exe.name,
                name,
                len(val),
                len(expected),
                p.returncode,
                p.stderr[:120],
                p.stdout[:145],
            )
        )
    return elapsed


def write(path, header, rows):
    with path.open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header.split())
        w.writerows(rows)


def summary(folder):
    groups = {}
    with (folder / "fresh.csv").open() as f:
        for r in csv.DictReader(f):
            if int(r["round"]) >= 0:
                group = groups.setdefault((r["case"], r["arm"]), [[], []])
                suite = group[int(r["pass"])]
                assert int(r["round"]) == len(suite)
                suite.append(int(r["ns"]) / 1e6)
    rows = []
    for (case, arm), (a, b) in groups.items():
        assert len(a) == len(b) > 0
        both = sorted(a + b)
        n = len(both)
        values = [
            statistics.median(both),
            both[math.ceil(0.95 * n) - 1],
            statistics.median(a),
            statistics.median(b),
        ]
        rows.append((case, arm, n, *[round(t, 4) for t in values]))
    write(
        folder / "summary.csv", "case arm n median_ms p95_ms first_ms second_ms", rows
    )


def bench(folder, count, programs, names):
    os.environ["BGREP_NO_CACHE"] = "1"
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    folder.mkdir(exist_ok=True, parents=True)
    ref = reference(names)
    data = []
    for arm, path in programs.items():
        sha = hashlib.sha256(path.read_bytes()).hexdigest()
        version = subprocess.check_output([path, "--version"]).decode().splitlines()[0]
        data.append((arm, sha, version))
    write(folder / "programs.csv", "arm sha256 version", data)
    jobs = {n: [a for a in programs if not (a == "B22" and n in ADDED)] for n in names}
    errors = []
    for name, arms in jobs.items():
        for arm in arms:
            try:
                launch(programs[arm], name, ref[name])
            except ValueError as e:
                print("preflight", arm, e, flush=True)
                errors.append((arm, name))
    if errors:
        raise ValueError(errors)
    rows = []
    for repeat in range(2):
        for name in names[:: 1 - repeat * 2]:
            arms = jobs[name]
            times = {a: [] for a in arms}
            for i in range(-2, count):
                shift = (i // 2) % len(arms)
                order = arms[shift:] + arms[:shift]
                if (i + repeat) % 2:
                    order.reverse()
                for slot, arm in enumerate(order):
                    ns = launch(programs[arm], name, ref[name])
                    rows.append([name, arm, repeat, i, slot, ns])
                    if i >= 0:
                        times[arm].append(ns)
            print(
                repeat,
                name,
                {arm: round(statistics.median(t) / 1e6, 3) for arm, t in times.items()},
                flush=True,
            )
            write(folder / "fresh.csv", "case arm pass round slot ns", rows)
    summary(folder)


if __name__ == "__main__":
    if len(sys.argv) == 2:
        summary(Path(sys.argv[1]))
    else:
        folder, count, suite, *programs = sys.argv[1:]
        apps = {
            k: Path(v).resolve() for k, v in (arg.split("=", 1) for arg in programs)
        }
        names = NAMES if suite == "all" else tuple(suite.split(","))
        bench(Path(folder), int(count), apps, names)
