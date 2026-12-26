import hashlib
import math
import os
import statistics
import subprocess
import sys
import time
from collections import defaultdict
from pathlib import Path

import b12
import b23
import b28
from b29 import read

QUERIES = {
    "cpython": (
        "PyErr_NoSuchSymbol_SG",
        "PyErr_SetExcInfo",
        "PyErr_SetString",
        "PyErr_SetString|PyErr_Format",
    ),
    "blood": ("BirNoSuchSymbolSG", "BirWire", "BirInst", "BirInst|BirBlock"),
}
CASES = ("absent", "rare", "symbol", "pair")
FRESH = (
    "literal",
    "regex_null",
    "tree_serial",
    "tree_default",
    "compiler_pipe",
    "cpy_lines",
    "glob",
)
N = 64


def answers(tree):
    root = Path("target/b10") / tree
    docs = sorted(
        (str(p.relative_to(root)).encode(), p.read_bytes())
        for p in root.rglob("*")
        if p.is_file() and not any(s.startswith(".") for s in p.relative_to(root).parts)
    )
    assert len(docs) == (3196 if tree == "cpython" else 6228)
    out = []
    for case, pattern in zip(CASES, QUERIES[tree], strict=True):
        keys = pattern.encode().split(b"|")
        found = [
            name + b":" + line + b"\n"
            for name, data in docs
            if any(k in data for k in keys)
            for line in data.split(b"\n")
            if any(k in line for k in keys)
        ]
        for mode in ("count", "lines"):
            body = b"".join(found) if mode == "lines" else b""
            out.append((case, mode, f"{mode}\t{pattern}\n".encode(), len(found), body))
    return out


def pipe(out, exe):
    timings = []
    launches = []
    for tree in QUERIES:
        requests = answers(tree)
        archive = Path(f"target/b29/{tree}-16/index.sgx")
        for turn in range(2):
            children = {}
            try:
                for arm in ("rows", "words")[:: 1 - 2 * turn]:
                    start = time.perf_counter_ns()
                    child = subprocess.Popen(
                        [exe, "snapshot-session", archive, arm],
                        stdin=subprocess.PIPE,
                        stdout=subprocess.PIPE,
                    )
                    children[arm] = child
                    assert child.stdout.readline() == b"ready\n"
                    launches.append((tree, arm, turn, time.perf_counter_ns() - start))
                for i in range(-4, N):
                    for j in range(len(requests)):
                        case, mode, msg, hits, body = requests[
                            (j * 3 + i) % len(requests)
                        ]
                        for slot, arm in enumerate(
                            ("rows", "words")[:: 1 - 2 * ((i + turn + j // 2) % 2)]
                        ):
                            child = children[arm]
                            start = time.perf_counter_ns()
                            child.stdin.write(msg)
                            child.stdin.flush()
                            n, size = map(int, child.stdout.readline().split())
                            data = child.stdout.read(size)
                            t = time.perf_counter_ns() - start
                            assert (n, size, data) == (hits, len(body), body)
                            timings.append(
                                (tree, case, mode, arm, turn, i, slot, n, size, t)
                            )
                for child in children.values():
                    child.stdin.write(b"quit\n")
                    child.stdin.close()
                    assert child.wait(timeout=15) == 0
                    child.stdout.close()
            finally:
                for child in children.values():
                    if child.poll() is None:
                        child.kill()
                        child.wait()
            print("pipe", tree, turn, flush=True)
    b23.write(
        out / "pipe.csv", "tree case mode arm pass round slot hits bytes ns", timings
    )
    b23.write(out / "open.csv", "tree arm pass ns", launches)


def cli(out, programs):
    os.environ["BGREP_NO_CACHE"] = "1"
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    expected = b23.reference([c for c in FRESH if c not in b12.CASES])
    expected.update(b12.prepare())
    samples = []
    for turn in range(2):
        for case in FRESH[:: 1 - 2 * turn]:
            for i in range(-2, 32):
                for slot, arm in enumerate(("b28", "b31")[:: 1 - 2 * ((i + turn) % 2)]):
                    t = b28.launch(programs[arm], case, expected[case], i < 0)
                    samples.append(("cli", case, "launch", arm, turn, i, slot, t))
            for arm in ("b28", "b31"):
                b28.launch(programs[arm], case, expected[case], True)
            print("cli", case, turn, flush=True)
    b23.write(out / "cli.csv", "tree case mode arm pass round slot ns", samples)


def report(out):
    summary = []
    for kind, n in [("pipe", N), ("cli", 32)]:
        groups = defaultdict(dict)
        for row in read(out / f"{kind}.csv"):
            i = int(row["round"])
            if i < 0:
                continue
            key = tuple(row[s] for s in ("tree", "case", "mode", "arm"))
            sample = (int(row["pass"]), i)
            assert sample not in groups[key]
            groups[key][sample] = (int(row["ns"]), int(row["slot"]))
        assert len(groups) == (32 if kind == "pipe" else len(FRESH) * 2)
        for key, group in groups.items():
            assert set(group) == {(p, i) for p in (0, 1) for i in range(n)}
            assert sum(slot for _, slot in group.values()) == n
            times = sorted(t for t, _ in group.values())
            summary.append(
                (
                    *key,
                    len(times),
                    statistics.median(times) / 1000,
                    times[math.ceil(0.95 * len(times)) - 1] / 1000,
                    times[math.ceil(0.99 * len(times)) - 1] / 1000,
                    sum(t < 100000 for t in times),
                )
            )
    b23.write(
        out / "host.csv",
        "tree case mode arm samples median_us p95_us p99_us under_100us",
        summary,
    )


if __name__ == "__main__":
    root = Path(sys.argv[1])
    if len(sys.argv) > 2:
        programs = dict(
            zip(("catalog", "b28", "b31"), map(Path, sys.argv[2:]), strict=True)
        )
        programs = {k: p.resolve() for k, p in programs.items()}
        root.mkdir(exist_ok=True, parents=True)
        b23.write(
            root / "programs.csv",
            "arm sha256 bytes",
            [
                (k, hashlib.sha256(p.read_bytes()).hexdigest(), p.stat().st_size)
                for k, p in programs.items()
            ],
        )
        pipe(root, programs["catalog"])
        cli(root, programs)
    report(root)
