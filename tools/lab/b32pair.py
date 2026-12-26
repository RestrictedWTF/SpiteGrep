import hashlib
import itertools
import os
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

from b23 import write
from b29 import read
from b32 import TREES, edits, timing

ARMS = ("before", "after")
FIELDS = (
    "case",
    "seed",
    "round",
    "edit",
    "mask",
    "query",
    "input",
    "hits",
    "bytes",
    "payload",
)


def collect(dest, common, before, after, parked, arm):
    assert arm in (
        "window",
        "signal",
        "stamp",
        "client",
        "client-long",
        "reverse",
        "prime",
        "prime-reverse",
    )
    labels = ARMS[::-1] if arm in ("reverse", "prime-reverse") else ARMS
    extended = arm == "client-long"
    swap = extended or arm in ("client", "reverse")
    if swap or arm == "prime-reverse":
        arm = "prime"
    stamp = arm == "stamp"
    if stamp:
        assert before == after
        arm = "signal"
    long_idle = extended or stamp or (arm == "prime" and not swap)
    dest.mkdir(parents=True)
    if extended:
        write(
            dest / "schedule.csv", "mode rounds", [("idle" if parked else "warm", 120)]
        )
    identities = []
    with TemporaryDirectory() as tmp:
        root = Path(tmp)
        for label, variant in zip(ARMS, (before, after), strict=True):
            host, program = (common, variant) if swap else (variant, common)
            folder = root / label
            (folder / "examples").mkdir(parents=True)
            for src, rel in ((host, "catalog.exe"), (program, "examples/edits.exe")):
                target = folder / rel
                shutil.copyfile(src, target)
                buf = target.read_bytes()
                assert buf == src.read_bytes()
                identities.append(
                    (label, rel, len(buf), hashlib.sha256(buf).hexdigest())
                )
        assert (identities[0][-1] == identities[2][-1]) == (stamp or swap)
        assert (identities[1][-1] != identities[3][-1]) == swap
        write(dest / "programs.csv", "mode name bytes sha256", identities)
        if stamp:
            write(
                dest / "settings.csv",
                "mode variable value",
                [("before", "SPITE_PREFIX", "unset"), ("after", "SPITE_PREFIX", "0")],
            )
        for i, order in enumerate(itertools.permutations(TREES)):
            for j, tree in enumerate(order):
                for label in labels[:: 1 - 2 * ((i + j) % 2)]:
                    trial = dest / f"{'idle' if parked else 'warm'}{label}{i + 1}"
                    trial.mkdir(exist_ok=True)
                    env = os.environ.copy()
                    env.pop("SPITE_PREFIX", None)
                    if stamp and label == "after":
                        env["SPITE_PREFIX"] = "0"
                    with (trial / f"{tree}-{arm}.csv").open("xb") as f:
                        subprocess.run(
                            [
                                root / label / "examples/edits.exe",
                                tree,
                                arm,
                                "250" if parked else "0",
                                "36" if parked and not long_idle else "120",
                            ],
                            stdout=f,
                            check=True,
                            env=env,
                            timeout=300,
                        )
            if parked:
                break


def report(root):
    edits(root)
    rows = read(root / "programs.csv")
    assert [(r["mode"], r["name"]) for r in rows] == [
        (mode, name) for mode in ARMS for name in ("catalog.exe", "examples/edits.exe")
    ]
    stamp = (root / "settings.csv").exists()
    if stamp:
        assert read(root / "settings.csv") == [
            {"mode": m, "variable": "SPITE_PREFIX", "value": v}
            for m, v in zip(ARMS, ("unset", "0"), strict=True)
        ]
    swap = rows[1]["sha256"] != rows[3]["sha256"]
    assert not (swap and stamp)
    assert (rows[0]["sha256"] == rows[2]["sha256"]) == (stamp or swap)
    data = {k: [] for k in ARMS}
    dirs = {p.name for p in root.iterdir() if p.is_dir()}
    parked = "idlebefore1" in dirs
    prime = not swap and (root / "idlebefore1/python-prime.csv").is_file()
    prefix = "idle" if parked else "warm"
    extended = (root / "schedule.csv").is_file()
    if extended:
        assert swap and read(root / "schedule.csv") == [
            {"mode": prefix, "rounds": "120"}
        ]
    short = parked and not stamp and not prime and not extended
    runs = 1 if parked else 6
    assert dirs == {f"{prefix}{mode}{i + 1}" for i in range(runs) for mode in ARMS}
    for i in range(runs):
        paths = [root / f"{prefix}{mode}{i + 1}" for mode in ARMS]
        names = sorted(p.name for p in paths[0].glob("*.csv"))
        assert len(names) == 3 and {p.name for p in paths[1].glob("*.csv")} == set(
            names
        )
        for name in names:
            left, right = (read(p / name) for p in paths)
            assert len(left) == len(right) == (288 if short else 792)
            for a, b in zip(left, right, strict=True):
                assert a["arm"] == b["arm"]
                assert all(a[k] == b[k] for k in FIELDS)
                if int(a["round"]) >= 0:
                    data["before"].append(a)
                    data["after"].append(b)
    out = []
    for mode, all_rows in data.items():
        assert len({r["arm"] for r in all_rows}) == 1
        if swap:
            assert all(r["arm"] == "prime" for r in all_rows)
        if stamp:
            assert all(r["arm"] == "signal" for r in all_rows)
        for tree in ("all", *TREES):
            for query in ("all", "0", "1", "2"):
                selected = [
                    r
                    for r in all_rows
                    if tree in ("all", r["tree"]) and query in ("all", r["query"])
                ]
                assert len(selected) == (
                    648 if short else 2160 if parked else 12960
                ) // 3 ** ((tree != "all") + (query != "all"))
                for clock in ("full", "write_close", "transaction"):
                    values = [int(r[clock + "_ns"]) for r in selected]
                    out.append(
                        (
                            mode,
                            tree,
                            query,
                            clock,
                            len(values),
                            *timing(values),
                            sum(v >= 100000 for v in values),
                            max(values) / 1000,
                        )
                    )
    write(
        root / "pooled.csv",
        "mode tree query clock n median_us p95_us p99_us misses max_us",
        out,
    )


if __name__ == "__main__":
    root = Path(sys.argv[1]).resolve()
    if len(sys.argv) == 7:
        assert sys.argv[2] in ("warm", "idle")
        collect(
            root,
            *(Path(arg).resolve() for arg in sys.argv[4:]),
            sys.argv[2] == "idle",
            sys.argv[3],
        )
    else:
        assert len(sys.argv) == 2
    report(root)
