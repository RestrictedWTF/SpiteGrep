import sys
from pathlib import Path

import b13
import b14
import b15
from b12 import RELEASE
from b12stats import rows

ROOT = Path("target/b16")
ARMS = {
    "B15": ("B15", "idle-park", 14),
    "strict": ("B16", "idle-split-disk", 14),
    "retain": ("B16", "idle-split-retain", 14),
    "eager": ("B16", "idle-split-eager", 14),
    "watch": ("B16", "idle-split", 14),
    "B15editor": ("B15", "idle-editor", 14),
    "editor": ("B16", "idle-split-editor", 14),
    "watch_profile": ("profile", "idle-split", 14),
    "editor_profile": ("profile", "idle-split-editor", 14),
}
PROGRAMS = {
    "B15": ROOT / "spitegrep.exe",
    "B16": RELEASE / "spitegrep.exe",
    "profile": ROOT / "profile.exe",
    "launcher": RELEASE / "launch.exe",
}


def plan(arms=ARMS):
    yield from b13.plan(arms, (1601, 1602))


def summarize(root):
    b15.summarize(root, plan, ARMS)
    for arm, metric in [("watch", "total_p95_us"), ("editor", "total_p99_us")]:
        for seed in ("1601", "1602", "all"):
            data = [
                r for r in rows(root, "cells") if r["arm"] == arm and r["seed"] == seed
            ]
            values = [float(r[metric]) for r in data]
            if len(values) != 9:
                raise ValueError(data)
            print(
                arm,
                seed,
                metric,
                sum(v < 100 for v in values),
                min(values),
                max(values),
            )


if __name__ == "__main__":
    if sys.argv[1] == "run":
        b14.campaign(
            ROOT,
            ARMS,
            PROGRAMS,
            {"B15": "0.15.0", "B16": "0.16.0", "profile": "0.16.0"},
            plan,
        )
        summarize(ROOT)
    else:
        summarize(Path(sys.argv[1]))
