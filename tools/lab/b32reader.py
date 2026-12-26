import hashlib
import os
import subprocess
import sys
from collections import Counter
from pathlib import Path

from b23 import write
from b29 import read
from b32 import TREES, timing
from b32cores import analyze as cpu_groups
from b32cores import capture
from b32prepare import programs
from b32trace import join, summarize

TRIALS = {
    "worker": ("SPITE_HELPER", {"shadow": "shadow", "control": None}),
    "prime": (
        "SPITE_PREFIX",
        {"page": "4096", "control": None, "stamp": "0", "copy": "262144"},
    ),
}


FOLLOWUP = (
    ("control", "blood"),
    ("stamp", "python"),
    ("stamp", "blood"),
    ("control", "python"),
    ("copy", "blood"),
    ("copy", "python"),
)


def collect(dest, release, family):
    dest.mkdir(parents=True)
    programs(dest, release)
    capture(dest / "cpus.csv")
    name, modes = TRIALS[family]
    order = [(m, "cpython") for m in modes]
    if family == "prime":
        order.extend(FOLLOWUP)
    for mode, tree in order:
        value = modes[mode]
        trial = dest / f"idle{mode}trace"
        trial.mkdir(exist_ok=True)
        for r in read(dest / "programs.csv"):
            assert (
                hashlib.sha256((release / r["name"]).read_bytes()).hexdigest()
                == r["sha256"]
            )
        env = dict(os.environ, SPITE_CATALOG_TIMELINE=str(trial / f"{tree}.host.csv"))
        env.pop(name, None)
        if value is not None:
            env[name] = value
        with (trial / f"{tree}.client.csv").open("xb") as f:
            subprocess.run(
                [release / "examples/edits.exe", tree, "signal", "250", "36"],
                env=env,
                stdout=f,
                check=True,
                timeout=125,
            )
        assert len(list(join(trial, tree))) == 216


def followup(root):
    reference = {}
    rows = []
    modes = ("control", "stamp", "copy")
    for mode in modes:
        trial = root / f"idle{mode}trace"
        total = []
        for tree in TREES:
            batch = []
            for case, r in join(trial, tree):
                key = tree, case, r["seed"], r["round"]
                dims = tuple(
                    r[k]
                    for k in (
                        "edit",
                        "mask",
                        "query",
                        "input",
                        "hits",
                        "bytes",
                        "payload",
                    )
                )
                assert reference.setdefault(key, dims) == dims
                assert (
                    0 <= r["warmed"] <= {"control": 0, "stamp": 1, "copy": 262144}[mode]
                )
                assert r["collected"] <= r["prepared"] <= r["enter"]
                batch.append(r)
            assert len(batch) == 216
            total.extend(batch)
        for stage in ("read", "transfer", "full", "transaction", "save"):
            rows.append(
                (
                    mode,
                    stage,
                    len(total),
                    sum(r["early"] for r in total),
                    sum(r["warmed"] > 0 for r in total),
                    sum(r["warmed"] for r in total) if mode == "copy" else 0,
                    sum(r[stage] >= 100000 for r in total),
                    *timing(r[stage] for r in total),
                )
            )
    write(
        root / "combined.csv",
        "mode stage n early prepared archived_bytes misses median_us p95_us p99_us",
        rows,
    )
    cpu_groups(root, modes=modes)
    summarize(root, modes=modes)


def analyze(root, family):
    classes = {int(r["cpu"]): int(r["efficiency"]) for r in read(root / "cpus.csv")}
    assert len(set(classes.values())) == 2
    reference = {}
    results = []
    phases = []
    for mode in TRIALS[family][1]:
        trial = root / f"idle{mode}trace"
        records = []
        for case, r in join(trial, "cpython"):
            key = case, r["seed"], r["round"]
            dims = tuple(
                r[k]
                for k in ("input", "mask", "edit", "query", "hits", "bytes", "payload")
            )
            assert reference.setdefault(key, dims) == dims
            assert bool(r["callbacks"]) == bool(r["prepared"])
            assert r["collected"] <= r["prepared"] <= r["enter"]
            r["case"] = case
            r["slow"] = classes[r["host_start"]] == min(classes.values())
            r["prepare"] = r["prepared"] - r["collected"]
            r["spill"] = max(0, r["prepared"] - max(r["collected"], r["closed"]))
            r["delivery"] = r["finished"] - r["published"]
            r["file_overhead"] = r["read"] - r["transfer"]
            assert 0 <= r["spill"] <= r["dispatch"]
            if family == "worker":
                code = r["candidate"]
                assert code in ((0,) if mode == "control" else (0, 1, 2, 4, 5))
                assert r["attempts"] == int(code != 0)
                if code in (1, 2, 5):
                    assert (
                        r["collected"]
                        <= r["helper_start"]
                        <= r["helper_end"]
                        <= r["refreshed"]
                    )
                    assert r["helper_cpu"] in classes
                    r["helper"] = r["helper_end"] - r["helper_start"]
                else:
                    assert r["helper_start"] == r["helper_end"] == 0
            else:
                limit = {"control": 0, "stamp": 1, "page": 4096, "copy": 262144}[mode]
                assert 0 <= r["warmed"] <= limit
                if r["warmed"]:
                    assert r["callbacks"]
            records.append(r)
        assert len(reference) == len(records) == 216
        groups = ["all", "hot", "mixed", "resize"]
        if mode == "shadow":
            groups.extend(["accepted", "late", "rejected", "unattempted"])
        for group in groups:
            subset = [
                r
                for r in records
                if group in ("all", r["case"])
                or r.get("candidate", -1)
                in {
                    "accepted": (2,),
                    "late": (4,),
                    "rejected": (1, 5),
                    "unattempted": (0,),
                }.get(group, ())
            ]
            if not subset:
                continue
            c = Counter(r.get("candidate") for r in subset)
            results.append(
                (
                    mode,
                    group,
                    len(subset),
                    sum(r["slow"] for r in subset),
                    sum(r["early"] for r in subset),
                    sum(r["spill"] > 0 for r in subset),
                    sum(
                        r.get("attempts", 0) or int(r.get("warmed", 0) > 0)
                        for r in subset
                    ),
                    c[2],
                    c[4],
                    sum(r["full"] >= 100000 for r in subset),
                    *timing(r["full"] for r in subset),
                    timing(r["save"] for r in subset)[2],
                    timing(r["transaction"] for r in subset)[2],
                )
            )
            for stage in (
                "save",
                "prepare",
                "spill",
                "helper",
                "dispatch",
                "drain",
                "read",
                "file_overhead",
                "transfer",
                "compare",
                "update",
                "delivery",
                "full",
                "transaction",
            ):
                times = [r[stage] for r in subset if stage in r]
                if times:
                    phases.append((mode, group, stage, len(times), *timing(times)))
    write(
        root / "results.csv",
        "mode group n efficiency early overruns actions verified late misses median_us p95_us p99_us save_p99_us transaction_p99_us",
        results,
    )
    write(
        root / ("pilot-stages.csv" if family == "prime" else "stages.csv"),
        "mode group stage n median_us p95_us p99_us",
        phases,
    )
    if family == "prime":
        followup(root)


if __name__ == "__main__":
    dest = Path(sys.argv[1]).resolve()
    family = sys.argv[2]
    if len(sys.argv) == 4:
        collect(dest, Path(sys.argv[3]).resolve(), family)
    else:
        assert len(sys.argv) == 3
    analyze(dest, family)
