import sys
from collections import defaultdict
from pathlib import Path

from b23 import write
from b29 import read
from b32 import TREES, timing
from b32gate import ARMS, inspect
from b32trace import join

STAGES = (
    "before",
    "handoff",
    "decode",
    "drain",
    "first_ns",
    "transfer",
    "last_ns",
    "other",
    "compare",
    "update",
    "publish",
    "apply",
    "finish",
)
FIELDS = (
    "seed",
    "round",
    "query",
    "edit",
    "input",
    "bytes",
    "client_start",
    "host_start",
    "host_end",
    "client_end",
    "timeouts",
    "sleeping",
    "slot",
    "early",
    "lead",
    "swap",
    "signal",
    "lower",
    "full",
    "transaction",
)


def intervals(r):
    assert r["closed"] <= r["submit"] <= r["swapped"] <= r["sent"] <= r["applied"]
    assert r["submit"] <= r["ready"] <= r["enter"]
    assert r["sleeping"] in (0, 1)
    assert r["wait"] <= r["returned"] <= r["ready"]
    assert bool(r["wait"]) == bool(r["returned"])
    if r["timeouts"]:
        assert r["wait"] <= r["peek"] <= r["checked"] <= r["returned"]
    else:
        assert not r["peek"] and not r["checked"]
    if r["sleeping"]:
        assert r["wait"] and r["slot"] == 0
    r.update(
        before=r["submit"] - r["closed"],
        swap=r["swapped"] - r["submit"],
        signal=r["sent"] - r["swapped"],
        lower=max(0, r["ready"] - r["swapped"]),
        handoff=r["ready"] - r["submit"],
        decode=r["enter"] - r["ready"],
        other=r["read"] - r["first_ns"] - r["transfer"] - r["last_ns"],
        lead=r["submit"] - r["prepared"] if r["prepared"] else "",
    )
    assert all(r[k] >= 0 for k in STAGES)
    assert sum(r[k] for k in STAGES) == r["finished"] - r["closed"]
    return max(STAGES, key=r.get)


def analyze(root, parked):
    inspect(root, parked)
    stages = []
    late = []
    checks = []
    endpoints = defaultdict(list)
    timeouts = []
    for arm in ARMS:
        path = root / (("idle" if parked else "warm") + arm + "trace")
        groups = defaultdict(list)
        for tree in TREES:
            for case, r in join(path, tree):
                largest = intervals(r)
                for key in ("host_start", "host_end", "client_start", "client_end"):
                    endpoints[key, r[key]].append((largest, r))
                if r["timeouts"]:
                    timeouts.append(
                        (
                            arm,
                            tree,
                            case,
                            r["serial"],
                            r["timeouts"],
                            r["checked"] - r["peek"],
                            r["closed"] - r["checked"],
                            r["full"],
                        )
                    )
                if r["full"] >= 100000:
                    late.append(
                        (arm, tree, case, largest, *(r[k] for k in FIELDS + STAGES))
                    )
                for group in (
                    "all",
                    "peek" if r["timeouts"] else "no_peek",
                    "asleep" if r["sleeping"] else "active",
                    "early" if r["early"] else "other",
                    "late" if r["full"] >= 100000 else "pass",
                    tree,
                    "cpu" + str(r["host_start"]),
                ):
                    groups[group].append(r)
        for group, rows in sorted(groups.items()):
            for k in (*STAGES, "swap", "signal", "lower", "full", "transaction"):
                stages.append(
                    (
                        arm,
                        group,
                        k,
                        len(rows),
                        *timing(r[k] for r in rows),
                        max(r[k] for r in rows) / 1000,
                    )
                )
            checks.append(
                (
                    arm,
                    group,
                    len(rows),
                    *(
                        sum(r[k] != 0 for r in rows)
                        for k in ("timeouts", "sleeping", "early")
                    ),
                    sum(r["full"] >= 100000 for r in rows),
                    sum(r["handoff"] >= 30000 for r in rows),
                    sum(r["lower"] >= 30000 for r in rows),
                    sum(r["checked"] > r["closed"] for r in rows),
                    *timing(r["full"] for r in rows),
                )
            )
    write(
        root / "peeks.csv",
        "arm tree case serial timeouts last_check_ns lead_ns full_ns",
        timeouts,
    )
    cpu_rows = []
    for (key, cpu), items in sorted(endpoints.items()):
        cpu_rows.append(
            (
                key,
                cpu,
                len(items),
                sum(r["full"] >= 100000 for _, r in items),
                sum(r["lower"] >= 30000 for _, r in items),
                sum(
                    r["full"] >= 100000 and stage in ("before", "apply", "finish")
                    for stage, r in items
                ),
            )
        )
    write(
        root / "endpoints.csv",
        "endpoint cpu n misses lower_30 client_intervals",
        cpu_rows,
    )
    write(root / "late.csv", "arm tree case largest " + " ".join(FIELDS + STAGES), late)
    write(
        root / "intervals.csv",
        "arm group stage n median_us p95_us p99_us max_us",
        stages,
    )
    write(
        root / "waits.csv",
        "arm group n peek sleeping early misses handoff_30 lower_30 checked_after_close median_us p95_us p99_us",
        checks,
    )


if __name__ == "__main__":
    root = Path(sys.argv[1])
    assert read(root / "phases/programs.csv") == read(root / "burst/programs.csv")
    analyze(root / "burst", False)
    analyze(root / "phases", True)
