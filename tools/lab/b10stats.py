import csv
import hashlib
import io
import math
import statistics
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

import b10

ROOT = b10.ROOT
KEYS = ('tree arm case seed round query edit mask input_bytes matches bytes setup_ns '
        'write_ns ready_ns owned_ns repeat_ns').split()
SIZES = {
    'python': [132850, 8041, 44817, 241068],
    'cpython': [132850, 8041, 44817, 241068],
    'blood': [104514, 8626, 45461, 225977],
}


def plan():
    cases = [('hot', 360, ['b9', 'pipe', 'stream', 'shared']),
             ('mixed', 360, ['b9', 'pipe', 'stream', 'shared']),
             ('resize', 360, ['shared']),
             ('batch', 96, ['b9', 'pipe', 'shared']),
             ('churn', 96, ['shared']), ('wide', 96, ['page', 'shared'])]
    runs = [(tree, case, arm, n) for tree in SIZES for case, n, arms in cases for arm in arms]
    for seed, order in [(1011, runs), (1012, runs[::-1])]:
        for tree, case, arm, n in order:
            yield tree, case, arm, n, seed


def run():
    b10.verify()
    release = Path('target/release')
    programs = {'B9': ROOT/'spitegrep.exe', 'page': ROOT/'page.exe',
                'B10': release/'spitegrep.exe', 'launcher': release/'launch.exe'}
    with (ROOT/'programs.csv').open('w', newline='') as f:
        writer = csv.writer(f, lineterminator='\n')
        writer.writerow(['program', 'bytes', 'sha256'])
        for role, path in programs.items():
            data = path.read_bytes()
            writer.writerow([role, len(data), hashlib.sha256(data).hexdigest()])
    with (ROOT/'samples.csv').open('w', newline='') as f:
        writer = csv.DictWriter(f, KEYS, lineterminator='\n')
        writer.writeheader()
        for tree, case, arm, n, seed in plan():
            print(seed, tree, case, arm, flush=True)
            raw = subprocess.check_output([programs['launcher'], '8,10,12,14', str(n), str(seed),
                                           'delivery', programs[{'b9': 'B9', 'page': 'page'}.get(arm, 'B10')], tree, arm, case])
            writer.writerows(csv.DictReader(io.StringIO(raw.decode('ascii'))))
            f.flush()
    b10.verify()


def median(times):
    return round(statistics.median(times)/1000, 2)


def summarize(root):
    with (root/'fixtures.csv').open() as f:
        oracle = {(r['tree'], int(r['query']), int(r['mask'])): r for r in csv.DictReader(f)}
    groups = defaultdict(list)
    sequences = {}
    with (root/'samples.csv').open() as f:
        rows = csv.DictReader(f)
        for tree, case, arm, n, seed in plan():
            mask, setup = 0, None
            for i in range(-12, n):
                r = next(rows)
                q, edit = int(r['query']), int(r['edit'])
                if i % 12 == 0:
                    block = Counter()
                block[q, edit] += 1
                if i % 12 == 11:
                    if case in ('churn', 'wide'):
                        if sorted(q for q, e in block.elements()) != list(range(12)):
                            raise ValueError('query permutation')
                    else:
                        edits = {'hot': [1]*4, 'mixed': [1, 2, 4, 8], 'resize': [1, 2, 4, 8],
                                 'batch': [3, 6, 12, 9]}[case]
                        if block != Counter((j, e) for j in range(3) for e in edits):
                            raise ValueError('edit balance')
                key = tree, 'cycle' if case in ('churn', 'wide') else ('mixed' if case == 'resize' else case), seed, i
                if sequences.setdefault(key, (q, edit)) != (q, edit):
                    raise ValueError('unmatched schedules')
                size = sum(s for j, s in enumerate(SIZES[tree]) if edit & (1 << j))
                old = oracle[tree, q, mask]
                mask ^= edit
                if case == 'resize' and mask & edit:
                    size += edit.bit_length()
                ref = oracle[tree, q, mask]
                if setup is None:
                    setup = r['setup_ns']
                if ((tree, case, arm, seed, i, mask, size) !=
                        (r['tree'], r['case'], r['arm'], int(r['seed']), int(r['round']),
                         int(r['mask']), int(r['input_bytes'])) or setup != r['setup_ns']
                        or r['matches'] != ref['matches'] or r['bytes'] != ref['bytes']):
                    raise ValueError(r)
                write, ready, owned, repeat = (int(r[k]) for k in KEYS[-4:])
                if min(write, ready, repeat) <= 0 or ready > owned or (arm not in ('shared', 'page') and ready != owned):
                    raise ValueError(r)
                if i >= 0:
                    change = 'changed' if old['sha256'] != ref['sha256'] else 'same'
                    keys = [(tree, 'all', 'all'), ('all', 'all', 'all'), ('all', 'all', change),
                            (tree, str(seed), 'all'), (tree, 'all', str(q)), ('all', str(seed), 'all')]
                    for t, s, query in keys:
                        groups[t, case, arm, s, query].append((ready, owned, repeat, write))
        if next(rows, None) is not None:
            raise ValueError('unexpected samples')
    with (root/'summary.csv').open('w', newline='') as f:
        writer = csv.writer(f, lineterminator='\n')
        writer.writerow(('tree case arm seed query n ready_us p95_us p99_us max_us under100 owned_us '
                         'owned_p95_us owned_under100 repeat_us write_us inclusive_us').split())
        for key, samples in sorted(groups.items()):
            ready, owned, repeat, write = zip(*samples)
            n = len(samples)

            def percentile(values, quantile):
                return round(sorted(values)[math.ceil(n*quantile)-1]/1000, 2)

            writer.writerow([*key, n, median(ready), percentile(ready, .95), percentile(ready, .99),
                             percentile(ready, 1), sum(x < 100000 for x in ready), median(owned),
                             percentile(owned, .95), sum(x < 100000 for x in owned), median(repeat),
                             median(write), median([r+w for r, w in zip(ready, write)])])


if __name__ == '__main__':
    if sys.argv[1:] == ['run']:
        run()
        summarize(ROOT)
    else:
        summarize(Path(sys.argv[1]) if len(sys.argv) == 2 else ROOT)
