import csv
import io
import os
import subprocess
import tempfile
from contextlib import nullcontext
from pathlib import Path

import b10
from b10stats import KEYS, SIZES
from b12 import RELEASE, ROOT, digest
from host import affinity

PHASES = [
    "send",
    "watch",
    "resolve",
    "parent",
    "open",
    "stat",
    "read",
    "verify",
    "commit",
    "lookup",
    "scan",
    "patch",
    "publish",
    "return",
    "receive",
]
ARMS = ["B11", "B12", "profile", "colocated"]
ROUNDS = 360


def plan():
    jobs = [
        (tree, case, arm)
        for tree in SIZES
        for case in ("hot", "mixed", "resize")
        for arm in ARMS
    ]
    for seed, order in [(1201, jobs), (1202, jobs[::-1])]:
        for job in order:
            yield *job, seed


def instrument(row, trace):
    freq = int(row.pop("frequency"))
    close = int(row.pop("close_qpc"))
    start = int(trace.pop("start"))
    if freq <= 0 or start < close:
        raise ValueError(row)
    values = {"send": start - close, **{k: int(v) for k, v in trace.items()}}
    ns = {key: round(t * 1_000_000_000 / freq) for key, t in values.items()}
    ns["receive"] = int(row["ready_ns"]) - sum(ns.values())
    if min(ns.values()) < 0:
        raise ValueError(ns)
    return ns


def measure():
    b10.verify()
    if (b10.ROOT / "fixtures.csv").read_text() != Path(
        "docs/research/b10/fixtures.csv"
    ).read_text():
        raise ValueError("B10 fixture manifest")
    with (ROOT / "programs.csv").open() as f:
        hashes = {r["arm"]: r["sha256"] for r in csv.DictReader(f)}
    programs = {
        "B11": ROOT / "spitegrep.exe",
        "B12": RELEASE / "spitegrep.exe",
        "profile": ROOT / "profile.exe",
        "launcher": RELEASE / "launch.exe",
    }
    for name, path in programs.items():
        if hashes[name] != digest(path.read_bytes()):
            raise ValueError(path)
    with (
        (ROOT / "edits.csv").open("w", newline="") as f,
        tempfile.TemporaryDirectory(dir=ROOT) as tmp,
    ):
        writer = csv.DictWriter(f, [*KEYS, *PHASES], lineterminator="\n")
        writer.writeheader()
        for tree, case, arm, seed in plan():
            env = os.environ.copy()
            env.pop("SPITE_PHASES", None)
            env.pop("SPITE_REPORT_LOAD", None)
            profile = Path(tmp) / f"{tree}-{case}-{seed}.csv"
            if arm == "profile":
                env["SPITE_PHASES"] = str(profile.resolve())
            colocated = arm == "colocated"
            cpus = "8" if colocated else "8,10,12,14"
            cmd = [
                programs["launcher"],
                cpus,
                str(ROUNDS),
                str(seed),
                "delivery",
                programs.get(arm, programs["B12"]),
                tree,
                "shared",
                case,
            ]
            with affinity(8) if colocated else nullcontext():
                output = subprocess.check_output(cmd, env=env, timeout=90)
            rows = list(csv.DictReader(io.StringIO(output.decode("ascii"))))
            if len(rows) != ROUNDS + 12:
                raise ValueError(cmd)
            if arm == "profile":
                with profile.open() as src:
                    trace = list(csv.DictReader(src))
                if len(trace) != 2 * len(rows) + 3:
                    raise ValueError("missing phase samples")
            for i, r in enumerate(rows):
                if r["arm"] != "shared":
                    raise ValueError(r)
                r["arm"] = arm
                if arm == "profile":
                    r.update(instrument(r, trace[2 * i]))
                writer.writerow(r)
            f.flush()
            print(tree, case, arm, seed, flush=True)
    b10.verify()


if __name__ == "__main__":
    measure()
