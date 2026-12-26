import ctypes
import struct
import sys
from pathlib import Path

from b23 import write
from b29 import read
from b32 import TREES, timing
from b32trace import join, summarize


def capture(path):
    system = ctypes.WinDLL("kernel32", use_last_error=True)
    length = ctypes.c_uint32()
    query = system.GetSystemCpuSetInformation
    query(None, 0, ctypes.byref(length), None, 0)
    assert length.value
    buf = ctypes.create_string_buffer(length.value)
    if not query(buf, len(buf), ctypes.byref(length), None, 0):
        raise ctypes.WinError(ctypes.get_last_error())
    pos = 0
    records = []
    while pos < length.value:
        size, kind = struct.unpack_from("<II", buf, pos)
        assert 8 <= size <= length.value - pos
        if kind == 0:
            assert size >= 19
            group, cpu, core, _, _, efficiency = struct.unpack_from(
                "<HBBBBB", buf, pos + 12
            )
            records.append((group, cpu, core, efficiency))
        pos += size
    assert records and all(r[0] == 0 for r in records)
    write(path, "group cpu core efficiency", records)


def analyze(base):
    topology = read(base / "cpus.csv")
    assert all(int(r["group"]) == 0 for r in topology)
    classes = {int(r["cpu"]): int(r["efficiency"]) for r in topology}
    assert len(classes) == len(topology) and len(set(classes.values())) == 2
    fast = max(classes.values())
    observations = []
    stage_rows = []
    reference = {}
    for trial in sorted(base.glob("idle*trace")):
        rows = []
        for tree in TREES:
            records = list(join(trial, tree))
            assert len(records) == 216
            for case, r in records:
                key = (tree, case, r["seed"], r["round"])
                expected = (r["hits"], r["bytes"], r["query"], r["mask"])
                assert reference.setdefault(key, expected) == expected
                assert all(
                    r[k] in classes
                    for k in ("host_start", "host_end", "client_start", "client_end")
                )
                r["entry"] = "P" if classes[r["host_start"]] == fast else "E"
                r["window"] = "early" if r["early"] else "other"
                r["status"] = "late" if r["full"] >= 100000 else "pass"
                r["file_overhead"] = r["read"] - r["transfer"]
                r["host"] = r["published"] - r["enter"]
                r["delivery"] = r["finished"] - r["published"]
                rows.append(r)
        for entry in ("all", "P", "E"):
            for window in ("all", "early", "other"):
                for status in ("all", "pass", "late"):
                    group = [
                        r
                        for r in rows
                        if entry in ("all", r["entry"])
                        and window in ("all", r["window"])
                        and status in ("all", r["status"])
                    ]
                    if not group:
                        continue
                    head = (trial.name, entry, window, status, len(group))
                    observations.append(
                        (
                            *head,
                            sum(r["early"] for r in group),
                            sum(r["status"] == "late" for r in group),
                            sum(r["host_start"] != r["host_end"] for r in group),
                            *timing(r["full"] for r in group),
                        )
                    )
                    for metric in (
                        "dispatch",
                        "drain",
                        "read",
                        "file_overhead",
                        "transfer",
                        "compare",
                        "update",
                        "host",
                        "delivery",
                        "transaction",
                    ):
                        stage_rows.append(
                            (*head, metric, *timing(r[metric] for r in group))
                        )
    assert observations
    keys = "trial entry window status n "
    write(
        base / "groups.csv",
        keys + "early misses different_host_cpu median_us p95_us p99_us",
        observations,
    )
    write(base / "segments.csv", keys + "metric median_us p95_us p99_us", stage_rows)


if __name__ == "__main__":
    root = Path(sys.argv[1])
    if sys.argv[2:] == ["--capture"]:
        capture(root / "cpus.csv")
    else:
        assert len(sys.argv) == 2
        analyze(root)
        summarize(root)
