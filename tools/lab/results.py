import argparse
import csv
import random
from collections import defaultdict
from pathlib import Path
from statistics import mean, median, quantiles

from compare import EXPECTED


def read(root, name):
    with (root / (name+'.csv')).open() as stream:
        return list(csv.DictReader(stream))


def profile(root):
    data = read(root, 'profile')
    if [int(x['round']) for x in data] != list(range(-5, 30)):
        raise ValueError('invalid profile')
    columns = list(data[0])[2:9]
    for row in data:
        if sum(int(row[k]) for k in columns) != int(row['wall']):
            raise ValueError(row)
    for key in [*columns, 'wall', 'unmodified', 'version']:
        times = [int(x[key])/1e6 for x in data[5:]]
        print(key, f'mean {mean(times):.4f} median {median(times):.4f}')


def summary(root, group, checks):
    sweep = group == 'sweep'
    tree = group.startswith('tree')
    cpus = '8+10+12+14' if group in ('tree4', 'parallel') else '8'
    arms = {'spite', 'rg16', 'blood'}
    if sweep:
        arms = {'k16', 'k32', 'k64', 'k128', 'k256', 'k512', 'k1024', 'pairs', 'mapped', 'b2'}
    elif group in ('log', 'repeat'):
        arms.update(['b2', 'control'])
    rounds = 15 if sweep else 30
    cases = ['rustL', 'rustR', 'cppL', 'cppR', 'pythonL', 'pythonR'] if tree else ['L', 'R']
    keys = [('L', 'count')] if sweep else [(c, m) for c in cases for m in ('count', 'lines')]
    if group == 'repeat':
        keys = keys[:2]
    samples = defaultdict(lambda: defaultdict(dict))
    slots = set()
    for row in read(root, group):
        key = row['case'], row['mode']
        r, slot, ns = int(row['round']), int(row['slot']), int(row['ns'])
        receipt = int(row['bytes']), row['sha256']
        rep = samples[key][row['arm']]
        if (r in rep or ns <= 0 or row['cpus'] != cpus or not 0 <= slot < len(arms)
                or (key, r, slot) in slots or checks.setdefault(key, receipt) != receipt):
            raise ValueError(row)
        slots.add((key, r, slot))
        rep[r] = ns/1e6
    if set(samples) != set(keys):
        raise ValueError(group)
    base = 'k256' if sweep else 'spite'
    for key in keys:
        rows = samples[key]
        if set(rows) != arms or any(set(d) != set(range(-5, rounds)) for d in rows.values()):
            raise ValueError((group, key))
        for arm in sorted(arms):
            times = [rows[arm][i] for i in range(rounds)]
            ratios = [v/rows[base][i] for i, v in enumerate(times)]
            rng = random.Random(43118)
            boot = sorted(median(rng.choices(ratios, k=rounds)) for _ in range(4000))
            stats = [*quantiles(times, method='inclusive'), median(ratios), boot[99], boot[3899]]
            yield [group, *key, arm, *(f'{x:.4f}' for x in stats)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path, nargs='?', default=Path('target/b3'))
    root = parser.parse_args().root
    profile(root)
    checks = dict(EXPECTED)
    groups = ('sweep', 'log', 'parallel', 'tree1', 'tree4', 'repeat')
    data = [row for group in groups for row in summary(root, group, checks)]
    with (root/'summary.csv').open('w', newline='') as out:
        w = csv.writer(out)
        w.writerow(['group', 'case', 'mode', 'arm', 'q1_ms', 'median_ms', 'q3_ms',
                    'relative', 'low95', 'high95'])
        w.writerows(data)


if __name__ == '__main__':
    main()
