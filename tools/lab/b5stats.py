import argparse
import csv
from collections import defaultdict
from pathlib import Path
from statistics import mean, median, quantiles

from b4stats import bootstrap, validate
from results import read


def suite(root):
    expected = {}
    arms = ('queue', 'static', 'b4', 'blood', 'rg16', 'control')
    for group in ('main', 'repeat', 'redirect', 'other'):
        n = 30 if group == 'other' else 40
        cases = ('rustL', 'cppL') if group == 'other' else ('pythonL', 'pythonR')
        cells = defaultdict(lambda: defaultdict(dict))
        seen = set()
        for row in read(root, group):
            key = row['case'], row['mode']
            r, slot, ns = int(row['round']), int(row['slot']), int(row['ns'])
            receipt = int(row['bytes']), row['sha256']
            values = cells[key][row['arm']]
            if (r in values or ns <= 0 or row['cpus'] != '8+10+12+14'
                    or not 0 <= slot < len(arms) or (key, r, slot) in seen
                    or expected.setdefault(key, receipt) != receipt):
                raise ValueError(row)
            seen.add((key, r, slot))
            values[r] = ns / 1e6
        if set(cells) != {(c, m) for c in cases for m in ('count', 'lines')}:
            raise ValueError(group)
        for key, samples in sorted(cells.items()):
            validate(samples, arms, n)
            for arm in arms:
                times = [samples[arm][r] for r in range(n)]
                ratios = [t/samples['queue'][r] for r, t in enumerate(times)]
                stats = [*quantiles(times, method='inclusive'), *bootstrap(ratios)]
                yield [group, *key, arm, *(f'{v:.4f}' for v in stats)]


def phases(root):
    rows = read(root, 'phases')
    if len(rows) != 64:
        raise ValueError('incomplete trace')
    for key in ('version', 'count'):
        data = [row for row in rows if row['kind'] == key]
        if sorted(int(row['round']) for row in data) != list(range(32)):
            raise ValueError('incomplete rounds')
        for row in data:
            def total(names):
                return sum(int(row[name+'_us']) for name in names.split())
            if (total('to_process process_to_thread thread_to_cpu init_running init_off_cpu')
                    != int(row['to_main_us']) or total('to_main body exit_minus_body parent_tail')
                    != int(row['wall_us']) or int(row['read_us']) > int(row['body_us'])
                    or (int(row['read_bytes']), int(row['read_count'])) !=
                    ((50347177, 194) if key == 'count' else (0, 0))):
                raise ValueError(row)
        for field in data[0]:
            if field in ('kind', 'round'):
                continue
            values = [int(row[field]) for row in data if row[field]]
            if values:
                yield [key, field, len(values), sum(values), f'{mean(values):.3f}', median(values)]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('root', nargs='?', type=Path, default=Path('target/b5'))
    root = parser.parse_args().root
    for name, header, items in [
        ('summary', 'group case mode arm q1_ms median_ms q3_ms relative low95 high95', suite(root)),
        ('trace', 'kind field n sum mean median', phases(root))
    ]:
        rows = list(items)
        with (root/(name+'.csv')).open('w', newline='') as out:
            w = csv.writer(out)
            w.writerow(header.split())
            w.writerows(rows)


if __name__ == '__main__':
    main()
