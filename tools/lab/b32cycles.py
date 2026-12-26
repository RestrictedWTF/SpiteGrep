import os
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from statistics import median

from b23 import write
from b29 import read
from b32 import CASES, TREES, timing
from b32cores import capture
from b32handoff import STAGES, intervals
from b32pair import FIELDS as MATCH
from b32prepare import programs
from b32trace import join

PARTS = tuple(k for k in STAGES if k != "apply") + ("overrun", "observe", "patch")
PAIRS = (
    ("full", "client_cycles", "client_end"),
    ("handler", "host_cycles", "host_start"),
    ("read", "read_cycles", "host_start"),
    ("finish", "finish_cycles", "client_end"),
)
FIELDS = (
    "serial",
    "query",
    "edit",
    "input",
    "bytes",
    "staged",
    "kept",
    "host_start",
    "host_end",
    "client_start",
    "client_end",
    "sleeping",
    "client_waited",
    "lead",
    "success",
    "prep_overlap",
    "prep_switches",
    "host_switches",
    "client_switches",
    "full_low",
    "handler_low",
    "read_low",
    "finish_low",
    "full",
    "handler",
    "read",
    "transaction",
    *(c for _, c, _ in PAIRS),
    *PARTS,
)


def collect(root, release):
    root.mkdir(parents=True)
    capture(root / "cpus.csv")
    programs(root, release)
    for mode in ("warm", "idle"):
        trial = root / (mode + "trace")
        trial.mkdir()
        for tree in TREES:
            env = dict(
                os.environ,
                SPITE_CATALOG_TIMELINE=str((trial / f"{tree}.host.csv").resolve()),
            )
            with (trial / f"{tree}.client.csv").open("xb") as f:
                subprocess.run(
                    [
                        release / "examples/edits.exe",
                        tree,
                        "prime",
                        "250" if mode == "idle" else "0",
                        "120",
                    ],
                    env=env,
                    stdout=f,
                    check=True,
                    timeout=300,
                )
            rows = [r for _, r in join(trial, tree)]
            for r in rows:
                validate(r)
            assert len(rows) == 720
            print(
                mode,
                tree,
                len(rows),
                sum(r["full"] >= 100000 for r in rows),
                flush=True,
            )


def validate(r):
    intervals(r)
    assert r["sent"] <= r["stage_end"] <= r["observed"] <= r["applied"]
    assert r["published"] <= r["observed"]
    assert r["client_waited"] in (0, 1)
    assert r["host_cycles"] >= r["read_cycles"] > 0
    assert r["client_cycles"] >= r["finish_cycles"] > 0

    assert not r["prepared"] or r["collected"] <= r["prepared"] <= r["ready"]
    r.update(
        prep_overlap=max(0, r["prepared"] - r["submit"]),
        handler=r["published"] - r["enter"],
        overrun=max(0, r["stage_end"] - r["published"]),
        observe=r["observed"] - max(r["stage_end"], r["published"]),
        patch=r["applied"] - r["observed"],
    )
    assert sum(r[k] for k in PARTS) == r["finished"] - r["closed"]
    return max(PARTS, key=r.get)


def rate_rows(rows, mode, cpus):
    rates = []
    for clock, cycles, endpoint in PAIRS:
        eligible = [r for r in rows if r[clock] >= 5000]
        assert eligible
        typical = median(r[cycles] / r[clock] for r in eligible)
        for r in rows:
            r[clock + "_low"] = (
                int(r[cycles] / r[clock] < typical / 2) if r[clock] >= 5000 else ""
            )
        groups = defaultdict(list)
        groups["all"] = rows
        for r in rows:
            cpu = r[endpoint]
            groups[cpu].append(r)
            groups[f"class_{cpus[cpu]}"].append(r)
        for cpu, selected in groups.items():
            sample = [r for r in selected if r[clock] >= 5000]
            low = [r for r in sample if r[clock + "_low"]]
            rates.append(
                (
                    mode,
                    clock,
                    endpoint,
                    cpu,
                    len(selected),
                    len(sample),
                    round(typical, 4),
                    len(low),
                    sum(r["full"] >= 100000 for r in low),
                    sum(r["full"] >= 100000 for r in selected),
                    sum(r[clock] >= 30000 for r in selected),
                    sum(r[clock] >= 30000 for r in low),
                )
            )
    return rates


def switch_rows(rows, mode):
    switches = []
    for clock, counter, flag in (
        ("full", "client_switches", "full_low"),
        ("handler", "host_switches", "handler_low"),
        ("read", "host_switches", "read_low"),
        ("finish", "client_switches", "finish_low"),
        ("handoff", "prep_switches", None),
    ):
        selected = [
            r
            for r in rows
            if clock != "handoff" or r["saving"] <= r["prepared"] <= r["submit"]
        ]
        for name, values in (
            ("all", selected),
            ("miss", [r for r in selected if r["full"] >= 100000]),
            ("slow", [r for r in selected if r[clock] >= 30000]),
            ("low", [r for r in selected if flag and r[flag] == 1]),
        ):
            if flag is None and name == "low":
                continue
            switches.append(
                (
                    mode,
                    clock,
                    counter,
                    name,
                    len(values),
                    sum(r[counter] > 0 for r in values),
                    sum(r[counter] for r in values),
                    sum(r["full"] >= 100000 and r[counter] == 0 for r in values),
                )
            )
    return switches


def summarize(root):
    cpus = {int(r["cpu"]): int(r["efficiency"]) for r in read(root / "cpus.csv")}
    stages = []
    late = []
    rates = []
    totals = []
    switches = []
    counted = set()
    workloads = []
    file_rows = []
    reference = {}
    for mode in ("warm", "idle"):
        trial = root / (mode + "trace")
        groups = defaultdict(list)
        for tree in TREES:
            assert all(r["arm"] == "prime" for r in read(trial / f"{tree}.client.csv"))
            for case, r in join(trial, tree):
                dims = tuple(r[k] for k in MATCH if k != "case")
                assert reference.setdefault((tree, case, r["serial"]), dims) == dims
                observed = (
                    "host_switches" in r,
                    "client_switches" in r,
                    "prep_switches" in r,
                )
                assert len(set(observed)) == 1
                counted.add(observed[0])
                if observed[0]:
                    assert r["prepared"] or r["prep_switches"] == 0
                    assert all(
                        0 <= r[k] < 2**32
                        for k in ("host_switches", "client_switches", "prep_switches")
                    )
                groups[tree, case].append(r)
                r["largest"] = validate(r)
                for k in ("host_start", "host_end", "client_start", "client_end"):
                    assert r[k] in cpus
                if r["full"] >= 100000:
                    late.append((mode, tree, case, r))
                groups[tree].append(r)
                groups["all"].append(r)
        for tree in (*TREES, "all"):
            rows = groups[tree]
            assert len(rows) == (2160 if tree == "all" else 720)
            if tree != "all":
                for case in CASES:
                    sample = groups[tree, case]
                    assert len(sample) == 240
                    for clock in ("full", "transaction"):
                        workloads.append(
                            (
                                mode,
                                tree,
                                case,
                                clock,
                                len(sample),
                                *timing(r[clock] for r in sample),
                                sum(r[clock] >= 100000 for r in sample),
                                max(r[clock] for r in sample) / 1000,
                            )
                        )
            for k in (*PARTS, "apply", "handler", "read", "full", "transaction"):
                stages.append(
                    (
                        mode,
                        tree,
                        k,
                        len(rows),
                        *timing(r[k] for r in rows),
                        max(r[k] for r in rows) / 1000,
                    )
                )
        rows = groups["all"]
        for field in ("class", "edit"):
            sets = defaultdict(list)
            for r in rows:
                group = cpus[r["host_start"]] if field == "class" else r["edit"]
                sets[group].append(r)
            for group, subset in sorted(sets.items()):
                file_rows.append(
                    (
                        mode,
                        field,
                        group,
                        len(subset),
                        min(r["input"] for r in subset),
                        max(r["input"] for r in subset),
                        *timing(r["read"] for r in subset),
                        *timing(r["transfer"] for r in subset),
                        sum(r["full"] >= 100000 for r in subset),
                        sum(
                            r["full"] >= 100000 and r["largest"] == "transfer"
                            for r in subset
                        ),
                    )
                )
        rates.extend(rate_rows(rows, mode, cpus))
        assert len(counted) == 1
        if True in counted:
            switches.extend(switch_rows(rows, mode))
        for query in ("all", 0, 1, 2):
            selected = [r for r in rows if query in ("all", r["query"])]
            misses = [r for r in selected if r["full"] >= 100000]
            totals.append(
                (
                    mode,
                    query,
                    len(selected),
                    *timing(r["full"] for r in selected),
                    len(misses),
                    sum(r["client_waited"] for r in selected),
                    sum(r["client_waited"] for r in misses),
                    sum(r["client_end"] != r["client_start"] for r in selected),
                    sum(r["host_end"] != r["host_start"] for r in selected),
                    sum(r["full_low"] == 1 or r["handler_low"] == 1 for r in misses),
                    sum(r["largest"] == "handoff" for r in misses),
                    sum(r["prep_overlap"] > 0 for r in selected),
                    sum(r["prep_overlap"] > 0 for r in misses),
                    sum(r["sleeping"] for r in selected),
                    sum(r["sleeping"] for r in misses),
                )
            )
    assert len(reference) == 2160
    write(
        root / "files.csv",
        "mode by key n min_bytes max_bytes read_us read_p95_us read_p99_us transfer_us transfer_p95_us transfer_p99_us misses transfer_longest_misses",
        file_rows,
    )
    if switches:
        write(
            root / "switches.csv",
            "mode clock counter group_name n switched switches misses_without_switch",
            switches,
        )
    write(
        root / "workloads.csv",
        "mode tree case clock n median_us p95_us p99_us misses max_us",
        workloads,
    )
    write(
        root / "late.csv",
        "mode tree case largest " + " ".join(FIELDS),
        (
            (m, t, c, r["largest"], *(r.get(k, "") for k in FIELDS))
            for m, t, c, r in late
        ),
    )
    write(
        root / "stages.csv", "mode tree stage n median_us p95_us p99_us max_us", stages
    )
    write(
        root / "rates.csv",
        "mode clock endpoint cpu n eligible median_cycles_per_ns low low_misses misses over_30 low_over_30",
        rates,
    )
    write(
        root / "totals.csv",
        "mode query n median_us p95_us p99_us misses waited waited_misses client_moved host_moved low_misses handoff_misses prep_overlaps prep_misses sleeping sleeping_misses",
        totals,
    )


if __name__ == "__main__":
    assert len(sys.argv) in (2, 3)
    root = Path(sys.argv[1])
    if len(sys.argv) == 3:
        collect(root, Path(sys.argv[2]))
    summarize(root)
