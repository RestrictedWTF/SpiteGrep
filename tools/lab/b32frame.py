import os
import shutil
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from tempfile import TemporaryDirectory

from b23 import write
from b29 import read
from b32 import TREES, edits, timing
from b32handoff import STAGES, intervals
from b32pair import ARMS, FIELDS
from b32prepare import programs
from b32trace import join
from b32window import run


def collect(root, parked, common, before, after, *, hosts=False):
    root.mkdir(parents=True)
    trace = "idle" if parked else "warm"
    with TemporaryDirectory() as tmp:
        for arm, variant in zip(ARMS, (before, after), strict=True):
            host, client = (variant, common) if hosts else (common, variant)
            folder = Path(tmp) / arm
            (folder / "examples").mkdir(parents=True)
            shutil.copyfile(host, folder / "catalog.exe")
            shutil.copyfile(client, folder / "examples/edits.exe")
            trial = root / f"{trace}{arm}trace"
            trial.mkdir()
            programs(trial, folder)
        for i, tree in enumerate(TREES):
            for arm in ARMS[:: 2 * (i % 2) - 1]:
                trial = root / f"{trace}{arm}trace"
                env = dict(
                    os.environ, SPITE_CATALOG_TIMELINE=str(trial / f"{tree}.host.csv")
                )
                with (trial / f"{tree}.client.csv").open("xb") as out:
                    subprocess.run(
                        [
                            Path(tmp) / arm / "examples/edits.exe",
                            tree,
                            "prime",
                            "250" if parked else "0",
                            "36" if parked else "120",
                        ],
                        check=True,
                        stdout=out,
                        env=env,
                        timeout=125,
                    )


def report(root):
    parked = (root / "idlebeforetrace").is_dir()
    trace = "idle" if parked else "warm"
    samples = defaultdict(list)
    reference = {}
    identities = []
    coverage = []
    late = []
    for arm in ARMS:
        trial = root / f"{trace}{arm}trace"
        identities.append(read(trial / "programs.csv"))
        for tree in TREES:
            assert all(r["arm"] == "prime" for r in read(trial / f"{tree}.client.csv"))
            for case, r in join(trial, tree):
                key = tree, case, r["seed"], r["round"]
                dims = tuple(r[k] for k in FIELDS if k != "case")
                assert reference.setdefault(key, dims) == dims
                largest = intervals(r)
                if r["full"] >= 100000:
                    late.append(
                        (
                            arm,
                            tree,
                            case,
                            r["serial"],
                            r["query"],
                            r["host_start"],
                            r["client_end"],
                            largest,
                            r["full"],
                            *(r[k] for k in STAGES),
                        )
                    )
                if "duplicate_writes" in r:
                    coverage.append((arm, tree, r["duplicate_writes"]))
                for name in (tree, "all"):
                    samples[arm, name].append(r)
    left, right = identities
    assert len(left) == len(right) == 2
    for entries in (left, right):
        assert [r["name"] for r in entries] == ["catalog.exe", "examples/edits.exe"]
    hosts = left[0]["sha256"] != right[0]["sha256"]
    assert hosts == (left[1]["sha256"] == right[1]["sha256"])
    if hosts:
        write(
            root / "late.csv",
            "arm tree case serial query host_start client_end largest full "
            + " ".join(STAGES),
            late,
        )
    if coverage:
        records = []
        for arm in {a for a, _, _ in coverage}:
            for tree in (*TREES, "all"):
                duplicates = [
                    n for a, t, n in coverage if a == arm and tree in (t, "all")
                ]
                assert len(duplicates) == len(samples[arm, tree])
                records.append(
                    (
                        arm,
                        tree,
                        len(duplicates),
                        sum(v > 0 for v in duplicates),
                        sum(duplicates),
                        max(duplicates),
                    )
                )
        write(
            root / "coverage.csv", "arm tree n requests duplicates max", sorted(records)
        )
    out = []
    for (arm, tree), rows in sorted(samples.items()):
        assert len(rows) == (216 if parked else 720) * (3 if tree == "all" else 1)
        keys = STAGES if hosts else ("before", "handoff", "decode", "apply", "finish")
        for k in (*keys[:3], "dispatch", "read", *keys[3:], "full", "transaction"):
            vals = [r[k] for r in rows]
            out.append(
                (
                    arm,
                    tree,
                    k,
                    len(vals),
                    *timing(vals),
                    sum(v >= 100000 for v in vals),
                    max(vals) / 1000,
                )
            )
    write(
        root / "stages.csv",
        "arm tree stage n median_us p95_us p99_us misses max_us",
        out,
    )


def verify(root, release=None):
    out = []
    manifests = []
    for mode, count in (("warm", 6), ("idle", 1)):
        dest = root / mode
        if release:
            run(dest, release, mode == "idle", ("prime",))
        edits(dest)
        manifests.append(read(dest / "programs.csv"))
        assert {p.name for p in dest.iterdir() if p.is_dir()} == {
            f"{mode}{i + 1}" for i in range(count)
        }
        groups = defaultdict(list)
        for i in range(count):
            for tree in TREES:
                path = dest / f"{mode}{i + 1}" / f"{tree}-prime.csv"
                for row in read(path):
                    if int(row["round"]) < 0:
                        continue
                    for t in ("all", tree):
                        for q in ("all", row["query"]):
                            groups[t, q].append(row)
        for (t, q), rows in sorted(groups.items()):
            assert len(rows) == count * 720 * (3 if t == "all" else 1) // (
                1 if q == "all" else 3
            )
            for clock in ("full", "write_close", "transaction"):
                vals = [int(r[clock + "_ns"]) for r in rows]
                out.append(
                    (
                        mode,
                        t,
                        q,
                        clock,
                        len(vals),
                        *timing(vals),
                        sum(v >= 100000 for v in vals),
                        max(vals) / 1000,
                    )
                )
    assert manifests[0] == manifests[1] and len(manifests[0]) == 2
    write(
        root / "pooled.csv",
        "mode tree query clock n median_us p95_us p99_us misses max_us",
        out,
    )


if __name__ == "__main__":
    dest = Path(sys.argv[1]).resolve()
    if len(sys.argv) == 4 and sys.argv[2] == "verify":
        verify(dest, Path(sys.argv[3]).resolve())
    elif len(sys.argv) == 2 and (dest / "warm").is_dir():
        verify(dest)
    elif len(sys.argv) == 6:
        assert sys.argv[2] in ("warm", "idle", "warm-hosts", "idle-hosts")
        collect(
            dest,
            sys.argv[2].startswith("idle"),
            *(Path(p).resolve() for p in sys.argv[3:]),
            hosts=sys.argv[2].endswith("-hosts"),
        )
        report(dest)
    else:
        assert len(sys.argv) == 2
        report(dest)
