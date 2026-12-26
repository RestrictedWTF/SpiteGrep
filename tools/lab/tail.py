import argparse
import csv
import re
import subprocess
from bisect import bisect_left, bisect_right
from collections import defaultdict
from pathlib import Path

ROOT = Path('target/b7')
CHILD = re.compile(r'entry\.exe\s+\(\s*(\d+)\)', re.I)
PARENT = re.compile(r'launch\.exe\s+\(\s*(\d+)\)', re.I)


def extract(trace, driver):
    stats = (trace/'stats.txt').read_text(errors='replace')
    for key in ('Buffers', 'Events'):
        if not re.search('Total # Lost '+key+r'\s*:\s*0\b', stats):
            raise ValueError('trace loss')
    with (trace/'runs.csv').open() as f:
        runs = list(csv.DictReader(f))
    wanted = sorted({r['pid'] for r in runs})
    raw = subprocess.check_output(['target/b5/clock.exe', trace/'kernel.etl', *wanted])
    starts = defaultdict(list)
    for line in raw.splitlines():
        pid, t = map(int, line.split(b','))
        starts[pid].append(t)
    parent = tid = None
    children = defaultdict(list)
    resumed = defaultdict(list)
    stack = defaultdict(list)
    wakers = {}
    events, switches, ready = [], [], []
    with (trace/'dump.csv').open(errors='replace') as f:
        for line in f:
            if 'entry.exe' not in line and 'launch.exe' not in line:
                continue
            row = [x.strip().strip('"') for x in line.split(',')]
            if len(row) < 4 or not row[1].isdigit():
                continue
            kind, t = row[0], int(row[1])
            p = PARENT.fullmatch(row[2])
            c = CHILD.fullmatch(row[2])
            if kind == 'T-Start' and p and parent is None:
                parent, tid = int(p[1]), int(row[3])
            if kind in ('P-Start', 'P-End') and c and int(row[3]) == parent:
                events.append((kind, t, int(c[1])))
            if kind == 'CSwitch':
                if c and driver:
                    resumed[int(c[1]), int(row[3])].append(t)
                prev = CHILD.fullmatch(row[8])
                if prev and row[12] == 'Waiting':
                    children[int(prev[1])].append((t, int(row[9]), row[13]))
            if kind == 'ReadyThread':
                target = CHILD.fullmatch(row[4])
                if target:
                    children[int(target[1])].append((t, int(row[5]), None))
                if PARENT.fullmatch(row[4]):
                    wakers[t] = int(c[1]) if c else None
            if kind == 'ReadyThread' and PARENT.fullmatch(row[4]) and int(row[5]) == tid:
                ready.append(t)
            if kind == 'CSwitch':
                if PARENT.fullmatch(row[8]) and int(row[9]) == tid:
                    switches.append((t, 'out', row[12], row[13]))
                if p and int(row[3]) == tid:
                    switches.append((t, 'in', '', ''))
    if driver:
        targets = {(t, thread) for (_, thread), times in resumed.items() for t in times}
        with (trace/'dump.csv').open(errors='replace') as f:
            for line in f:
                if not line.lstrip().startswith('Stack,'):
                    continue
                row = [s.strip() for s in line.split(',')]
                if not row[1].isdigit() or not row[2].isdigit():
                    continue
                key = int(row[1]), int(row[2])
                if key in targets:
                    stack[key].append(row[5].split('+')[0].lower())
    if len(events) != len(runs)*2:
        raise ValueError((len(events), len(runs)))
    spans = []
    for a, b in zip(switches, switches[1:]):
        if a[1] == 'out' and b[1] == 'in':
            index = bisect_left(ready, a[0])
            wake = ready[index] if index < len(ready) and ready[index] <= b[0] else None
            spans.append((a[0], b[0], wake, a[2], a[3]))
    ends = [s[1] for s in spans]
    for i, run in enumerate(runs):
        pid, hz, begin, done, end = (int(run[k]) for k in ('pid', 'hz', 'start', 'done', 'end'))
        (kind, proc, first), (stop, exit_time, last) = events[2*i:2*i+2]
        if (kind, stop, first, last) != ('P-Start', 'P-End', pid, pid):
            raise ValueError('unmatched process')
        stamp, = [v for v in starts[pid] if begin <= v <= done]
        finish = proc + round((end-stamp)*1e6/hz)
        body = proc + round((done-stamp)*1e6/hz)
        if not proc <= body <= exit_time <= finish+2:
            raise ValueError((i, proc, body, exit_time, finish))
        off = blocked = runnable = unknown = 0
        longest, reason, child_wake = 0, 'none', 0
        for j in range(bisect_left(ends, exit_time), len(spans)):
            a, b, wake, state, why = spans[j]
            if a >= finish:
                break
            x, y = max(a, exit_time), min(b, finish)
            if y <= x:
                continue
            off += y-x
            if y-x > longest:
                longest, reason = y-x, why
                child_wake = int(wakers.get(wake) == pid)
            if state != 'Waiting':
                runnable += y-x
            elif wake is None:
                unknown += y-x
            else:
                split = min(y, max(wake, x))
                blocked += split-x
                runnable += y-split
        pending = {}
        duration, cause = 0, 'none'
        caller = 'unavailable'
        for t, thread, wait in children[pid]:
            if not exit_time <= t <= finish:
                continue
            if wait is not None:
                pending[thread] = (t, wait)
            elif thread in pending:
                switch, why = pending.pop(thread)
                if t-switch > duration:
                    duration, cause = t-switch, why
                    if driver:
                        times = resumed[pid, thread]
                        pos = bisect_right(times, switch)
                        if pos >= len(times) or not t <= times[pos] <= finish:
                            raise ValueError('missing resume')
                        frames = stack[times[pos], thread]
                        caller = 'other' if frames else 'missing'
                        for idx, frame in enumerate(frames[1:-2], 1):
                            if (frame.startswith(driver.lower()+'!')
                                    and frames[idx-1].endswith('!kewaitforsingleobject')
                                    and frames[idx+1].endswith('!pspcallprocessnotifyroutines')
                                    and frames[idx+2].endswith('!pspexitprocess')):
                                caller = 'driver_wait'
        yield [run['round'], run['slot'], run['arm'], exit_time-body, finish-exit_time,
               off, blocked, runnable, unknown, longest, reason, child_wake, duration, cause, caller]


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--driver')
    args = parser.parse_args()
    trace = ROOT / ('stacks' if args.driver else 'trace')
    with (ROOT / ('stacks.csv' if args.driver else 'phases.csv')).open('w', newline='') as f:
        w = csv.writer(f)
        w.writerow('round slot arm body_exit_us exit_end_us off_us blocked_us ready_us unknown_us longest_us reason child_wake child_block_us child_reason caller'.split())
        w.writerows(extract(trace, args.driver))
