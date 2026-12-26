import argparse
import csv
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median, quantiles

from b4stats import bootstrap

ARMS = ('reload', 'files', 'bytes', 'scan', 'rpc_auto', 'rpc_hint', 'memo',
        'memo_auto', 'memo_hint', 'cli_auto', 'cli_hint', 'cli_memo', 'once')


def load(root, name):
    with (root/f'{name}.csv').open() as f:
        return list(csv.DictReader(f))


def write(root, name, header, rows):
    with (root/f'{name}.csv').open('w', newline='') as f:
        out = csv.writer(f)
        out.writerow(header.split())
        for row in rows:
            out.writerow([f'{v:.5f}' if isinstance(v, float) else v for v in row])


def stats(times):
    return len(times), median(times), quantiles(times, n=100, method='inclusive')[94]


def validate(row):
    i = int(row['round'])
    q = 'LR'[(i//2) % 2]
    if (row['query'] != q or int(row['version']) != i % 2
            or int(row['matched']) != {'L': 4898, 'R': 2719}[q] - i % 2):
        raise ValueError(row)
    return i, q


def edit(root):
    summary, effects = [], []
    for seed, workers in ((811, 4), (812, 1), (813, 4)):
        arms, slots = Counter(), Counter()
        groups = defaultdict(dict)
        for row in load(root, f'edit{seed}'):
            i, q = validate(row)
            arm = row['arm']
            arms[i, arm] += 1
            slots[i, int(row['slot'])] += 1
            phases = {k[:-3]: int(v)/1e6 for k, v in row.items() if k.endswith('_ns')}
            split = arm in ('bytes', 'files', 'scan', 'reload', 'memo')
            warm = arm not in ('once', 'cli_hint', 'cli_auto', 'cli_memo')
            if (phases['first'] <= phases['refresh'] or min(phases.values()) < 0
                    or (phases['refresh'] > 0) != split or (phases['warm_count'] > 0) != warm
                    or (phases['warm_lines'] > 0) != warm):
                raise ValueError(row)
            if i >= 0:
                if split:
                    phases['query'] = phases['first']-phases['refresh']
                for phase, ms in phases.items():
                    if ms:
                        groups[arm, q, phase][i] = ms
        if (arms != Counter((i, a) for i in range(-5, 80) for a in ARMS)
                or slots != Counter((i, j) for i in range(-5, 80) for j in range(len(ARMS)))):
            raise ValueError('incomplete edit experiment')
        for key, times in sorted(groups.items()):
            summary.append([seed, workers, *key, *stats(list(times.values()))])
        for a, b, phase in [('files', 'bytes', 'first'), ('files', 'bytes', 'warm_count'),
                            ('reload', 'bytes', 'refresh'), ('rpc_hint', 'memo_hint', 'first'),
                            ('once', 'cli_memo', 'first')]:
            for q in 'LR':
                x, y = groups[a, q, phase], groups[b, q, phase]
                ratios = [x[i]/y[i] for i in sorted(x)]
                effects.append([seed, workers, q, a, b, phase, *bootstrap(ratios)])
    return summary, effects


def burst(root):
    groups = defaultdict(list)
    rows = load(root, 'burst')
    if [int(r['round']) for r in rows] != list(range(-5, 200)):
        raise ValueError('incomplete burst')
    for row in rows:
        i, q = validate(row)
        phases = {k[:-3]: int(v)/1e6 for k, v in row.items() if k.endswith('_ns')}
        if min(phases.values()) <= 0:
            raise ValueError(row)
        phases['write_first'] = phases['write'] + phases['first']
        if i >= 0:
            for phase, t in phases.items():
                groups[q, phase].append(t)
    return [[*k, *stats(v)] for k, v in sorted(groups.items())]


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path, nargs='?', default=Path('target/b8'))
    root = parser.parse_args().root
    summary, effects = edit(root)
    live = burst(root)
    write(root, 'summary', 'seed workers arm query phase n median_ms p95_ms', summary)
    write(root, 'effects', 'seed workers query numerator denominator phase ratio low high', effects)
    write(root, 'live', 'query phase n median_ms p95_ms', live)
