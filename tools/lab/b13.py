import csv
import io
import os
import subprocess
import sys
import tempfile
from contextlib import nullcontext
from pathlib import Path

import b10
import b12local
from b10stats import KEYS, SIZES
from b12 import RELEASE, digest
from b12service import PHASES, ROUNDS, instrument
from b12stats import pct, rows, service, write
from host import affinity

ROOT = Path("target/b13")
ARMS = ["B12", "shared", "unkeyed", "mailbox", "pinned", "profile", "idle"]


def plan(arms=ARMS, seeds=(1303, 1304)):
    jobs = [
        (tree, case, arm)
        for tree in SIZES
        for case in ("hot", "mixed", "resize")
        for arm in arms
    ]
    for seed, order in [(seeds[0], jobs), (seeds[1], jobs[::-1])]:
        for job in order:
            yield *job, seed


def measure():
    b10.verify()
    if (b10.ROOT / "fixtures.csv").read_text() != Path(
        "docs/research/b10/fixtures.csv"
    ).read_text():
        raise ValueError("B10 fixture manifest")
    programs = {
        "B12": ROOT / "spitegrep.exe",
        "unkeyed": ROOT / "initial" / "spitegrep.exe",
        "shared": RELEASE / "spitegrep.exe",
        "profile": ROOT / "profile.exe",
        "launcher": RELEASE / "launch.exe",
    }
    for role, path in programs.items():
        if role == "launcher":
            continue
        expected = "0.11.0" if role == "B12" else "0.13.0"
        if (
            subprocess.check_output([path, "--version"], text=True).strip()
            != f"spitegrep {expected}"
        ):
            raise ValueError(path)
    if digest(programs["unkeyed"].read_bytes()) == digest(
        programs["shared"].read_bytes()
    ):
        raise ValueError("build the pre-reuse mailbox baseline separately")
    write(
        ROOT,
        "programs",
        "arm bytes sha256",
        [
            [name, path.stat().st_size, digest(path.read_bytes())]
            for name, path in programs.items()
        ],
    )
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
            transport = {"B12": "shared", "shared": "shared", "idle": "idle"}.get(
                arm, "mailbox"
            )
            cmd = [
                programs["launcher"],
                "8,10,12,14",
                str(ROUNDS),
                str(seed),
                "delivery",
                programs.get(arm, programs["shared"]),
                tree,
                transport,
                case,
            ]
            with affinity(6) if arm == "pinned" else nullcontext():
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
                if r["arm"] != transport:
                    raise ValueError(r)
                r["arm"] = arm
                if arm == "profile":
                    r.update(instrument(r, trace[2 * i]))
                writer.writerow(r)
            f.flush()
            print(tree, case, arm, seed, flush=True)
    b10.verify()


def summarize(root):
    initial = next(rows(root, "edits"))["seed"] == "1301"
    seeds = (1301, 1302) if initial else (1303, 1304)
    arms = [a for a in ARMS if a != "unkeyed" or not initial]

    def schedule():
        yield from plan(arms, seeds)

    service(root, schedule)
    b12local.analyze(root, schedule)
    samples = list(rows(root, "edits"))
    records = []
    for arm in arms:
        for seed in seeds:
            for case in ("hot", "mixed", "resize"):
                block = [
                    r
                    for r in samples
                    if r["arm"] == arm
                    and int(r["seed"]) == seed
                    and r["case"] == case
                    and int(r["round"]) >= 0
                ]
                records.append(
                    [
                        arm,
                        seed,
                        case,
                        len(block),
                        *[
                            pct([int(r[col]) / 1000 for r in block])
                            for col in ("ready_ns", "owned_ns", "repeat_ns")
                        ],
                    ]
                )
    write(root, "passes", "arm seed case n p95_us owned_p95_us repeat_p95_us", records)


if __name__ == "__main__":
    if sys.argv[1] == "run":
        measure()
        b12local.bench(ROOT, plan)
        summarize(ROOT)
    else:
        summarize(Path(sys.argv[1]))
