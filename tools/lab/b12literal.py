import csv
import os
import random
import sys
from pathlib import Path
from statistics import median

from b12 import DIGEST, RELEASE, ROOT, digest, run
from b12stats import pct, rows, write


def schedule():
    for suite in range(2):
        for i in range(-5, 600):
            yield suite, i, ["bgrep", "B12"] if (i + suite) % 2 else ["B12", "bgrep"]


def bench(bg):
    os.environ["BGREP_NO_CACHE"] = "1"
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    log = (ROOT / "log50m.txt").read_bytes()
    if digest(log) != DIGEST:
        raise ValueError("log")
    expected = str(sum(b"ERROR" in line for line in log.splitlines())).encode() + b"\n"
    apps = {"bgrep": bg.resolve(), "B12": (RELEASE / "spitegrep.exe").resolve()}
    hashes = {r["arm"]: r["sha256"] for r in rows(ROOT, "programs")}
    for name, exe in apps.items():
        if digest(exe.read_bytes()) != hashes[name]:
            raise ValueError(name)
    with (ROOT / "replication.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["suite", "round", "slot", "arm", "ns"])
        for suite, i, order in schedule():
            if i == -5:
                for exe in apps.values():
                    run(exe, "literal", expected, True)
            for slot, arm in enumerate(order):
                w.writerow(
                    [suite, i, slot, arm, run(apps[arm], "literal", expected, False)]
                )
            if i == 599:
                for exe in apps.values():
                    run(exe, "literal", expected, True)
                f.flush()


def analyze(root):
    stream = iter(rows(root, "replication"))
    groups = {"0": [], "1": [], "all": []}
    for suite, i, order in schedule():
        pair = {}
        for slot, arm in enumerate(order):
            r = next(stream)
            if (int(r["suite"]), int(r["round"]), int(r["slot"]), r["arm"]) != (
                suite,
                i,
                slot,
                arm,
            ) or int(r["ns"]) <= 0:
                raise ValueError(r)
            pair[arm] = int(r["ns"]) / 1e6
        if i >= 0:
            for s in (str(suite), "all"):
                groups[s].append((pair["bgrep"], pair["B12"]))
    if next(stream, None):
        raise ValueError("extra rounds")
    rng = random.Random(1221)
    table = []
    for g, pairs in groups.items():
        left, right = zip(*pairs, strict=True)
        ci = []
        for _ in range(5000):
            a, b = zip(*rng.choices(pairs, k=len(pairs)), strict=True)
            ci.append(pct(a) - pct(b))
        table.append(
            [
                g,
                len(pairs),
                median(left),
                median(right),
                pct(left),
                pct(right),
                pct(left) - pct(right),
                pct(ci, 0.025),
                pct(ci, 0.975),
            ]
        )
    write(
        root,
        "replicated",
        "suite n bgrep_ms b12_ms bgrep_p95_ms b12_p95_ms saving_p95_ms low95 high95",
        table,
    )


if __name__ == "__main__":
    if sys.argv[1] == "run":
        bench(Path(sys.argv[2]))
        analyze(ROOT)
    else:
        analyze(Path(sys.argv[1]))
