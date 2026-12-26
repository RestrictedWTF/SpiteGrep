import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

import b10
from b12 import RELEASE, ROOT, digest
from b12service import ROUNDS, plan
from b12stats import pct, rows, write
from host import affinity


def sequences(root, schedule_service=plan):
    schedules = defaultdict(list)
    for r in rows(root, "edits"):
        if r["arm"] == "B12":
            schedules[r["tree"], r["case"], int(r["seed"])].append(
                (int(r["round"]), int(r["query"]), int(r["edit"]))
            )
    for tree, case, arm, seed in schedule_service():
        if arm not in ("B12", "colocated"):
            continue
        series = schedules[tree, case, seed]
        if [i for i, q, b in series] != list(range(-12, ROUNDS)) or any(
            b not in (1, 2, 4, 8) for _, _, b in series
        ):
            raise ValueError("replay schedule")
        yield tree, case, seed, 4 if arm == "B12" else 1, series


def bench(root=ROOT, schedule_service=plan):
    b10.verify()
    exe = RELEASE / "examples/local.exe"
    write(
        root,
        "local-program",
        "bytes sha256",
        [[exe.stat().st_size, digest(exe.read_bytes())]],
    )
    records = []
    for tree, case, seed, n, seq in sequences(root, schedule_service):
        inp = "".join(f"{q} {b.bit_length() - 1}\n" for i, q, b in seq)
        with affinity(*([8] if n == 1 else [8, 10, 12, 14])):
            raw = subprocess.check_output(
                [exe, tree, case, str(n)], input=inp, text=True, timeout=60
            )
        for data, times in zip(seq, raw.splitlines(), strict=True):
            first, repeat = map(int, times.split(","))
            records.append([tree, case, seed, n, *data, first, repeat])
    b10.verify()
    write(
        root,
        "local",
        "tree case seed workers round query edit owned_ns repeat_ns",
        records,
    )


def analyze(root, schedule_service=plan):
    data = iter(rows(root, "local"))
    groups = defaultdict(list)
    for tree, case, seed, n, seq in sequences(root, schedule_service):
        for i, q, b in seq:
            r = next(data)
            if (tree, case, seed, n, i, q, b) != (
                r["tree"],
                r["case"],
                int(r["seed"]),
                int(r["workers"]),
                int(r["round"]),
                int(r["query"]),
                int(r["edit"]),
            ):
                raise ValueError(r)
            if i >= 0:
                for label in [tree, "all"]:
                    groups[label, case, n].append(int(r["owned_ns"]) / 1e3)
    if next(data, None):
        raise ValueError("extra rows")
    write(
        root,
        "embedded",
        "tree case workers n owned_us p95_us p99_us max_us below_100us",
        [
            [
                *k,
                len(v),
                median(v),
                pct(v),
                pct(v, 0.99),
                max(v),
                sum(t < 100 for t in v),
            ]
            for k, v in sorted(groups.items())
        ],
    )


if __name__ == "__main__":
    if sys.argv[1] == "run":
        bench()
        analyze(ROOT)
    else:
        analyze(Path(sys.argv[1]))
