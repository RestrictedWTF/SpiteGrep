import csv
import hashlib
import itertools
import json
import os
import random
import re
import subprocess
import sys
import tempfile
from pathlib import Path

OUT = Path("target/b23")
SEED = 23014650
GROUPS = ("line", "unicode", "format", "walk", "binary", "mixed", "arguments")
PATTERNS = [
    "test",
    "Delta",
    "PyErr_.*",
    r"foo[0-9]+",
    "one|two",
    r"^[a-z]+",
    r"\bword\b",
    r"[a-z]+$",
    r"foo.bar",
    "[Aa]bc",
    r"\w+",
    "abc|a",
    "λ",
    "Σ",
    "İ",
    "Straße",
    "K",
    "é",
    "foo|FOO",
    "end$",
    "^$",
    "x{1,3}",
    r"(\d+)",
    "ERROR|WARN",
    "00",
    " ",
    "Missing_Absent",
]
WORDS = [
    "test",
    "TEST",
    "TeSt",
    "delta",
    "Delta",
    "PyErr_Format",
    "foo7",
    "word",
    "foo.bar",
    "one",
    "two",
    "foo-bar",
    "aBc",
    "abc",
    "abcabc",
    "1000",
    "007",
    "λ",
    "Λ",
    "Σ",
    "ς",
    "σ",
    "i",
    "İ",
    "straße",
    "STRASSE",
    "K",
    "k",
    "K",
    "É",
    "é",
    "FOO",
    "foo",
    "end",
    "",
    "xxxx",
    "ERROR",
    "WARN",
    "_word_",
]
CASE = [
    [],
    ["-i"],
    ["-s"],
    ["-S"],
    ["-F"],
    ["-Fi"],
    ["-FS"],
    ["-i", "-s"],
    ["-s", "-i"],
]
PRINT = [
    [],
    ["-n"],
    ["-c"],
    ["-H"],
    ["-nH"],
    ["-I"],
    ["-l"],
    ["--files-without-match"],
    ["-o"],
    ["-on"],
    ["-b"],
    ["-bn"],
    ["--column"],
    ["-no", "--column"],
    ["-n", "-C1"],
    ["-B", "2"],
    ["-A1", "-n"],
    ["-0", "-l"],
    ["--count-matches"],
    ["-c", "--include-zero"],
    ["--json"],
    ["--vimgrep"],
    ["--trim"],
    ["--color=always", "-n"],
    ["--heading", "-n"],
    ["-r", "<$0>", "-n"],
    ["--field-match-separator", "|", "-n"],
    ["--byte-offset", "-o"],
    ["-q"],
]
TRAVERSAL = [
    [],
    ["-u"],
    ["-uu"],
    ["--hidden"],
    ["--no-ignore"],
    ["--no-ignore-vcs"],
    ["--no-ignore-dot"],
    ["--no-ignore-parent"],
    ["--no-ignore-global"],
    ["--hidden", "-g", "!.git"],
    ["-g", "*.rs"],
    ["-g", "!*.txt"],
    ["--iglob=*.RS"],
    ["--glob=*.txt", "-g", "!nested/*"],
    ["--glob=**/*.c"],
    ["-t", "rust"],
    ["-T", "rust"],
    ["-tpy"],
    ["--max-depth", "1"],
    ["--max-filesize", "24"],
    ["--ignore-file", "exclude"],
    ["--no-require-git"],
    ["-g", "!ignore*", "-g", "*.txt"],
    ["--ignore-file-case-insensitive"],
]


def fixture(root):
    paths = [
        "top.rs",
        "script.py",
        "module.RS",
        "nested/second.txt",
        "nested/deep/source.c",
        ".hidden",
        "nested/.dot.rs",
        "ignored.rs",
        "skip.c",
        "other/special.txt",
        "nested/ignored.txt",
        "nested/revive.txt",
        "local.rs",
        "empty",
        "large.txt",
        "README.md",
        "tracked.tmp",
        "source.rs",
        "lib/schema.rs",
        "docs/λ.txt",
        ".git/info/exclude",
        ".gitignore",
        ".ignore",
        ".rgignore",
        "nested/.gitignore",
        "ignored-dir/src.rs",
        "Upper.TMP",
        "binary.bin",
    ]
    for i, name in enumerate(paths):
        p = root / "repo" / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(
            (f"test {i} WORD\n" + " ".join(WORDS[i % 7 :: 6]) + "\n").encode()
        )
    rules = {
        ".git/info/exclude": "local.rs\n",
        ".gitignore": "ignored.rs\n*.tmp\nignored-dir/\n",
        ".ignore": "skip.c\n",
        ".rgignore": "other\n",
        "nested/.gitignore": "*.txt\n!revive.txt\n",
        "large.txt": "test\n" * 30,
        "empty": "",
        "binary.bin": "\0test\n",
    }
    for name, s in rules.items():
        (root / "repo" / name).write_bytes(s.encode())
    (root / "exclude").write_bytes(b"*.rs\n*.c\n")
    (root / "patterns").write_bytes(b"test\nFOO\n")
    (root / "in").write_bytes(("test\n" + "\n".join(WORDS) + "\n").encode())


def examples(n):
    for index in range(n):
        group = GROUPS[index % len(GROUPS)]
        rng = random.Random(SEED + index)
        pick = rng.choice
        pattern = pick(PATTERNS)
        text = "\n".join(
            " ".join(rng.choices(WORDS, k=rng.randrange(0, 11)))
            for _ in range(rng.randrange(1, 24))
        )
        data = (text + pick(["", "\n", "\r\n"])).encode()
        args = [*pick(CASE)]
        if group == "walk":
            args += ["--sort", "path", *pick(TRAVERSAL)]
            if rng.randrange(3) == 0:
                args += ["--files", pick(["repo", "repo/nested"])]
            else:
                args += [
                    *pick(PRINT[:14]),
                    pick(["test", "word", "abc", "FOO", "λ", "zzzz"]),
                    pick(["repo", "repo/nested"]),
                ]
            data = b""
        elif group == "arguments":
            args += pick(
                [
                    ["-e", "foo", "-e", "λ"],
                    ["-e", "-abc"],
                    ["-f", "patterns"],
                    ["-e", pattern],
                    ["-e", pattern, "-e", "WORD"],
                ]
            )
            args += [
                "--sort",
                "path",
                *pick(PRINT),
                *pick([["in"], ["in", "repo/top.rs"], ["-"]]),
            ]
        else:
            if group == "binary":
                k = rng.randrange(len(data) + 1)
                data = data[:k] + b"\0test" + data[k:]
                args += pick([[], ["--text"], ["--binary"]])
                pattern = pick(["test", "foo", "WORD", "nomatch"])
                args += pick(PRINT[:9])
            elif group == "format":
                args += pick(PRINT)
            elif group == "unicode":
                args += pick(
                    [["-iw"], ["-S"], ["-i"], ["-i", "-x"], ["-i", "--no-unicode"]]
                )
                pattern = pick(PATTERNS[12:20])
            elif group == "mixed":
                args += pick(
                    [["-v"], ["-w"], ["-x"], ["-m", "2"], ["--crlf"], ["-m1", "-v"]]
                )
                args += pick(PRINT)
            else:
                args += pick(
                    [[], ["-c"], ["-n"], ["-j1"], ["-j4", "-n"], ["-c", "-j2"]]
                )
                if rng.randrange(6) == 0:
                    data = b"\xff" + data
            args += [pattern, "-"]
        yield index, group, args, data


def normalize(payload):
    records = []
    for line in payload.splitlines():
        row = json.loads(line)
        if row["type"] in ("end", "summary"):
            body = row["data"]
            body.pop("elapsed_total", None)
            body["stats"].pop("elapsed", None)
        records.append(row)
    return json.dumps(records, sort_keys=True).encode()


def run(exe, args, data, root):
    p = subprocess.run(
        [exe, *args], cwd=root, input=data, capture_output=True, timeout=15, check=False
    )
    out = p.stdout
    if p.returncode not in (0, 1, 2):
        return None
    if "--json" in args and p.returncode != 2:
        out = normalize(out)
    return [p.returncode, hashlib.sha256(out).hexdigest(), bool(p.stderr)]


def independent(args, data):
    if (
        "-v" not in args
        or "-m1" not in args
        or "-n" not in args
        or args[-1] != "-"
        or not ({"-C1", "-A1"} & set(args))
    ):
        return None
    lines = data.decode().split("\n")
    if data.endswith(b"\n"):
        lines.pop()
    expr = args[-2]
    controls = "".join(args[:-2]).replace("-", "")
    case = next((a for a in reversed(controls) if a in "isS"), "s")
    fold = case == "i" or case == "S" and not any(c.isupper() for c in expr)
    pattern = re.compile(
        re.escape(expr) if "F" in controls else expr, re.IGNORECASE if fold else 0
    )
    idx = next((i for i, s in enumerate(lines) if not pattern.search(s)), None)
    if idx is None:
        return [1, hashlib.sha256(b"").hexdigest(), False]
    start = max(0, idx - int("-C1" in args))
    expected = "".join(
        str(i + 1) + (":" if i == idx else "-") + lines[i] + "\n"
        for i in range(start, min(len(lines), idx + 2))
    )
    return [0, hashlib.sha256(expected.encode()).hexdigest(), False]


def campaign(count, mode, exe, label):
    OUT.mkdir(parents=True, exist_ok=True)
    ref = OUT / "ordered.jsonl"
    refhash = hashlib.sha256(Path(os.environ["REF_RG"]).read_bytes()).hexdigest()
    meta = [
        SEED,
        count,
        refhash,
        hashlib.sha256(Path(__file__).read_text().encode()).hexdigest(),
    ]
    stats = {g: [0, 0, 0, 0] for g in GROUPS}
    rows = []
    if mode == "check":
        with ref.open() as f:
            assert json.loads(next(f)) == meta
            baseline = [json.loads(s) for s in f]
            assert len(baseline) == count
    with tempfile.TemporaryDirectory() as where:
        root = Path(where)
        fixture(root)
        path = ref if mode == "oracle" else OUT / f"{label}-errors.jsonl"
        with path.open("w") as f:
            if mode == "oracle":
                print(json.dumps(meta), file=f)
            for i, g, args, data in examples(count):
                result = run(exe, args, data, root)
                if mode == "oracle":
                    print(json.dumps(result), file=f)
                else:
                    stats[g][0] += 1
                    expected = baseline[i]
                    if expected is None:
                        stats[g][2] += 1
                        expected = independent(args, data)
                    if (
                        result is not None
                        and result != expected
                        and result == independent(args, data)
                    ):
                        stats[g][3] += 1
                    elif result is None or result != expected:
                        stats[g][1] += 1
                        print(json.dumps([i, g, args, result, expected]), file=f)
                if (i + 1) % 1000 == 0:
                    f.flush()
                    print(mode, i + 1, stats, flush=True)
    if mode == "check":
        for g, (n, fail, missing, context) in stats.items():
            rows.append([label, g, n, fail, missing, context])
        with (OUT / f"{label}.csv").open("w", newline="") as f:
            w = csv.writer(f, lineterminator="\n")
            w.writerow(
                [
                    "build",
                    "group",
                    "cases",
                    "differences",
                    "reference_unavailable",
                    "context_deviations",
                ]
            )
            w.writerows(rows)
        print(stats)
        if any(v[1] for v in stats.values()):
            raise SystemExit(1)


if __name__ == "__main__":
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    mode, count = sys.argv[1:3]
    if mode == "show":
        i = int(count)
        with tempfile.TemporaryDirectory() as where:
            root = Path(where)
            fixture(root)
            _, g, args, data = next(itertools.islice(examples(i + 1), i, None))
            print(g, args, data[:140])
            for exe in [os.environ["REF_RG"], str(Path(sys.argv[3]).resolve())]:
                p = subprocess.run(
                    [exe, *args],
                    cwd=root,
                    input=data,
                    capture_output=True,
                    timeout=15,
                    check=False,
                )
                print(p.returncode, p.stdout[:350], p.stderr[:200])
    elif mode in ("oracle", "check"):
        oracle = mode == "oracle"
        path = os.environ["REF_RG"] if oracle else sys.argv[3]
        campaign(
            int(count),
            mode,
            str(Path(path).resolve()),
            "rg16" if oracle else sys.argv[4],
        )
    else:
        raise ValueError(mode)
