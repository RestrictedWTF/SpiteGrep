import csv
import io
import os
import subprocess
import sys
import tempfile
from collections import defaultdict
from contextlib import nullcontext
from pathlib import Path
from statistics import median

import b10
import b13
from b10stats import KEYS
from b12 import RELEASE, digest
from b12service import PHASES, ROUNDS, instrument
from b12stats import pct, rows, service, write
from host import affinity

ROOT = Path("target/b14")
ARMS = {
    "B13": ("B13", "mailbox", None),
    "burst": ("B14", "mailbox", None),
    "pinned": ("B14", "mailbox", 6),
    "park": ("B14", "park", None),
    "locality": ("B14", "park", 14),
    "prior_idle": ("B13", "idle", None),
    "idle": ("B14", "idle-park", None),
    "same_idle": ("B14", "idle-park", 14),
    "prior_profile": ("B13profile", "idle", None),
    "profile": ("profile", "idle-park", None),
    "same_profile": ("profile", "idle-park", 14),
}
ADAPTIVE = {
    "adaptive": ("B14", "adaptive", None),
    "pinned": ("B14", "adaptive", 6),
    "idle": ("B14", "idle-adaptive", None),
    "profile": ("profile", "idle-adaptive", None),
}


def profiles(arms):
    return {k for k, v in arms.items() if v[0].endswith("profile")}


def plan(arms):
    yield from b13.plan(arms, (1401, 1402) if arms is ARMS else (1403, 1404))


def measure(root, arms):
    programs = {
        "B13": ROOT / "spitegrep.exe",
        "B13profile": ROOT / "b13-profile.exe",
        "B14": RELEASE / "spitegrep.exe",
        "profile": ROOT / "profile.exe",
        "launcher": RELEASE / "launch.exe",
    }
    if arms is ADAPTIVE:
        programs = {k: v for k, v in programs.items() if not k.startswith("B13")}
    versions = {k: "0.13.0" if k.startswith("B13") else "0.14.0" for k in programs}
    campaign(root, arms, programs, versions, plan)


def campaign(root, arms, programs, versions, schedule, *, options=None):
    root.mkdir(parents=True, exist_ok=True)
    b10.verify()
    if (b10.ROOT / "fixtures.csv").read_text() != Path(
        "docs/research/b10/fixtures.csv"
    ).read_text():
        raise ValueError("B10 fixture manifest")
    for role, path in programs.items():
        if role == "launcher":
            continue
        expected = versions[role]
        if (
            subprocess.check_output([path, "--version"], text=True).strip()
            != f"spitegrep {expected}"
        ):
            raise ValueError(path)
    write(
        root,
        "programs",
        "arm bytes sha256",
        [
            [name, path.stat().st_size, digest(path.read_bytes())]
            for name, path in programs.items()
        ],
    )
    with (
        (root / "edits.csv").open("w", newline="") as f,
        tempfile.TemporaryDirectory(dir=root) as tmp,
    ):
        writer = csv.DictWriter(
            f,
            [
                *KEYS,
                "pause_ns",
                "sleeping",
                *(["rearm_ns"] if options else []),
                *PHASES,
            ],
            lineterminator="\n",
        )
        writer.writeheader()
        for tree, case, arm, seed in schedule(arms):
            env = os.environ.copy()
            env.pop("SPITE_LARGE_IDLE_MS", None)
            env.pop("SPITE_IDLE_ALL", None)
            env.pop("SPITE_REARM", None)
            env.pop("SPITE_NO_REPEAT", None)
            env.pop("SPITE_IDLE_SWEEP", None)
            if options:
                env.update(options(arm))
            env.pop("SPITE_PHASES", None)
            env.pop("SPITE_REPORT_LOAD", None)
            profile = Path(tmp) / f"{tree}-{case}-{arm}-{seed}.csv"
            if arm in profiles(arms):
                env["SPITE_PHASES"] = str(profile.resolve())
            env["SPITE_OBSERVE_PARK"] = "1"
            binary, transport, client = arms[arm]
            cmd = [
                programs["launcher"],
                "14" if client == 14 else "8,10,12,14",
                str(ROUNDS),
                str(seed),
                "delivery",
                programs[binary],
                tree,
                transport,
                case,
            ]
            with affinity(client) if client is not None else nullcontext():
                output = subprocess.check_output(cmd, env=env, timeout=90)
            rows = list(csv.DictReader(io.StringIO(output.decode("ascii"))))
            if len(rows) != ROUNDS + 12:
                raise ValueError(cmd)
            if arm in profiles(arms):
                with profile.open() as src:
                    trace = list(csv.DictReader(src))
                if len(trace) != 2 * len(rows) + 3:
                    raise ValueError("missing phase samples")
            for i, r in enumerate(rows):
                if r["arm"] != transport:
                    raise ValueError(r)
                r["arm"] = arm
                if arm in profiles(arms):
                    r.update(instrument(r, trace[2 * i]))
                writer.writerow(r)
            f.flush()
            print(tree, case, arm, seed, flush=True)
    b10.verify()


def summarize(root):
    arms = ADAPTIVE if next(rows(root, "edits"))["seed"] == "1403" else ARMS
    service(root, lambda: plan(arms), profiles(arms))
    groups = defaultdict(list)
    for r in rows(root, "edits"):
        if int(r["pause_ns"]) < 0 or r["sleeping"] not in ("0", "1"):
            raise ValueError(r)
        if int(r["round"]) < 0:
            continue
        for seed in ("all", r["seed"]):
            groups[r["arm"], seed, r["case"]].append(r)
    records = []
    for key, data in sorted(groups.items()):

        def values(col, data=data):
            return [int(r[col]) / 1000 for r in data]

        asleep = [r for r in data if r["sleeping"] == "1"]
        send = [int(r["send"]) / 1000 for r in asleep if r["send"]]
        records.append(
            [
                *key,
                len(data),
                len(asleep),
                median(values("pause_ns")),
                pct(values("write_ns")),
                pct(send) if send else "",
                pct(values("ready_ns")),
                pct(values("owned_ns")),
                pct([int(r["owned_ns"]) / 1000 for r in asleep]) if asleep else "",
                pct([(int(r["owned_ns"]) - int(r["ready_ns"])) / 1000 for r in data]),
                sum(t < 100 for t in values("owned_ns")),
            ]
        )
    write(
        root,
        "passes",
        "arm seed case n sleeping pause_us write_p95_us wake_p95_us ready_p95_us copy_p95_us sleeping_copy_p95_us copy_only_p95_us copied_under_100us",
        records,
    )


if __name__ == "__main__":
    if sys.argv[1] in ("run", "adaptive"):
        folder, selection = (
            (ROOT, ARMS) if sys.argv[1] == "run" else (ROOT / "adaptive", ADAPTIVE)
        )
        measure(folder, selection)
        summarize(folder)
    else:
        summarize(Path(sys.argv[1]))
