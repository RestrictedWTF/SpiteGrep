import csv
import hashlib
import os
import statistics
import sys
from pathlib import Path

import b23

DIR = Path("target/b24")
CASES = {
    "tree": "tree",
    "tree_raw": "tree_raw",
    "compiler": "compiler",
    "cpy_lines": "cpy_lines",
    "cpy_regex": "cpy_regex",
    "cpy_absent": "cpy_absent",
    "glob": "glob",
    "column": "column",
    "fold_cpy": "fold_cpy",
    "tree_serial": "tree",
    "tree_four": "tree",
    "tree_eight": "tree",
    "cpy_default": "cpy_lines",
    "compiler_default": "compiler",
    "cpy_files": "cpy_lines",
    "blood_files": "cpy_lines",
}


def paths(root):
    return sorted(
        str(p.relative_to(b23.TREE)).encode()
        for p in (b23.TREE / root).rglob("*")
        if p.is_file()
    )


def suite():
    ref = b23.reference(dict.fromkeys(CASES.values()))
    answers = {case: ref[base] for case, base in CASES.items()}
    for key, n in (("tree_serial", 1), ("tree_four", 4), ("tree_eight", 8)):
        cwd, args = b23.CASES["tree"]
        b23.CASES[key] = cwd, [f"-j{n}", *args]
    for key in ("cpy_default", "compiler_default"):
        cwd, args = b23.CASES[CASES[key]]
        b23.CASES[key] = cwd, args[1:]
    for key, root in (("cpy_files", "cpython"), ("blood_files", "blood")):
        b23.CASES[key] = b23.TREE, ["--files", root]
        answers[key] = paths(root)
    assert (len(answers["cpy_files"]), len(answers["blood_files"])) == (3196, 6228)
    return answers


def run(exe, folder, rounds, arms):
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    answers = suite()
    folder.mkdir(parents=True, exist_ok=True)
    b23.write(
        folder / "programs.csv",
        "arm sha256",
        [(exe.name, hashlib.sha256(exe.read_bytes()).hexdigest())],
    )
    for name in CASES:
        for arm in arms:
            b23.launch(exe, name, answers[name], [f"--schedule={arm}"])
    rows = []
    for order in (0, 1):
        for name in list(CASES)[:: 1 - 2 * order]:
            values = {a: [] for a in arms}
            for i in range(-2, rounds):
                shift = i % len(arms)
                sequence = arms[shift:] + arms[:shift]
                for slot, arm in enumerate(sequence[:: 1 - 2 * ((i + order) % 2)]):
                    t = b23.launch(exe, name, answers[name], [f"--schedule={arm}"])
                    rows.append((name, arm, order, i, slot, t))
                    if i >= 0:
                        values[arm].append(t / 1e6)
            print(
                order,
                name,
                {k: round(statistics.median(v), 2) for k, v in values.items()},
                flush=True,
            )
            b23.write(folder / "fresh.csv", "case arm pass round slot ns", rows)
    summarize(folder)


def summarize(folder):
    rows = list(csv.DictReader((folder / "fresh.csv").open()))
    assert {row["case"] for row in rows} == set(CASES)
    b23.summary(folder)


if __name__ == "__main__":
    if len(sys.argv) == 2:
        summarize(Path(sys.argv[1]))
    else:
        path, out, n, *arms = sys.argv[1:]
        run(Path(path).resolve(), DIR / out, int(n), arms)
