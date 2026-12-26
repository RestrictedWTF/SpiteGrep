import hashlib
import os
import subprocess
import sys
from pathlib import Path

from b23 import write
from b32 import TREES, timing
from b32cores import analyze, capture
from b32trace import join, summarize

TRIALS = ("plain", "touch", "prime", "primetouch")
ORDER = (
    ("primetouch", "blood"),
    ("primetouch", "cpython"),
    ("primetouch", "python"),
    ("prime", "python"),
    ("plain", "cpython"),
    ("touch", "blood"),
    ("touch", "python"),
    ("prime", "cpython"),
    ("plain", "blood"),
    ("plain", "python"),
    ("touch", "cpython"),
    ("prime", "blood"),
)


def programs(root, release):
    rows = []
    for name in ("catalog.exe", "examples/edits.exe"):
        data = (release / name).read_bytes()
        rows.append((name, len(data), hashlib.sha256(data).hexdigest()))
    write(root / "programs.csv", "name bytes sha256", rows)


def run(root, release):
    root.mkdir(parents=True)
    capture(root / "cpus.csv")
    programs(root, release)
    for arm, tree in ORDER:
        dest = root / f"idle{arm}trace"
        dest.mkdir(exist_ok=True)
        env = dict(
            os.environ,
            SPITE_SIGNAL="1",
            SPITE_CATALOG_TIMELINE=str((dest / f"{tree}.host.csv").resolve()),
        )
        for name in ("touch", "prime"):
            flag = "SPITE_" + name.upper()
            env.pop(flag, None)
            if name in arm:
                env[flag] = "1"
        with (dest / f"{tree}.client.csv").open("xb") as out:
            subprocess.run(
                [release / "examples/edits.exe", tree, "overlap", "250", "36"],
                env=env,
                check=True,
                stdout=out,
            )


def report(root):
    rows = []
    assert {p.name for p in root.glob("idle*trace")} == {
        f"idle{x}trace" for x in TRIALS
    }
    for arm in TRIALS:
        trial = root / f"idle{arm}trace"
        groups = {tree: [r for _, r in join(trial, tree)] for tree in TREES}
        assert all(len(v) == 216 for v in groups.values())
        groups["all"] = [r for records in groups.values() for r in records]
        for tree, records in groups.items():
            for r in records:
                assert r["collected"] <= r["prepared"] <= r["enter"]
                assert bool(r["prepared"]) == bool(r["callbacks"])
                r["preparation"] = r["prepared"] - r["collected"]
                r["spill"] = max(0, r["prepared"] - max(r["collected"], r["closed"]))
                assert 0 <= r["spill"] <= r["dispatch"]
                r["file_overhead"] = r["read"] - r["transfer"]
                r["delivery"] = r["finished"] - r["published"]
                r["window"] = (
                    "other"
                    if not r["early"]
                    else "ready"
                    if r["prepared"] <= r["closed"]
                    else "overrun"
                )
            for window in ("all", "ready", "overrun", "other"):
                sample = [r for r in records if window in ("all", r["window"])]
                if not sample:
                    continue
                for metric in (
                    "preparation",
                    "spill",
                    "save",
                    "dispatch",
                    "read",
                    "transfer",
                    "file_overhead",
                    "compare",
                    "delivery",
                    "full",
                    "transaction",
                ):
                    rows.append(
                        (
                            trial.name,
                            tree,
                            window,
                            len(sample),
                            sum(r["full"] >= 100000 for r in sample),
                            metric,
                            *timing(r[metric] for r in sample),
                        )
                    )
    analyze(root)
    summarize(root)
    write(
        root / "preparation.csv",
        "trial tree window n misses metric median_us p95_us p99_us",
        rows,
    )


if __name__ == "__main__":
    output = Path(sys.argv[1])
    if len(sys.argv) == 3:
        run(output, Path(sys.argv[2]))
    else:
        assert len(sys.argv) == 2
    report(output)
