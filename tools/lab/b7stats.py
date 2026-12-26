import argparse
import csv
from collections import Counter, defaultdict
from pathlib import Path
from statistics import median, quantiles


def samples(root, name):
    with (root/f'{name}.csv').open() as f:
        return list(csv.DictReader(f))


def write(root, name, header, rows):
    data = list(rows)
    with (root/f'{name}.csv').open('w', newline='') as f:
        w = csv.writer(f)
        w.writerow(header.split())
        for row in data:
            w.writerow([f'{x:.5f}' if isinstance(x, float) else x for x in row])


def complete(rows, n, arms):
    seen = set()
    for r in rows:
        key = int(r['round']), int(r['slot'])
        if key in seen:
            raise ValueError(key)
        seen.add(key)
    if (seen != {(i, j) for i in range(-5, n) for j in range(len(arms))}
            or Counter((int(r['round']), r['arm']) for r in rows)
            != Counter((i, a) for i in range(-5, n) for a in arms)):
        raise ValueError('missing arms or rounds')
    return [r for r in rows if int(r['round']) >= 0]


def stats(times):
    p = quantiles(times, n=100, method='inclusive')
    return median(times), p[94], p[98]


def touch(root):
    arms = ['direct', '4k', '16k', '64k', 'prefetch', 'read']
    rows = complete(samples(root, 'touch'), 60, arms)
    for arm in arms:
        group = [r for r in rows if r['arm'] == arm]
        keys = ('open', 'setup', 'prepare', 'first', 'second', 'drop', 'close')
        times = [[int(r[k+'_ns'])/1e6 for k in keys] for r in group]
        total = [sum(t[:4]) for t in times]
        faults = [median(int(r[k+'_faults']) for r in group) for k in keys[1:5]]
        yield arm, *map(median, zip(*times)), *stats(total), *faults


ARMS = ('normal', 'pinned', 'wait', 'both')


def tails(root):
    for seed in (701, 702):
        group = complete(samples(root, f'tail{seed}'), 500, ARMS)
        for arm in ARMS:
            rows = [r for r in group if r['arm'] == arm]
            for r in rows:
                parts = [int(r[k+'_ns']) for k in ('pre', 'body', 'post')]
                if min(parts) <= 0 or abs(int(r['wall_ns'])-sum(parts)) > 2:
                    raise ValueError(r)
            for phase in ('wall', 'pre', 'body', 'post', 'drain'):
                times = [int(r[phase+'_ns'])/1e6 for r in rows]
                yield seed, arm, phase, *stats(times), sum(t > 5 for t in times)


def trees(root):
    for seed, name, workers in [(711, 'python', 1), (712, 'python', 4), (713, 'rust', 4),
                                (714, 'cpp', 4), (715, 'python', 4)]:
        seen = defaultdict(dict)
        slots = {}
        measures = defaultdict(list)
        for r in samples(root, f'tree{seed}'):
            i, slot, ns = (int(r[k]) for k in ('round', 'slot', 'ns'))
            key = a, q, m, phase = r['arm'], r['query'], r['mode'], r['phase']
            job = key if a == 'once' else a
            if (key in seen[i] or ns <= 0 or r['tree'] != name or int(r['workers']) != workers
                    or slot not in range(6) or slots.setdefault((i, slot), job) != job):
                raise ValueError(r)
            seen[i][key] = ns/1e6
            if i >= 0:
                measures[key].append(ns/1e6)
                if phase == 'ready':
                    for column, scale in [('warm_ws_bytes', 1048576), ('warm_handles', 1)]:
                        measures[a, '-', '-', column].append(int(r[column])/scale)
        if set(seen) != set(range(-5, 40)) or len(slots) != 45*6:
            raise ValueError('incomplete tree data')
        for i, data in seen.items():
            req = {('once', q, m, 'once') for q in 'LR' for m in ('count', 'lines')}
            for a in ('snapshot', 'mapped'):
                first = 'LR'[i % 2]
                req.update((a, q, m, 'warm') for q in 'LR' for m in ('count', 'lines'))
                req.update((a, '-', '-', p) for p in ('ready', 'close'))
                req.update((a, first, 'count', p) for p in ('first', 'total1', 'total2'))
                req.add((a, 'RL'[i % 2], 'count', 'second'))
                if not data[a, '-', '-', 'ready'] < data[a, first, 'count', 'total1'] < data[a, first, 'count', 'total2']:
                    raise ValueError(i)
                if i >= 0:
                    for p in ('total1', 'total2'):
                        measures[a, 'both', 'count', p].append(data[a, first, 'count', p])
            if i >= 0:
                measures['once', 'both', 'count', 'total2'].append(
                    sum(data['once', q, 'count', 'once'] for q in 'LR'))
            if set(data) != req:
                raise ValueError((i, set(data) ^ req))
        for key, times in sorted(measures.items()):
            unit = {'warm_ws_bytes': 'MiB', 'warm_handles': 'handles'}.get(key[-1], 'ms')
            yield seed, name, workers, *key, unit, len(times), *stats(times)


def trace(root):
    for capture, n in [('phases', 300), ('stacks', 150)]:
        group = complete(samples(root, capture), n, ARMS)
        for row in group:
            if (int(row['off_us']) != sum(int(row[k]) for k in ('blocked_us', 'ready_us', 'unknown_us'))
                    or int(row['off_us']) > int(row['exit_end_us'])+2):
                raise ValueError(row)
        for arm in (*ARMS, 'all'):
            runs = [r for r in group if arm == 'all' or r['arm'] == arm]
            slow = [r for r in runs if int(r['exit_end_us']) > 5000]
            metrics = ['body_exit_us', 'exit_end_us', 'blocked_us', 'ready_us', 'child_block_us']
            yield [capture, arm, len(runs), len(slow),
                   sum(int(r['child_block_us']) > 5000 for r in slow),
                   sum(int(r['child_wake']) for r in slow),
                   sum(r['caller'] == 'driver_wait' for r in slow) if capture == 'stacks' else '',
                   *(median(int(r[k]) for r in slow) if slow else '' for k in metrics)]


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('root', type=Path, nargs='?', default=Path('target/b7'))
    root = parser.parse_args().root
    write(root, 'teardown', 'capture arm n slow child_over_5ms wakes_parent driver_wait '
          'body_exit_us exit_end_us parent_blocked_us parent_ready_us child_block_us', trace(root))
    write(root, 'mapping', 'arm open_ms setup_ms prepare_ms first_ms second_ms drop_ms close_ms '
          'to_first_ms p95_ms p99_ms setup_faults prepare_faults first_faults second_faults', touch(root))
    write(root, 'latency', 'seed arm phase median_ms p95_ms p99_ms over_5ms', tails(root))
    write(root, 'sessions', 'seed tree workers arm query mode phase unit n median p95 p99', trees(root))
