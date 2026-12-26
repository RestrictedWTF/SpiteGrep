import csv
import random
import statistics as st
import sys
from collections import defaultdict
from pathlib import Path

root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('target')
rng = random.Random(2226)


def interval(samples):
    medians = sorted(st.median(rng.choices(samples, k=len(samples))) for _ in range(4000))
    return medians[100], medians[3899]


def summarize(bench):
    groups = defaultdict(lambda: defaultdict(dict))
    data = list(csv.DictReader((root / f'{bench}.csv').open()))
    for row in data:
        if int(row['round']) < 0:
            continue
        if bench == 'b0':
            case = row['query'], row['mode']
            arm = row['tool']
            value = int(row['ns'])/1e6
        else:
            case = row['dataset'], row['mode']
            arm = row['backend']
            value = int(row['bytes'])*int(row['iterations'])/int(row['ns'])
        group = groups[case][arm]
        if int(row['round']) in group or value <= 0:
            raise ValueError(row)
        group[int(row['round'])] = value
    baseline = 'rg16' if bench == 'b0' else 'rust'
    label = 'ms' if bench == 'b0' else 'GB/s'
    with (root / f'{bench}-summary.csv').open('w', newline='') as out:
        rows = csv.writer(out)
        rows.writerow(['case', 'mode', 'arm', 'unit', 'median', 'p25', 'p75',
                       'paired_speed_ratio', 'lo95', 'hi95'])
        for case, arms in groups.items():
            for arm, values in sorted(arms.items()):
                if set(values) != set(range(30)):
                    raise ValueError((case, arm))
                ref = arms[baseline]
                ratios = [(ref[i]/v if bench == 'b0' else v/ref[i]) for i,v in values.items()]
                low, mid, high = st.quantiles(values.values(), method='inclusive')
                numbers = [mid, low, high, st.median(ratios), *interval(ratios)]
                rows.writerow([*case, arm, label, *(f'{n:.5f}' for n in numbers)])


if (root / 'b0.csv').exists():
    summarize('b0')
rng.seed(2226)
summarize('b1')
