import argparse
import csv
from collections import defaultdict
from pathlib import Path
from statistics import median, quantiles

from b4stats import bootstrap

METRICS = ('wall_ns', 'pre_ns', 'body_ns', 'post_ns')
SIDES = ('left', 'right')


def read(root, name):
    with (root/f'{name}.csv').open(newline='') as f:
        return list(csv.DictReader(f))


def write(root, name, header, rows):
    with (root/f'{name}.csv').open('w', newline='') as f:
        w = csv.writer(f)
        w.writerow(header.split())
        for row in rows:
            w.writerow([f'{x:.5f}' if isinstance(x, float) else x for x in row])


def distribution(times):
    return len(times), median(times), quantiles(times, n=100, method='inclusive')[94]


def timings(row):
    wall, pre, body, post = (int(row[k]) for k in METRICS)
    if min(wall, pre, body, post) <= 0 or abs(wall-pre-body-post) > 2:
        raise ValueError(row)
    return {k: int(row[k])/1e6 for k in METRICS}


def startup(root):
    pooled = defaultdict(list)
    for phase in ('before', 'left', 'right', 'after'):
        samples = {}
        slots = set()
        for row in read(root, phase):
            r, arm, slot = int(row['round']), row['arm'], int(row['slot'])
            if ((r, arm) in samples or (r, slot) in slots or slot not in (0, 1)
                    or int(row['present']) != int(arm != phase)):
                raise ValueError(row)
            samples[r, arm] = timings(row)
            slots.add((r, slot))
        if set(samples) != {(r, a) for r in range(-5, 100) for a in SIDES}:
            raise ValueError(phase)
        a, b = reversed(SIDES) if phase == 'left' else SIDES
        for k in METRICS:
            x, y = [[samples[r, arm][k] for r in range(100)] for arm in (a, b)]
            if phase in SIDES:
                pooled[k].extend(zip(x, y))
            diff = [i-j for i, j in zip(x, y)]
            yield phase, k, a, b, len(x), median(x), median(y), *bootstrap(diff)
    for k, pairs in pooled.items():
        x, y = zip(*pairs)
        yield 'both', k, 'present', 'excluded', len(pairs), median(x), median(y), *bootstrap([i-j for i, j in pairs])


def control(root):
    blocks = defaultdict(list)
    samples = set()
    order = {}
    slots = set()
    for row in read(root, 'control'):
        b, index, r, slot = (int(row[k]) for k in ('block', 'order', 'round', 'slot'))
        p, arm = row['parent'], row['arm']
        key = b, p, r, arm
        if (key in samples or (b, p, r, slot) in slots or slot not in (0, 1)
                or index not in (0, 1) or order.setdefault((b, index), p) != p):
            raise ValueError(row)
        samples.add(key)
        slots.add((b, p, r, slot))
        for k, ms in timings(row).items():
            if r >= 0:
                blocks[k, p, b].append(ms)
    parents = ['python', 'rust']
    if samples != {(b, p, r, a) for b in range(12) for p in parents for r in range(-5, 10) for a in SIDES}:
        raise ValueError('bad launcher control')
    for k in METRICS:
        delta = [median(blocks[k, 'python', b])-median(blocks[k, 'rust', b]) for b in range(12)]
        for p in parents:
            values = [v for b in range(12) for v in blocks[k, p, b]]
            yield k, p, *distribution(values), *bootstrap(delta)


def search(root):
    for seed in (601, 602):
        by_round = defaultdict(dict)
        slots = {}
        for row in read(root, f'search{seed}'):
            r, slot, ns = (int(row[k]) for k in ('round', 'slot', 'ns'))
            key = tuple(row[k] for k in ('arm', 'query', 'mode', 'phase'))
            job = key if key[-1] == 'once' else key[:1]
            if (ns <= 0 or key in by_round[r] or slot not in range(22)
                    or slots.setdefault((r, slot), job) != job):
                raise ValueError(row)
            by_round[r][key] = ns / 1e6
        if set(by_round) != set(range(-5, 40)) or len(slots) != 45*22:
            raise ValueError('incomplete rounds')
        grouped = defaultdict(list)
        for r, data in by_round.items():
            required = set()
            for q in 'LR':
                for mode in ('count', 'lines'):
                    for arm in ('b5', 'b6', 'map', 'bgrep', 'rg'):
                        required.add((arm, q, mode, 'once'))
                    for arm in ('live', 'reuse'):
                        required.add((arm, q, mode, 'warm'))
                    required.add(('reuse', q, mode, 'remap'))
            for arm in ('live', 'reuse'):
                required.add((arm, '-', '-', 'ready'))
                required.add((arm, 'LR'[r%2], 'count', 'first'))
                required.add((arm, 'RL'[r%2], 'count', 'second'))
            if set(data) != required:
                raise ValueError((seed, r, set(data) ^ required))
            if r < 0:
                continue
            for arm in ('live', 'reuse'):
                ready = data[arm, '-', '-', 'ready']
                first = data[arm, 'LR'[r%2], 'count', 'first']
                second = data[arm, 'RL'[r%2], 'count', 'second']
                data[arm, 'LR'[r%2], 'count', 'launch_first'] = ready+first
                data[arm, 'LR'[r%2], 'count', 'launch_two'] = ready+first+second
            for key, value in data.items():
                grouped[key].append(value)
        for key, values in sorted(grouped.items()):
            yield seed, *key, *distribution(values)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path, nargs='?', default=Path('target/b6'))
    root = parser.parse_args().root
    write(root, 'summary', 'seed arm query mode phase n median_ms p95_ms', search(root))
    write(root, 'startup', 'excluded metric a b pairs a_ms b_ms paired_ms low_ms high_ms', startup(root))
    write(root, 'launcher', 'metric parent n median_ms p95_ms python_minus_rust_ms low_ms high_ms', control(root))
