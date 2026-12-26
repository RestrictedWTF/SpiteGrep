import csv
from bisect import bisect_left
from itertools import accumulate
from pathlib import Path

import b10


def partition(sizes):
    prefix = list(accumulate(sizes, initial=0))
    cuts = [0]
    margins = []
    for i in range(1, 4):
        target = prefix[-1] * i // 4
        first = cuts[-1] + 1
        last = len(sizes) - 4 + i
        end = max(first, min(last, bisect_left(prefix, target)))
        if end > first and abs(prefix[end - 1] - target) < abs(prefix[end] - target):
            end -= 1
        gaps = [
            abs(prefix[j] - target) - abs(prefix[end] - target)
            for j in (end - 1, end + 1)
            if first <= j <= last
        ]
        margins.extend(gaps)
        cuts.append(end)
    return cuts[1:], min(margins)


def audit():
    b10.verify()
    with Path("target/b11/cuts.csv").open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(
            [
                "tree",
                "mask",
                "first",
                "second",
                "third",
                "min_margin_bytes",
                "signature_bytes",
            ]
        )
        for tree in b10.references():
            data = b10.inputs(tree)
            names = sorted(data, key=lambda p: p.split("/"))
            lengths = [len(data[p]) for p in names]
            edits = (b10.ROOT / f"{tree}-oracle" / "paths").read_text().splitlines()
            indices = [names.index(name) for name in edits]
            for mask in range(16):
                sizes = lengths.copy()
                for i, index in enumerate(indices):
                    if mask & (1 << i):
                        sizes[index] += i + 1
                cuts, margin = partition(sizes)
                cost = sum(
                    8 << min(12, (max(1, (n + 63) // 64) - 1).bit_length())
                    for n in sizes
                )
                writer.writerow([tree, mask, *cuts, margin, cost])


if __name__ == "__main__":
    audit()
