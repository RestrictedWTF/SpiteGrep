import argparse
import csv
import hashlib
import random
from collections import defaultdict
from pathlib import Path
from statistics import median, quantiles

EXPECTED = {
    ('L', 'lines'): (5069895, 'f1f77fcaf3e1e137126f21f6188f1de7911b8ffc7a189c447d7c79f08e3b5f6a'),
    ('R', 'lines'): (2835982, 'ddf22ccd0ed11ebbf06c36470c816a7ebd2d9a10dd953b90d7ec583e90e2e0d5'),
    ('L', 'count'): (6, hashlib.sha256(b'50029\n').hexdigest()),
    ('R', 'count'): (6, hashlib.sha256(b'28166\n').hexdigest()),
}


def load(root, kind, verification=False):
    data = defaultdict(lambda: defaultdict(dict))
    resident = kind == 'memory'
    arms = {'archmage', 'control', 'fused', 'ispc', 'highway'}
    if verification:
        arms = {'archmage', 'control', 'filtered', 'regex'}
    if resident:
        arms.update(['filtered', 'regex'])
    else:
        with (root / 'programs.csv').open() as f:
            arms.update(row['program'] for row in csv.DictReader(f)
                        if row['program'] not in ('memory', 'spitegrep'))
    with (root / (kind + '.csv')).open() as f:
        for row in csv.DictReader(f):
            key = row['query'], row.get('mode', 'resident')
            if not resident and EXPECTED[key] != (int(row['bytes']), row['sha256']):
                raise ValueError(('wrong result', row))
            arm, r = row['arm'], int(row['round'])
            samples = data[key][arm]
            if r in samples or int(row['ns']) <= 0 or int(row.get('iterations', 1)) <= 0:
                raise ValueError(row)
            samples[r] = int(row['ns']) / int(row.get('iterations', 1)) / 1e6
    required = {('L', 'resident'), ('R', 'resident')} if resident else set(EXPECTED)
    if set(data) != required:
        raise ValueError('missing workload')
    for key in sorted(data):
        by_arm = data[key]
        if set(by_arm) != arms or any(set(a) != set(range(-5, 30)) for a in by_arm.values()):
            raise ValueError(('expected complete 5+30 run', key))
        for arm in sorted(arms):
            times = [by_arm[arm][r] for r in range(30)]
            ratios = [v / by_arm['archmage'][r] for r, v in enumerate(times)]
            rng = random.Random(20261227)
            boots = sorted(median(rng.choices(ratios, k=30)) for _ in range(4000))
            q1, mid, q3 = quantiles(times, method='inclusive')
            values = q1, mid, q3, median(ratios), boots[99], boots[3899]
            yield [*key, arm, *(f'{x:.4f}' for x in values)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('root', nargs='?', type=Path, default=Path('target/b2'))
    parser.add_argument('--verification', action='store_true')
    args = parser.parse_args()
    root = args.root
    rows = list(load(root, 'process', args.verification))
    if not args.verification:
        rows.extend(load(root, 'memory'))
    with (root / 'summary.csv').open('w', newline='') as f:
        writer = csv.writer(f)
        writer.writerow(['query', 'mode', 'arm', 'q1_ms', 'median_ms', 'q3_ms',
                         'relative', 'low95', 'high95'])
        writer.writerows(rows)


if __name__ == '__main__':
    main()
