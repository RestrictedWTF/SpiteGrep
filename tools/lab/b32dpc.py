import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from statistics import mean, median
from tempfile import TemporaryDirectory

from b23 import write
from b29 import read

MODULES = ("dxgkrnl.sys", "nvlddmkm.sys", "other")


def summarize(root):
    rows = read(root / "background.csv")
    assert sorted((int(r["second"]), int(r["cpu"])) for r in rows) == [
        (second, cpu) for second in range(1, 16) for cpu in range(24)
    ]
    data = []
    for cpu in range(24):
        sample = [r for r in rows if int(r["cpu"]) == cpu]
        data.append(
            [
                cpu,
                *(
                    mean(float(r[k]) for r in sample)
                    for k in (
                        "interrupts_per_sec",
                        "dpcs_per_sec",
                        "interrupt_pct",
                        "dpc_pct",
                    )
                ),
            ]
        )
    data.append(["median", *(median(c) for c in list(zip(*data, strict=True))[1:])])
    write(
        root / "processors.csv",
        "cpu interrupts_per_sec dpcs_per_sec interrupt_pct dpc_pct",
        [(cpu, *(round(v, 4) for v in values)) for cpu, *values in data],
    )


def historical(path):
    records = []
    for name in ("trace", "updated"):
        folder = Path("target/b20") / name
        stats = (folder / "stats.txt").read_text(errors="replace")
        for key in ("Buffers", "Events"):
            assert re.search("Total # Lost " + key + r"\s*:\s*0\b", stats)
        with TemporaryDirectory() as work:
            result = Path(work) / "usage.txt"
            subprocess.run(
                [
                    "xperf",
                    "-i",
                    folder / "merged.etl",
                    "-o",
                    result,
                    "-a",
                    "dpcisr",
                    "-summary",
                ],
                check=True,
                env=dict(os.environ, _NT_SYMBOL_PATH=""),
            )
            lines = result.read_text(errors="replace").splitlines()
        kind = None
        usage = defaultdict(int)
        lengths = set()
        for line in lines:
            if line in ("DPC Info", "Interrupt Info"):
                kind = line.split()[0]
            if m := re.match(r"CPU Usage from 0 us to (\d+) us:", line):
                lengths.add(int(m[1]))
            cells = [c.strip() for c in line.split(",")]
            if len(cells) != 25 or not re.match(r"^\d+\s", cells[0]):
                continue
            assert kind and cells[-1]
            module = cells[-1].lower()
            if module not in MODULES:
                module = "other"
            for i, text in enumerate(cells[:-1]):
                duration, _ = text.split()
                usage[kind, i, module] += int(duration)
        assert len(lengths) == 1
        length = lengths.pop()
        for kind in ("Interrupt", "DPC"):
            assert any(k[0] == kind for k in usage)
            for i in range(24):
                times = [usage[kind, i, m] for m in MODULES]
                records.append((name, kind, i, length, *times, sum(times)))
    write(
        path,
        "trial kind cpu trace_us dxgkrnl_us nvlddmkm_us other_us total_us",
        records,
    )


if __name__ == "__main__":
    root = Path(sys.argv[1])
    summarize(root)
    if sys.argv[2:] == ["--b20"]:
        historical(root / "b20.csv")
