import sys
from pathlib import Path

from b23 import write
from b29 import read
from b32 import CASES, TREES, timing
from b32cycles import validate
from b32trace import join

LIMIT = 100_000
CHECKPOINTS = ("published", "stage_end", "observed", "applied")
BUCKETS = ("both", "host", "staging", "observe", "apply", "remaining")


def classify(r):
    if r["full"] < LIMIT:
        return "ok"
    cutoff = r["closed"] + LIMIT
    host = r["published"] >= cutoff
    staging = r["stage_end"] >= cutoff
    if host or staging:
        return "both" if host and staging else "host" if host else "staging"
    if r["observed"] >= cutoff:
        return "observe"
    if r["applied"] >= cutoff:
        return "apply"
    return "remaining"


def check():
    row = dict.fromkeys(CHECKPOINTS, 1234)
    row.update(closed=1234, full=LIMIT)
    for mask, bucket in enumerate(("remaining", "host", "staging", "both")):
        changed = dict(row)
        for i, k in enumerate(CHECKPOINTS[:2]):
            if mask & (1 << i):
                changed[k] += LIMIT
        if mask:
            changed["observed"] = changed["applied"] = row["closed"] + LIMIT
        assert classify(changed) == bucket
    for k, bucket in (("applied", "apply"), ("observed", "observe")):
        row[k] += LIMIT
        assert classify(row) == bucket
    row["full"] -= 1
    assert classify(row) == "ok"


def summarize(data):
    misses = sum(r["full"] >= LIMIT for r in data)
    counts = [sum(r["bucket"] == k for r in data) for k in BUCKETS]
    assert sum(counts) == misses
    return (
        len(data),
        misses,
        *counts,
        *(timing(r[k] - r["closed"] for r in data)[2] for k in CHECKPOINTS),
        timing(r["full"] for r in data)[2],
    )


def report(root, *, history=False):
    check()
    totals, late, pages = [], [], []
    for mode in ("warm", "idle"):
        for label in ("pilot", "dispatch") if history else ("before", "after"):
            folder = (
                root.parent / "cycles" / label / f"{mode}trace"
                if history
                else root / "phases" / mode / f"{mode}{label}trace"
            )
            n = 72 if mode == "idle" and not history else 240
            data = []
            for tree in TREES:
                assert all(
                    r["arm"] == "prime" for r in read(folder / f"{tree}.client.csv")
                )
                for case, r in join(folder, tree):
                    longest = validate(r)
                    r.update(bucket=classify(r), tree=tree, case=case)
                    data.append(r)
                    if label == "after":
                        reverse = r["reverse_pages"]
                        forward = r["forward_pages"]
                        assert 0 <= reverse + forward <= 64 * r["callbacks"]
                        if reverse:
                            assert r["probe"] and r["parked_breaks"] and r["wakes"]
                        if r["probe"] and r["callbacks"] == 1:
                            assert not forward
                    if r["bucket"] != "ok":
                        late.append(
                            (
                                mode,
                                label,
                                tree,
                                case,
                                r["serial"],
                                r["edit"],
                                r["query"],
                                r["bucket"],
                                longest,
                                *(r[k] - r["closed"] for k in CHECKPOINTS),
                                r["full"],
                                r["staged"],
                                r["kept"],
                                r["bytes"],
                            )
                        )
            assert len(data) == 9 * n
            totals.append((mode, label, "all", "all", *summarize(data)))
            for tree in TREES:
                for case in CASES:
                    selected = [
                        r for r in data if (r["tree"], r["case"]) == (tree, case)
                    ]
                    assert len(selected) == n
                    totals.append((mode, label, tree, case, *summarize(selected)))
                    if label == "after":
                        pages.append(
                            (
                                mode,
                                tree,
                                case,
                                n,
                                *(
                                    sum(r[k] > 0 for r in selected)
                                    for k in (
                                        "parked_breaks",
                                        "probe",
                                        "reverse_pages",
                                        "forward_pages",
                                    )
                                ),
                                sum(
                                    not r["reverse_pages"] and not r["forward_pages"]
                                    for r in selected
                                ),
                                sum(r["reverse_pages"] for r in selected),
                                sum(r["forward_pages"] for r in selected),
                            )
                        )
    dest = root / ("history" if history else "phases")
    dest.mkdir(exist_ok=True)
    header = "mode build tree case "
    write(
        dest / "deadlines.csv",
        header
        + "n misses "
        + " ".join(BUCKETS)
        + " host_p99_us stage_p99_us observed_p99_us applied_p99_us full_p99_us",
        totals,
    )
    write(
        dest / "crossings.csv",
        header
        + "serial edit query bucket longest host_ns stage_ns observed_ns applied_ns full_ns staged kept bytes",
        late,
    )
    if pages:
        write(
            dest / "pages.csv",
            "mode tree case n breaks probes reversed forward neither reverse_pages forward_pages",
            pages,
        )


if __name__ == "__main__":
    base = Path(sys.argv[1])
    report(base, history=True)
    report(base)
