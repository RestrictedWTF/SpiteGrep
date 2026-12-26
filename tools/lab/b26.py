import csv
import hashlib
import os
import shutil
import statistics
import subprocess
import sys
import time
from pathlib import Path

import b22
import b22check
import b23

DIR = Path("target/b26")
EMBED = Path("target/embed")
HOSTS = {
    "rust": EMBED / "examples/path.exe",
    "static": EMBED / "path-static.exe",
    "dll": EMBED / "path-dll.exe",
    "method": Path(shutil.which("pwsh")),
    "function": Path(shutil.which("pwsh")),
}


def suite():
    log = (b23.b12.ROOT / b23.LOG).resolve()
    tree = b22.TREE
    src = log.read_bytes()
    assert len(src) == 50347177
    result = {}
    for size in (4096, 65536, 1048576):
        path = (DIR / f"{size}.txt").resolve()
        path.write_bytes(src[:size])
        result[f"log{size}"] = (path, "svc-", 1, 1, "none")
    result["literal"] = (log, "ERROR", 1, 1, "none")
    result["fold"] = (log, "level=error svc", 3, 1, "none")
    result["missing"] = (log, "NEEDLE_B", 1, 1, "none")
    result["lines"] = (tree, b22.PATTERN, 0, 4, "none")
    result["count"] = (tree, b22.PATTERN, 1, 4, "none")
    result["glob"] = (tree, b22.PATTERN, 1, 4, "*.c")
    result["tree"] = ((b23.b12.ROOT / "tree").resolve(), "NEEDLE_A", 1, 0, "none")
    return result


def reference(case):
    root, pattern, flags, _, glob = case
    folder = root.is_dir()
    paths = sorted(root.rglob("*"), key=lambda p: p.parts) if folder else [root]
    needles = [p.encode() for p in pattern.split("|")]
    result = bytearray()
    for path in paths:
        if not path.is_file() or (glob != "none" and not path.match(glob)):
            continue
        prefix = str(path).encode() + b":" if folder else b""
        count = 0
        for line in path.read_bytes().split(b"\n"):
            data = line.lower() if flags & 2 else line
            if any(needle in data for needle in needles):
                count += 1
                if not flags & 1:
                    result.extend(prefix + line + b"\n")
        if count and flags & 1:
            result.extend(prefix + str(count).encode() + b"\n")
    return bytes(result)


def host(arm, case, oracle, n):
    root, pattern, flags, workers, glob = case
    args = [str(root), str(oracle), pattern, str(flags), str(workers), glob, str(n)]
    cmd = [HOSTS[arm]]
    if arm in ("method", "function"):
        cmd += [
            "-NoProfile",
            "-NonInteractive",
            "-File",
            "tools/lab/b26.ps1",
            *args,
            str(int(arm == "method")),
        ]
    else:
        cmd += args
    p = subprocess.run(cmd, capture_output=True, timeout=90, check=False)
    if p.returncode or p.stderr:
        raise ValueError((arm, p.returncode, p.stderr[:850]))
    values = list(map(int, p.stdout.splitlines()))
    assert len(values) == n and min(values) > 0
    return values


def fresh(exe, case, expected):
    root, pattern, flags, workers, glob = case
    args = [exe]
    if workers:
        args.append(f"-j{workers}")
    if flags & 1:
        args.append("-c")
    if flags & 2:
        args.append("-i")
    if glob != "none":
        args += ["-g", glob]
    args.extend([pattern, root])
    start = time.perf_counter_ns()
    p = subprocess.run(
        args, capture_output=True, stdin=subprocess.DEVNULL, timeout=40, check=False
    )
    elapsed = time.perf_counter_ns() - start
    records = p.stdout
    if isinstance(expected, list):
        records = sorted(records.removesuffix(b"\n").split(b"\n")) if records else []
    if records != expected or p.stderr or p.returncode != int(not expected):
        raise ValueError((exe, case, p.returncode, p.stderr[:300], p.stdout[:128]))
    return elapsed


def report(folder):
    groups = {}
    with (folder / "times.csv").open() as f:
        for r in csv.DictReader(f):
            if int(r["round"]) < 0:
                continue
            key = r["case"], r["arm"]
            group = groups.setdefault(key, [[], [], [], []])[int(r["pass"])]
            assert len(group) == int(r["round"])
            group.append(int(r["ns"]) / 1e6)
    rows = []
    for (case, arm), parts in groups.items():
        assert all(len(a) == 25 for a in parts)
        values = sorted(t for part in parts for t in part)
        rows.append(
            (
                case,
                arm,
                len(values),
                statistics.median(values),
                values[94],
                *map(statistics.median, parts),
            )
        )
    assert len(rows) == 100
    b23.write(
        folder / "summary.csv",
        "case arm n median_ms p95_ms pass0 pass1 pass2 pass3",
        rows,
    )


def run(out, cli, check):
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    os.environ["BGREP_NO_CACHE"] = "1"
    out.mkdir(parents=True, exist_ok=True)
    b22check.shell()
    cases = suite()
    apps = {
        **cli,
        **HOSTS,
        "library": EMBED / "spitegrep_native.dll",
        "archive": EMBED / "spitegrep_native.lib",
        "binding": EMBED / "SpiteGrep/SpiteGrep.Binding.dll",
        "module": EMBED / "SpiteGrep/SpiteGrep.psm1",
    }
    assert (
        apps["library"].read_bytes()
        == (EMBED / "SpiteGrep/spitegrep_native.dll").read_bytes()
    )
    b23.write(
        out / "programs.csv",
        "arm sha256",
        [(a, hashlib.sha256(f.read_bytes()).hexdigest()) for a, f in apps.items()],
    )
    answers = {}
    inputs = []
    for name, case in cases.items():
        answer = reference(case)
        oracle = (out / (name + ".bin")).resolve()
        oracle.write_bytes(answer)
        expected = (
            sorted(answer.removesuffix(b"\n").split(b"\n"))
            if case[0].is_dir()
            else answer
        )
        inputs.append(
            (name, len(answer), answer.count(b"\n"), hashlib.sha256(answer).hexdigest())
        )
        answers[name] = (oracle, expected)
        for exe in cli.values():
            fresh(exe, case, expected)
        for arm in HOSTS:
            host(arm, case, oracle, 1)
        print("verified", name, len(answer), flush=True)
    b23.write(out / "answers.csv", "case bytes records sha256", inputs)
    if check:
        return
    rows = []
    for run_id in range(4):
        direction = 1 - 2 * (run_id % 2)
        for name in list(cases)[::direction]:
            case = cases[name]
            oracle, expected = answers[name]
            blocks = [*HOSTS, "cli"]
            shift = (2 * run_id) % len(blocks)
            for block in (blocks[shift:] + blocks[:shift])[::direction]:
                if block == "cli":
                    for i in range(-2, 25):
                        arms = list(cli)
                        k = (i // 2 + run_id) % len(arms)
                        for arm in (arms[k:] + arms[:k])[
                            :: direction * (-1 if i % 2 else 1)
                        ]:
                            elapsed = fresh(cli[arm], case, expected)
                            rows.append((name, arm, run_id, i, elapsed))
                else:
                    values = host(block, case, oracle, 27)
                    for i, elapsed in enumerate(values, -2):
                        rows.append((name, block, run_id, i, elapsed))
            b23.write(out / "times.csv", "case arm pass round ns", rows)
            print(run_id, name, flush=True)
    report(out)


if __name__ == "__main__":
    if len(sys.argv) == 2:
        report(Path(sys.argv[1]))
    else:
        mode, folder, bg, rg14, rg16 = sys.argv[1:]
        assert mode in ("check", "run")
        run(
            Path(folder),
            {
                "B25": Path("target/b25/spitegrep.exe"),
                "B26": DIR / "spitegrep.exe",
                "bgrep": Path(bg),
                "rg14": Path(rg14),
                "rg16": Path(rg16),
            },
            mode == "check",
        )
