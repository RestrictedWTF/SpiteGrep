import csv
import hashlib
import io
import math
import statistics
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import b9

TREES = b9.CASES
KEYS = ('tree', 'arm', 'seed', 'round', 'query', 'mode', 'version',
        'matches', 'bytes', 'write_ns', 'first_ns', 'repeat_ns')


def plan():
    for seed, order, arms in [(911, TREES, ['watch', 'replace']),
                              (912, TREES, ['b8', 'meta', 'scan']),
                              (913, TREES[::-1], ['replace', 'watch'])]:
        for tree in order:
            for arm in arms:
                yield tree, arm, seed, 60 if seed == 912 else 600


def run():
    root = b9.ROOT
    binaries = [root/'b8.exe', Path('target/release/spitegrep.exe'), Path('target/release/launch.exe')]
    with (root/'programs.csv').open('w', newline='') as f:
        writer = csv.writer(f, lineterminator='\n')
        writer.writerow(['program', 'bytes', 'sha256'])
        for path in binaries:
            data = path.read_bytes()
            writer.writerow([path.name, len(data), hashlib.sha256(data).hexdigest()])
    with (root/'samples.csv').open('w', newline='') as f:
        writer = csv.DictWriter(f, KEYS, lineterminator='\n')
        writer.writeheader()
        for tree, arm, seed, rounds in plan():
            print(tree, arm, seed, flush=True)
            raw = subprocess.check_output([binaries[2], '8,10,12,14', str(rounds), str(seed), 'watch',
                                           binaries[0 if arm == 'b8' else 1], tree, arm])
            writer.writerows(csv.DictReader(io.StringIO(raw.decode('ascii'))))
            f.flush()
    subprocess.run([sys.executable, 'tools/lab/b9.py', 'verify'], check=True)


def summarize(root):
    with (root/'fixtures.csv').open() as f:
        oracle = {(r['tree'], r['query'], int(r['version'])): r for r in csv.DictReader(f)}
    groups = defaultdict(list)
    with (root/'samples.csv').open() as f:
        rows = csv.DictReader(f)
        for tree, arm, seed, rounds in plan():
            for i in range(-12, rounds):
                r = next(rows)
                query, mode = r['query'], r['mode']
                if i % 12 == 0:
                    remaining = {(q, m) for q in 'LRS' for m in ('count', 'lines')}
                if i % 2 == 0:
                    remaining.remove((query, mode))
                    pair = (query, mode)
                v = 1-i % 2
                ref = oracle[tree, query, v]
                if (pair != (query, mode) or (tree, arm, seed, i, v) !=
                        (r['tree'], r['arm'], int(r['seed']), int(r['round']), int(r['version']))
                        or r['matches'] != ref['matches'] or r['bytes'] != ref[mode]):
                    raise ValueError(r)
                values = tuple(int(r[k]) for k in KEYS[-3:])
                if min(values) <= 0:
                    raise ValueError(r)
                if i >= 0:
                    for group in (str(seed), 'all'):
                        groups[tree, arm, group, query, mode].append(values)
                    for case in (tree, 'all'):
                        for kind in (mode, 'all'):
                            groups[case, arm, 'all', 'all', kind].append(values)
        if next(rows, None) is not None:
            raise ValueError('unexpected samples')
    with (root/'summary.csv').open('w', newline='') as f:
        writer = csv.writer(f, lineterminator='\n')
        writer.writerow('tree arm seed query mode n p50_us p95_us p99_us max_us under300 repeat_us write_us save_to_reply_us'.split())
        for key, values in sorted(groups.items()):
            write, first, repeat = zip(*values)
            ordered = sorted(first)
            n = len(values)
            def median(xs):
                return round(statistics.median(xs)/1000, 2)
            writer.writerow([*key, n, median(first),
                             *(round(ordered[math.ceil(n*p)-1]/1000, 2) for p in (.95, .99, 1)),
                             sum(t < 300000 for t in first), median(repeat), median(write),
                             median([w+t for w, t in zip(write, first)])])


if __name__ == '__main__':
    if sys.argv[1:] == ['run']:
        run()
        summarize(b9.ROOT)
    else:
        summarize(Path(sys.argv[1]) if len(sys.argv) == 2 else b9.ROOT)
