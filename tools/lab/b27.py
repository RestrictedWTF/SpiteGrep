import csv
import hashlib
import math
import shutil
import statistics
import subprocess
import sys
from pathlib import Path

import b23

SIZES = (4096, 65536, 1048576)
ROUNDS = 520
PASSES = 8


def report(folder):
    groups = {}
    with (folder / "times.csv").open() as f:
        for row in csv.DictReader(f):
            i = int(row["round"])
            n = int(row["ns"])
            key = int(row["bytes"]), row["arm"]
            label = (
                "import"
                if i == -1
                else "first"
                if i == 0
                else "warm"
                if i >= 20
                else None
            )
            if label:
                groups.setdefault((*key, label), []).append(n)
                if label == "warm":
                    groups.setdefault(
                        (*key, "edited" if i % 20 == 0 else "unchanged"), []
                    ).append(n)
    rows = []
    assert len(groups) == len(SIZES) * 3 * 5
    for (size, arm, phase), values in groups.items():
        v = sorted(values)
        count = {"import": 1, "first": 1, "warm": 500, "edited": 25, "unchanged": 475}[
            phase
        ]
        assert len(v) == PASSES * count

        def q(pct, samples=v):
            return samples[math.ceil(len(samples) * pct) - 1] / 1000

        rows.append(
            (
                size,
                arm,
                phase,
                len(v),
                statistics.median(v) / 1000,
                q(0.95),
                q(0.99),
                sum(t < 100000 for t in v),
            )
        )
    b23.write(
        folder / "summary.csv",
        "bytes arm phase n median_us p95_us p99_us under_100us",
        rows,
    )


def run(old, new, folder):
    folder.mkdir(exist_ok=True, parents=True)
    assert (old / "spitegrep_native.dll").read_bytes() == (
        new / "spitegrep_native.dll"
    ).read_bytes()
    paths = {
        f"{prefix}-{file.name}": file
        for prefix, d in [("old", old), ("new", new)]
        for file in [
            d / "SpiteGrep.psm1",
            d / "SpiteGrep.Binding.dll",
            d / "spitegrep_native.dll",
        ]
    }
    exe = Path(shutil.which("pwsh"))
    paths["pwsh"] = exe
    b23.write(
        folder / "programs.csv",
        "arm sha256",
        [(k, hashlib.sha256(p.read_bytes()).hexdigest()) for k, p in paths.items()],
    )
    rows = []
    for p in range(PASSES):
        direction = 1 - 2 * (p % 2)
        for size in SIZES[::direction]:
            for k in ("a", "b"):
                data = (
                    b"hit\n"
                    + (b"hit\n" if k == "b" else b"bit\n")
                    + b"ordinary line\n" * ((size - 8) // 14)
                )
                (folder / f"{k}.txt").write_bytes(data.ljust(size, b" "))
            arms = ["function", "cmdlet", "method"]
            j = (p // 2) % 3
            for arm in (arms[j:] + arms[:j])[::direction]:
                name = "Function" if arm == "function" else "Cmdlet"
                module = old if arm == "function" else new
                args = [
                    exe,
                    "-NoProfile",
                    "-NonInteractive",
                    "-File",
                    "tools/lab/b27.ps1",
                    module.resolve(),
                    folder.resolve(),
                    str(ROUNDS),
                    str(int(arm == "method")),
                    name,
                ]
                values = list(
                    map(int, subprocess.check_output(args, timeout=60).splitlines())
                )
                assert len(values) == ROUNDS + 1 and min(values) > 0
                rows.extend((size, arm, p, i, n) for i, n in enumerate(values, -1))
            b23.write(folder / "times.csv", "bytes arm pass round ns", rows)
            print(p, size, flush=True)
    report(folder)


if __name__ == "__main__":
    if len(sys.argv) == 2:
        report(Path(sys.argv[1]))
    else:
        old, new, folder = map(Path, sys.argv[1:])
        run(old, new, folder)
