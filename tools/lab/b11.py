import csv
import hashlib
import os
import re
import statistics
import subprocess as sp
import sys
import time
from contextlib import nullcontext
from pathlib import Path

from baseline import DIGEST, PATTERNS, corpus
from host import affinity, mask

base = Path("target/b11")
base.mkdir(exist_ok=True, parents=True)
log = Path("target/log50m.txt")
tree = base / "tree"
if not log.exists():
    corpus(log)
ext = ["log"] * 4 + ["txt"] * 3 + ["blood"] * 2 + ["json"]
for i in range(10000):
    p = tree / f"d{i // 100:02}" / f"file_{i % 100:03}.{ext[i % 10]}"
    b = (
        f"alpha beta gamma delta {i}\n"
        if i % 37
        else f"alpha beta gamma\nNEEDLE_A file {i}\n"
    ).encode()
    if not p.exists():
        p.parent.mkdir(exist_ok=True, parents=True)
        with p.open("xb") as f:
            f.write(b)
    if p.read_bytes() != b:
        raise ValueError(p)
if len(list(tree.glob("*/*"))) != 10000:
    raise ValueError(tree)

data = log.read_bytes()
if hashlib.sha256(data).hexdigest() != DIGEST:
    raise ValueError(log)
os.environ["BGREP_NO_CACHE"] = "1"
apps = {
    "bgrep": Path(sys.argv[1]),
    "B10": base / "spitegrep.exe",
    "B11": Path("target/release/spitegrep.exe"),
}
with (base / "programs.csv").open("w", newline="") as f:
    w = csv.writer(f, lineterminator="\n")
    w.writerow(["program", "bytes", "sha256"])
    for arm, app in [*apps.items(), ("launcher", Path("target/release/launch.exe"))]:
        b = app.read_bytes()
        w.writerow([arm, len(b), hashlib.sha256(b).hexdigest()])
expected = {}
for name, expr in [("ERROR", "ERROR"), *PATTERNS.items()]:
    rule = re.compile(expr.encode())
    records = b"".join(x for x in data.splitlines(keepends=True) if rule.search(x))
    expected[name] = str(records.count(10)).encode() + b"\n" if name != "R" else records
    print(name, records.count(10), len(records), flush=True)
expected["tree"] = sorted(
    str(tree / f"d{i // 100:02}" / f"file_{i % 100:03}.{ext[i % 10]}").encode() + b":1"
    for i in range(0, 10000, 37)
)


def run(exe, args, mode, case, cpus):
    with affinity(*cpus) if cpus else nullcontext():
        t = time.perf_counter_ns()
        p = sp.Popen(
            [exe, "--no-config", *args],
            stdin=sp.DEVNULL,
            stdout=sp.PIPE if mode == "pipe" else sp.DEVNULL,
            stderr=sp.DEVNULL if mode == "null" else sp.PIPE,
        )
    try:
        if cpus and mask(int(p._handle)) != sum(1 << j for j in cpus):
            raise ValueError("affinity")
        out, err = p.communicate()
        duration = time.perf_counter_ns() - t
        if p.returncode or err:
            raise ValueError((args, p.returncode, err))
        if out is not None:
            if case == "tree":
                out = sorted(out.splitlines())
            if out != expected[case]:
                raise ValueError((args, len(out), out[:1]))
        return duration
    finally:
        p.wait()


cases = [
    ("log_count_1t", "ERROR", True),
    ("log_regex_1t", "R", True),
    ("tree_count_1t", "tree", True),
    ("tree_count_mt", "tree", False),
]
with (base / "fresh.csv").open("w", newline="") as f:
    writer = csv.writer(f, lineterminator="\n")
    writer.writerow(["suite", "name", "round", "slot", "arm", "ns"])
    for suite, order in enumerate([cases, cases[::-1]]):
        for name, case, serial in order:
            cpus = [8] if serial else []
            args = (
                (["-j1"] if serial else [])
                + ([] if case == "R" else ["-c"])
                + [
                    {"ERROR": "ERROR", "tree": "NEEDLE_A", **PATTERNS}[case],
                    str(tree if case == "tree" else log),
                ]
            )
            times = {arm: [] for arm in apps}
            for app in apps.values():
                run(app, args, "pipe", case, cpus)
            for i in range(-3, 18 if case == "tree" else 48):
                arms = list(apps)
                shift = i // 2 % len(arms)
                arms = arms[shift:] + arms[:shift]
                if (i % 2) ^ suite:
                    arms.reverse()
                for slot, arm in enumerate(arms):
                    ns = run(apps[arm], args, "null", case, cpus)
                    writer.writerow([suite, name, i, slot, arm, ns])
                    if i >= 0:
                        times[arm].append(ns)
            for app in apps.values():
                run(app, args, "pipe", case, cpus)
            f.flush()
            print(
                suite,
                name,
                {k: round(statistics.median(v) / 1e6, 3) for k, v in times.items()},
                flush=True,
            )
