import csv
import hashlib
import math
import os
import shutil
import subprocess as sp
import sys
import time
from pathlib import Path
from statistics import median

OUT = Path("target/b22")
HOST = Path("target/embed")
TREE = Path("target/b10/cpython").resolve()
PATTERN = "PyErr_SetString|PyErr_Format"
ORACLE = (OUT / "expected.bin").resolve()
ARMS = {
    "rust": HOST / "examples/host.exe",
    "static": HOST / "static.exe",
    "dll": HOST / "dll.exe",
    "reuse": Path(shutil.which("pwsh") or "pwsh"),
    "method": Path(shutil.which("pwsh") or "pwsh"),
    "function": Path(shutil.which("pwsh") or "pwsh"),
}


def reference():
    lines = []
    counts = []
    files = sorted((p for p in TREE.rglob("*") if p.is_file()), key=lambda p: p.parts)
    for path in files:
        matches = [
            s
            for s in path.read_bytes().split(b"\n")
            if b"PyErr_SetString" in s or b"PyErr_Format" in s
        ]
        if matches:
            prefix = str(path).encode() + b":"
            lines.extend(prefix + s for s in matches)
            counts.append(prefix + str(len(matches)).encode())
    assert (len(files), len(lines)) == (3196, 5062)
    ORACLE.write_bytes(b"".join(s + b"\n" for s in lines))
    return sorted(counts), sorted(lines)


def write(path, fields, rows):
    with path.open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(fields.split())
        w.writerows(rows)


def report(out):
    groups = {}
    with (out / "times.csv").open() as f:
        for r in csv.DictReader(f):
            key = tuple(r[k] for k in ("arm", "work", "cache", "stage"))
            batch = (
                1024
                if key[0] in ("rust", "static", "dll")
                and key[1:] == ("count", "on", "warm")
                else 1
            )
            groups.setdefault(key, []).append(int(r["ns"]) / batch)
    rows = []
    for key, t in groups.items():
        n = len(t)
        assert (
            min(t) > 0
            and n
            == {"cli": 24, "warm": 128, "first": 4, "open": 4, "import": 4}[key[-1]]
        )
        rows.append(
            (*key, n, median(t) / 1000, sorted(t)[math.ceil(n * 0.95) - 1] / 1000)
        )
    assert len(rows) == 86
    write(out / "summary.csv", "arm work cache stage n median_us p95_us", rows)


def run(cli, host=HOST):
    hosts = {
        key: host / path.relative_to(HOST) if path.is_relative_to(HOST) else path
        for key, path in ARMS.items()
    }
    os.environ["BGREP_NO_CACHE"] = "1"
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    expected = reference()
    programs = {
        **hosts,
        **cli,
        "module": host / "SpiteGrep/SpiteGrep.psm1",
        "wrapper": host / "SpiteGrep/SpiteGrep.Binding.dll",
        "library": host / "spitegrep_native.dll",
        "archive": host / "spitegrep_native.lib",
        "oracle": ORACLE,
    }
    assert (
        programs["library"].read_bytes()
        == (host / "SpiteGrep/spitegrep_native.dll").read_bytes()
    )
    hashes = {
        a: hashlib.sha256(p.read_bytes()).hexdigest() for a, p in programs.items()
    }
    with open("docs/research/b12/programs.csv") as f:
        for row in csv.DictReader(f):
            if row["arm"] in cli:
                assert hashes[row["arm"]] == row["sha256"]
    assert (
        hashes["prior"]
        == "0dd2275057a696a3610e87aa76425be76be3e102bf068742876032518294b4f8"
    )
    write(OUT / "programs.csv", "arm sha256", hashes.items())
    rows = []
    for run in range(4):
        direction = 1 if run % 2 == 0 else -1
        for mode in (0, 1)[::direction]:
            label = ("count", "lines")[mode]
            args = ["-j4", *([] if mode else ["-c"]), PATTERN, str(TREE)]
            for i in range(-1, 6):
                arms = list(cli)
                shift = (run + i) % len(arms)
                for arm in (arms[shift:] + arms[:shift])[::direction]:
                    start = time.perf_counter_ns()
                    result = sp.run(
                        [cli[arm], *args],
                        stdin=sp.DEVNULL,
                        capture_output=True,
                        timeout=30,
                        check=True,
                    )
                    elapsed = time.perf_counter_ns() - start
                    records = result.stdout.removesuffix(b"\n").split(b"\n")
                    assert not result.stderr and sorted(records) == expected[mode], (
                        arm,
                        records[:1],
                    )
                    if i >= 0:
                        rows.append((arm, label, "none", "cli", run, i, elapsed))
            for cache in (0, 16777216)[::direction]:
                for arm in list(hosts)[::direction]:
                    if arm == "reuse" and not mode:
                        continue
                    shell = arm in ("method", "function", "reuse")
                    cmd = [hosts[arm]]
                    if shell:
                        cmd.extend(
                            [
                                "-NoProfile",
                                "-NonInteractive",
                                "-File",
                                "tools/lab/b22.ps1",
                            ]
                        )
                    cmd.extend([str(TREE), str(ORACLE), "5062", str(mode), str(cache)])
                    if shell:
                        cmd.append(str(2 if arm == "reuse" else int(arm == "method")))
                        cmd.append(str((host / "SpiteGrep").resolve()))
                    ns = list(map(int, sp.check_output(cmd, timeout=45).splitlines()))
                    stages = (
                        (["import"] if shell else [])
                        + ["open", "first"]
                        + ["warm"] * 32
                    )
                    assert len(ns) == len(stages)
                    for i, (stage, t) in enumerate(zip(stages, ns, strict=True)):
                        rows.append(
                            (arm, label, "on" if cache else "off", stage, run, i, t)
                        )
            print(run, label, flush=True)
    write(OUT / "times.csv", "arm work cache stage pass slot ns", rows)
    report(OUT)


if __name__ == "__main__":
    if len(sys.argv) == 2:
        report(Path(sys.argv[1]))
    else:
        bg, rg14, rg16 = map(Path, sys.argv[1:])
        run(
            {
                "B22": OUT / "release/spitegrep.exe",
                "prior": Path("target/b21/b21.exe"),
                "bgrep": bg,
                "rg14": rg14,
                "rg16": rg16,
            }
        )
