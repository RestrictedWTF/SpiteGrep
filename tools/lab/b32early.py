import sys
from collections import Counter
from pathlib import Path

from b23 import write
from b29 import read
from b32 import timing
from b32trace import join


def analyze(base):
    topo = read(base / "cpus.csv")
    classes = {int(r["cpu"]): int(r["efficiency"]) for r in topo}
    assert len(set(classes.values())) == 2
    slow = min(classes.values())
    reference = {}
    results = []
    stages = []
    for mode in ("fallback", "shadow", "guard", "next", "nextguard"):
        trial = base / f"idle{mode}trace"
        records = []
        for case, r in join(trial, "cpython", guarded=mode.endswith("guard")):
            key = (case, r["seed"], r["round"])
            answer = tuple(
                r[k] for k in ("query", "mask", "hits", "bytes", "payload", "input")
            )
            assert reference.setdefault(key, answer) == answer
            assert r["collected"] <= r["prepared"] <= r["enter"]
            assert bool(r["callbacks"]) == bool(r["prepared"])
            assert r["attempts"] >= 0
            assert r["candidate"] in (
                (0,)
                if mode == "fallback"
                else (0, 1, 3)
                if mode.endswith("guard")
                else (0, 1, 2)
            )
            if r["candidate"]:
                assert r["attempts"] > 0
            r.update(
                case=case,
                prepare=r["prepared"] - r["collected"],
                spill=max(0, r["prepared"] - max(r["collected"], r["closed"])),
                delivery=r["finished"] - r["published"],
                efficiency=classes[r["host_start"]] == slow,
            )
            assert r["spill"] <= r["dispatch"]
            records.append(r)
        assert len(records) == len(reference) == 216
        for group in ("all", "accepted", "fallback", "hot", "mixed", "resize"):
            sample = [
                r
                for r in records
                if group
                in ("all", r["case"], "accepted" if r["candidate"] >= 2 else "fallback")
            ]
            if not sample:
                continue
            n = len(sample)
            counts = Counter(r["candidate"] for r in sample)
            results.append(
                (
                    mode,
                    group,
                    n,
                    sum(r["efficiency"] for r in sample),
                    sum(r["attempts"] for r in sample),
                    counts[2],
                    counts[3],
                    sum(r["spill"] > 0 for r in sample),
                    sum(r["full"] >= 100000 for r in sample),
                    *timing(r["full"] for r in sample),
                    timing(r["transaction"] for r in sample)[2],
                )
            )
            for field in (
                "save",
                "prepare",
                "spill",
                "dispatch",
                "read",
                "compare",
                "update",
                "delivery",
                "full",
                "transaction",
            ):
                stages.append(
                    (mode, group, n, field, *timing(r[field] for r in sample))
                )
    write(
        base / "results.csv",
        "variant group n efficiency attempts verified reused spill misses median_us p95_us p99_us transaction_p99_us",
        results,
    )
    write(base / "stages.csv", "variant group n stage median_us p95_us p99_us", stages)


if __name__ == "__main__":
    analyze(Path(sys.argv[1]))
