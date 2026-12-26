import argparse
import csv
import random
from collections import defaultdict
from pathlib import Path
from statistics import median, quantiles

from compare import EXPECTED
from results import read


def validate(samples, arms, n):
    if set(samples) != set(arms) or any(set(v) != set(range(-5, n)) for v in samples.values()):
        raise ValueError('missing samples')


def bootstrap(ratios):
    rng = random.Random(81273)
    draws = sorted(median(rng.choices(ratios, k=len(ratios))) for _ in range(4000))
    return median(ratios), draws[99], draws[3899]


def process(root):
    receipts = dict(EXPECTED)
    for group in ['python1', 'python4', 'repeat', 'repeat4', 'other', 'check']:
        cpus = '8+10+12+14' if group.endswith('4') else '8'
        cases = ['pythonL'] if group.startswith('repeat') else ['pythonL', 'pythonR']
        arms = ['auto', 'b3', 'first', 'blood', 'rg16', 'control']
        if group in ('other', 'check'):
            cases = ['cppL', 'rustL', 'L', 'R']
            arms = arms[:3]
        seen = set()
        cells = defaultdict(lambda: defaultdict(dict))
        for row in read(root, group):
            key = row['case'], row['mode']
            r, slot, ns = int(row['round']), int(row['slot']), int(row['ns'])
            receipt = int(row['bytes']), row['sha256']
            samples = cells[key][row['arm']]
            if (r in samples or ns <= 0 or row['cpus'] != cpus or not 0 <= slot < len(arms)
                    or (key, r, slot) in seen or receipts.setdefault(key, receipt) != receipt):
                raise ValueError(row)
            seen.add((key, r, slot))
            samples[r] = ns/1e6
        if set(cells) != {(c, m) for c in cases for m in ('count', 'lines')}:
            raise ValueError(group)
        for key, samples in sorted(cells.items()):
            validate(samples, arms, 30)
            for arm in arms:
                times = [samples[arm][r] for r in range(30)]
                ratios = [v/samples['auto'][r] for r, v in enumerate(times)]
                vals = [*quantiles(times, method='inclusive'), *bootstrap(ratios)]
                yield [group, *key, arm, *(f'{x:.4f}' for x in vals)]


def details(root, group, arms, n, metrics):
    samples = defaultdict(dict)
    for row in read(root, group):
        key = row.get('case', '')+row['arm']
        r = int(row['round'])
        if r in samples[key]:
            raise ValueError(row)
        if row.get('pre_main_ns') and abs(int(row['wall_ns']) - sum(
                int(row[k]) for k in ('pre_main_ns', 'body_ns', 'post_body_ns'))) > 2:
            raise ValueError(row)
        samples[key][r] = row
    validate(samples, arms, n)
    for arm in arms:
        rows = [samples[arm][r] for r in range(n)]
        for metric in metrics.split():
            if rows[0][metric] == '':
                continue
            values = [int(r[metric]) for r in rows]
            scaled = metric.endswith('ns')
            vals = quantiles(values, method='inclusive')
            yield [group, arm, metric.replace('ns', 'ms') if scaled else metric,
                   *(f'{v/1e6:.4f}' if scaled else v for v in vals)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path, nargs='?', default=Path('target/b4'))
    root = parser.parse_args().root
    with (root/'summary.csv').open('w', newline='') as out:
        w = csv.writer(out)
        w.writerow(['group', 'case', 'mode', 'arm', 'q1_ms', 'median_ms', 'q3_ms',
                    'relative', 'low95', 'high95'])
        w.writerows(process(root))
    with (root/'details.csv').open('w', newline='') as out:
        w = csv.writer(out)
        w.writerow(['group', 'arm', 'metric', 'q1', 'median', 'q3'])
        w.writerows(details(root, 'io', ('4k 64k 256k 1024k sequential random copy direct '
                            'map_first map_again ram_walk ram_repeat file_walk file_repeat').split(),
                            30, 'wall_ns read_ns os_reads os_bytes faults cycles'))
        w.writerows(details(root, 'startup', 'normal tiny wait one_pipe stamped count'.split(),
                            50, 'wall_ns popen_ns pre_main_ns body_ns post_body_ns'))
        w.writerows(details(root, 'probes', [c+a for c in ('pythonL', 'cppL', 'rustL', 'L')
                            for a in ('auto', 'first')], 30,
                            'ns candidates first_chunks paired_chunks shared_chunks lines'))


if __name__ == '__main__':
    main()
