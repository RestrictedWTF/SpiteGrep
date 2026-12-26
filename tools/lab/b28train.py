import hashlib
import random
import re
import subprocess
import sys
from pathlib import Path

import b23


def train(exe, folder):
    rand = random.Random(280247)
    folder.mkdir(exist_ok=True, parents=True)
    tree = folder / "src"
    tree.mkdir()
    (tree / ".ignore").write_bytes(b"*.tmp\n")
    (tree / "skip.tmp").write_bytes(b"audit\n")
    files = []
    parts = []
    for i in range(384):
        sub = tree / str(i % 24)
        sub.mkdir(exist_ok=True)
        path = sub / (str(i) + (".rs" if i % 3 else ".cpp"))
        part = b"".join(
            f"component-{rand.randrange(80):02} kind={rand.choice(('fine', 'audit', 'slow', 'cold', 'urgent'))} elapsed={rand.randrange(1000):03} key={rand.getrandbits(96):024x} tag={i}\n".encode()
            for _ in range(512)
        )
        path.write_bytes(part)
        files.append(path)
        parts.append(part)
    log = folder / "sample.log"
    data = b"".join(parts)
    log.write_bytes(data)
    print("training input", len(data), hashlib.sha256(data).hexdigest(), flush=True)
    rows = []
    for pattern, fold in (
        ("urgent", False),
        ("zz", False),
        ("nt", False),
        ("component-(2[0-9]|3[0-7]).*elapsed=[5-7][0-9]{2}", False),
        ("audit|slow", False),
        ("kind=cold", True),
        ("ABSENT", True),
    ):
        rule = re.compile(pattern.encode(), re.IGNORECASE if fold else 0)
        hits = [sum(bool(rule.search(s)) for s in part.splitlines()) for part in parts]
        for dest, workers, glob in [
            (log, 1, False),
            (log, 0, False),
            (tree, 4, False),
            (tree, 0, True),
        ]:
            flags = ["-c"]
            if fold:
                flags.append("-i")
            if glob:
                flags.extend(["-g", "*.rs"])
            if workers:
                flags.append(f"-j{workers}")
            if dest == log:
                expected = [str(sum(hits)).encode()] if sum(hits) else []
            else:
                expected = sorted(
                    str(p).encode() + b":" + str(n).encode()
                    for p, n in zip(files, hits, strict=True)
                    if n and (not glob or p.suffix == ".rs")
                )
            p = subprocess.run(
                [exe, *flags, pattern, dest],
                capture_output=True,
                check=False,
                timeout=60,
            )
            if (
                sorted(p.stdout.splitlines()) != expected
                or p.stderr
                or p.returncode != int(not expected)
            ):
                raise ValueError(
                    (dest, pattern, p.returncode, p.stderr[:160], p.stdout[:98])
                )
            rows.append(
                (dest.name, workers, int(glob), pattern, int(fold), len(expected))
            )
    b23.write(
        folder.parent / "train.csv", "input workers glob pattern fold records", rows
    )


if __name__ == "__main__":
    train(Path(sys.argv[1]), Path(sys.argv[2]))
