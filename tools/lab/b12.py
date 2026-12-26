import csv
import hashlib
import json
import os
import re
import statistics
import subprocess as sp
import sys
import time
import zipfile
from contextlib import nullcontext
from pathlib import Path

from baseline import DIGEST, PATTERNS, corpus
from host import affinity, mask

ROOT = Path("target/b12")
RELEASE = Path("target/release")
SOURCE = "2d107f137191b2c89b36998034017627a48fbf34"
RECEIPT = "954f9f6a31d475bff5c98474999e8f5384006b67273a52593990503f848f0321"
CASES = {
    "literal": (["--no-config", "-j1", "-c", "ERROR", "log50m.txt"], False, 200),
    "regex_pipe": (["-j1", PATTERNS["R"], "log50m.txt"], True, 20),
    "compiler_pipe": (["-j1", "-n", "pub fn", "compiler"], True, 24),
    "tree_default": (["-c", "NEEDLE_A", "tree"], False, 20),
    "regex_null": (["--no-config", "-j1", PATTERNS["R"], "log50m.txt"], False, 20),
    "tree_serial": (["--no-config", "-j1", "-c", "NEEDLE_A", "tree"], False, 10),
}
ARMS = ["bgrep", "rg14", "rg16", "B11", "B12"]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def place(p, b):
    if not p.exists():
        p.parent.mkdir(parents=True, exist_ok=True)
        with p.open("xb") as f:
            f.write(b)
    if p.read_bytes() != b:
        raise ValueError(p)


def prepare():
    receipt = (ROOT / "receipt.json").read_bytes()
    if digest(receipt) != RECEIPT:
        raise ValueError("unexpected upstream receipt")
    j = json.loads(receipt)
    if j["corpus"]["artifacts"][0]["sha256"] != DIGEST:
        raise ValueError("log receipt")
    path = ROOT / "log50m.txt"
    if not path.exists():
        corpus(path)
    log = path.read_bytes()
    if digest(log) != DIGEST:
        raise ValueError(path)
    lines = log.splitlines(keepends=True)
    rule = re.compile(PATTERNS["R"].encode())
    regex = b"".join(line for line in lines if rule.search(line))
    count = str(sum(b"ERROR" in line for line in lines)).encode() + b"\n"
    tree = []
    ext = ["log"] * 4 + ["txt"] * 3 + ["blood"] * 2 + ["json"]
    for i in range(10000):
        p = Path("tree") / f"d{i // 100:02}" / f"file_{i % 100:03}.{ext[i % 10]}"
        line = (
            f"alpha beta gamma delta {i}\n"
            if i % 37
            else f"alpha beta gamma\nNEEDLE_A file {i}\n"
        )
        place(ROOT / p, line.encode())
        if i % 37 == 0:
            tree.append(str(p).encode() + b":1")
    numbered = []
    files = 0
    size = 0
    with zipfile.ZipFile(ROOT / "source.zip") as z:
        prefix = f"blood-{SOURCE}/compiler/"
        for name in z.namelist():
            if not name.startswith(prefix) or name.endswith("/"):
                continue
            p = Path(name.split("/", 1)[1])
            if p.is_absolute() or ".." in p.parts or p.parts[0] != "compiler":
                raise ValueError(name)
            data = z.read(name)
            place(ROOT / p, data)
            files += 1
            size += len(data)
            for n, line in enumerate(data.split(b"\n"), 1):
                if b"pub fn" in line:
                    numbered.append(f"{p}:{n}:".encode() + line)
    for base, expected in [("compiler", files), ("tree", 10000)]:
        if sum(p.is_file() for p in (ROOT / base).rglob("*")) != expected:
            raise ValueError(base)
    normalized = b"".join(
        sorted(
            line.split(b":", 1)[0].replace(b"\\", b"/")
            + b":"
            + line.split(b":", 1)[1]
            + b"\n"
            for line in numbered
        )
    )
    if (files, size, len(numbered), digest(normalized)) != (
        2113,
        79887877,
        10814,
        "21dd80df893c821f7e88601aee776a6f165d8be3ee0b123a48636371b78425c2",
    ):
        raise ValueError("compiler proxy mismatch")
    return {
        "regex_pipe": regex,
        "regex_null": regex,
        "compiler_pipe": sorted(numbered),
        "tree_default": sorted(tree),
        "tree_serial": sorted(tree),
        "literal": count,
    }


def schedule():
    for suite, order in enumerate([list(CASES), list(reversed(CASES))]):
        for name in order:
            arms = [a for a in ARMS if name != "compiler_pipe" or a != "B11"]
            n = CASES[name][2]
            for i in range(-3, n):
                shift = (i // 2) % len(arms)
                cycle = arms[shift:] + arms[:shift]
                if (i % 2) ^ suite:
                    cycle.reverse()
                yield suite, name, i, cycle


def run(exe, name, expected, verify):
    args, pipe, _ = CASES[name]
    serial = "-j1" in args
    with affinity(8) if serial else nullcontext():
        start = time.perf_counter_ns()
        proc = sp.Popen(
            [exe, *args],
            cwd=ROOT,
            stdin=sp.DEVNULL,
            stdout=sp.PIPE if pipe or verify else sp.DEVNULL,
            stderr=sp.PIPE if verify else sp.DEVNULL,
        )
    with proc:
        if serial and mask(int(proc._handle)) != 256:
            raise ValueError("affinity")
        out, err = proc.communicate(timeout=30)
        ns = time.perf_counter_ns() - start
        if proc.returncode or err:
            raise ValueError((exe, name, proc.returncode, err))
        if out is not None:
            actual = (
                sorted(out.removesuffix(b"\n").split(b"\n"))
                if isinstance(expected, list)
                else out
            )
            if actual != expected:
                raise ValueError((exe, name, len(out), out[:90]))
    return ns


def bench():
    os.environ["BGREP_NO_CACHE"] = "1"
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    expected = prepare()
    apps = dict(
        zip(
            ARMS,
            [
                Path(p).resolve()
                for p in [
                    *sys.argv[1:],
                    ROOT / "spitegrep.exe",
                    RELEASE / "spitegrep.exe",
                ]
            ],
            strict=True,
        )
    )
    with (ROOT / "programs.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["arm", "version", "bytes", "sha256"])
        for arm, p in {
            **apps,
            "launcher": RELEASE / "launch.exe",
            "profile": ROOT / "profile.exe",
        }.items():
            b = p.read_bytes()
            version = (
                sp.check_output([p, "--version"]).decode().splitlines()[0]
                if arm != "launcher"
                else "launcher"
            )
            w.writerow([arm, version, len(b), digest(b)])
    with (ROOT / "fresh.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["suite", "case", "round", "slot", "arm", "ns"])
        for suite, name, i, cycle in schedule():
            if i == -3:
                values = {arm: [] for arm in cycle}
                for arm in cycle:
                    run(apps[arm], name, expected[name], True)
            for slot, arm in enumerate(cycle):
                ns = run(apps[arm], name, expected[name], False)
                w.writerow([suite, name, i, slot, arm, ns])
                if i >= 0:
                    values[arm].append(ns)
            if i + 1 == CASES[name][2]:
                for arm in cycle:
                    run(apps[arm], name, expected[name], True)
                f.flush()
                print(
                    suite,
                    name,
                    {
                        a: round(statistics.median(v) / 1e6, 3)
                        for a, v in values.items()
                    },
                    flush=True,
                )


if __name__ == "__main__":
    bench()
