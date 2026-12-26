import argparse
import csv
import re
import subprocess
from collections import Counter, defaultdict
from pathlib import Path

from trace_run import ROOT, TRACE

PID = re.compile(r'entry\.exe\s+\(\s*(\d+)\)', re.I)


def load(dump, wanted):
    events = defaultdict(list)
    stacks = defaultdict(list)
    parent_events = []
    with dump.open(errors='replace') as stream:
        for line in stream:
            if 'entry.exe' not in line and not line.lstrip().startswith(('Stack,', 'ReadyThread,', 'T-Start,')):
                continue
            row = [x.strip().strip('"') for x in line.split(',')]
            if len(row) < 4 or not row[1].isdigit():
                continue
            kind, t = row[0], int(row[1])
            if kind == 'Stack' and row[2].isdigit():
                stacks[int(row[2]), t].append(row[5].split('+')[0].lower())
                continue
            if kind in ('ReadyThread', 'T-Start'):
                i = 4 if kind == 'ReadyThread' else 2
                process = re.search(r'\(\s*(\d+)\)$', row[i])
                if process and row[i+1].isdigit():
                    parent_events.append((int(process[1]), t, kind, int(row[i+1])))
            for pid in set(map(int, PID.findall(line))) & wanted:
                events[pid].append((t, kind, row))
    parents = {int(row[3]) for group in events.values() for _, k, row in group if k == 'P-Start'}
    return events, stacks, [x for x in parent_events if x[0] in parents]


def owned(row, idx, pid):
    hit = PID.fullmatch(row[idx])
    return hit and int(hit[1]) == pid


def overlap(spans, start, end):
    return sum(max(0, min(end, b) - max(start, a)) for a, b in spans)


def analyze(run, raw, events, stacks, parents, extension):
    pid = int(run['pid'])
    def times(kind):
        return [t for t, k, row in events if k == kind and owned(row, 2, pid)]
    proc, = times('P-Start')
    exit_time, = times('P-End')
    def aligned(key):
        return proc + round((int(run[key])-raw)*1e6/int(run['hz']))
    start, entry, done, end = map(aligned, ('start', 'entry', 'done', 'end'))
    parent, = [int(row[3]) for _, k, row in events if k == 'P-Start']
    helpers = {tid for p,t,k,tid in parents if p == parent and start <= t < exit_time and k == 'T-Start'}
    wake = [t-exit_time for p,t,k,tid in parents if p == parent and k == 'ReadyThread'
            and tid in helpers and exit_time <= t <= end]
    thread, tid = min((t, int(row[3])) for t, k, row in events
                      if k == 'T-Start' and owned(row, 2, pid))
    sched, ready, images, extra, reads, faults, samples = [], [], [], [], [], [], []
    blocked = []
    pending = {}
    onsince = None
    off = None
    nbytes = hard = disk = dll_disk = 0
    for t, k, row in events:
        if k == 'ReadyThread' and owned(row, 4, pid) and int(row[5]) == tid:
            ready.append(t)
            if off is not None:
                blocked.append((off, t))
                off = None
        if k == 'CSwitch':
            if owned(row, 8, pid) and int(row[9]) == tid:
                if onsince is None:
                    raise ValueError('missing switch in')
                sched.append((onsince,t))
                onsince = None
                if row[12] == 'Waiting':
                    off = t
            if owned(row, 2, pid) and int(row[3]) == tid:
                if onsince is not None:
                    raise ValueError('missing switch out')
                onsince = t
                off = None
        if not owned(row, 2, pid):
            continue
        if k == 'I-Start' and t < entry:
            images.append(t)
            if extension and row[8].lower().endswith('\\'+extension):
                extra.append(t)
        if k == 'PageFault' and int(row[3]) == tid:
            faults.append((t,row[6]))
        if k == 'HardFault':
            hard += 1
        if k == 'DiskRead':
            disk += 1
            dll_disk += row[15].lower().endswith('.dll')
        if k == 'SampledProfile' and int(row[3]) == tid:
            samples.append((t, stacks[tid,t]))
        if k == 'FileIoRead' and row[14].lower().endswith('\\log50m.txt'):
            assert int(row[3]) == tid and row[7] not in pending and int(row[9],16) == nbytes
            pending[row[7]] = t
        if k == 'FileIoOpEnd' and row[12] == 'FileIoRead' and row[7] in pending:
            a = pending.pop(row[7])
            assert abs(t-a-int(row[9])) <= 1
            assert row[10].lower() in ('0x00000000','0xc0000011')
            reads.append((a,t))
            nbytes += int(row[11],16)
    if onsince is not None:
        sched.append((onsince,exit_time))
    first = sched[0][0]
    assert start <= proc <= thread <= first <= entry <= done <= end
    assert not pending and (len(reads),nbytes) == ((194,50347177) if run['kind']=='count' else (0,0))
    assert all(entry <= a <= b <= done for a,b in reads)
    on = overlap(sched,first,entry)
    read_total = sum(b-a for a,b in reads)
    counts = Counter()
    for t, frames in samples:
        if t >= done:
            continue
        phase = 'init' if t < entry else 'reads' if any(a <= t < b for a,b in reads) else 'other'
        counts[phase] += 1
        stack = ' '.join(frames)
        if phase == 'init':
            counts['loader'] += '!ldr' in stack
            counts['extension'] += bool(extension and extension+'!' in stack)
        elif phase == 'reads':
            counts['read_syscall'] += '!ntreadfile' in stack
            counts['cached'] += '!ccmapandcopyfromcache' in stack
            counts['copy'] += '!cccopybytestouserbuffer' in stack
            counts['fetch'] += '!ccfetchdataforread' in stack
            counts['unmap'] += '!mmunmapviewinsystemcache' in stack
            counts['ntfs'] += '!ntfscopyreada' in stack
    return dict(round=run['round'],kind=run['kind'],wall_us=end-start,
                to_process_us=proc-start,process_to_thread_us=thread-proc,
                thread_to_cpu_us=first-thread,ready_to_cpu_us=first-ready[0],
                init_running_us=on,init_off_cpu_us=entry-first-on,
                init_blocked_us=overlap(blocked,first,entry),to_main_us=entry-start,
                images=len(images),extension_to_main_us=entry-extra[0] if extra else '',
                threads=len(times('T-Start')),init_faults=sum(t<entry for t,_ in faults),
                hard_faults=hard,disk_reads=disk,dll_disk_reads=dll_disk,body_us=done-entry,
                body_running_us=overlap(sched,entry,done),read_count=len(reads),
                read_bytes=nbytes,read_us=read_total,
                read_off_cpu_us=read_total-sum(overlap(sched,a,b) for a,b in reads),
                after_body_us=end-done,exit_minus_body_us=exit_time-done,
                parent_tail_us=end-exit_time,parent_helpers=len(helpers),
                first_helper_ready_us=min(wake) if wake else '',
                **{key+'_samples':counts[key] for key in
                   ['init','loader','extension','reads','read_syscall','ntfs','cached','copy','fetch','unmap','other']})


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--extension', default='')
    args = parser.parse_args()
    stats = (TRACE/'stats.txt').read_text(errors='replace')
    for key in ['Buffers', 'Events']:
        if not re.search('Total # Lost '+key+r'\s*:\s*0\b', stats):
            raise ValueError('missing trace statistics or trace loss')
    with (TRACE/'runs.csv').open() as f:
        runs = list(csv.DictReader(f))
    assert len(runs) == len(set(r['pid'] for r in runs)) == 64
    raw = subprocess.check_output([ROOT/'clock.exe',TRACE/'kernel.etl',*[r['pid'] for r in runs]])
    stamps = dict(tuple(map(int,line.split(b','))) for line in raw.splitlines())
    events, stacks, parents = load(TRACE/'resolved.csv',set(stamps))
    rows = []
    for run in runs:
        pid = int(run['pid'])
        rows.append(analyze(run, stamps[pid], events[pid], stacks, parents, args.extension.lower()))
    with (ROOT/'phases.csv').open('w', newline='') as f:
        w = csv.DictWriter(f,fieldnames=rows[0])
        w.writeheader()
        w.writerows(rows)


if __name__ == '__main__':
    main()
