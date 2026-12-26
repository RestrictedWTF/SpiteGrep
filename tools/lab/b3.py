import argparse
import csv
import hashlib
import random
import subprocess
import time
from pathlib import Path

from baseline import PATTERNS, corpus
from host import affinity, core, mask, topology

ROOT = Path('target/b3')
EXE = Path('target/release/spitegrep.exe')
LOG = Path('target/log50m.txt')
FLAGS = ['--no-config', '--color=never']


def digest(data):
    return hashlib.sha256(data).hexdigest()


def execute(cmd, cpus):
    with affinity(*cpus):
        start = time.perf_counter_ns()
        p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                             stdin=subprocess.DEVNULL)
    with p:
        active = mask(int(p._handle))
        data, err = p.communicate(timeout=90)
        ns = time.perf_counter_ns() - start
    if p.returncode or err or active != sum(1 << c for c in cpus):
        raise ValueError((cmd, p.returncode, err[:200], active))
    return ns, data


def schedule(path, arms, cases, cpus, runs=30, seed=43117, runner=execute):
    rng = random.Random(seed)
    with path.open('w', newline='') as out:
        writer = csv.writer(out)
        writer.writerow(['round', 'case', 'mode', 'slot', 'arm', 'cpus', 'ns', 'bytes', 'sha256'])
        for r in range(-5, runs):
            for key, mode, args, verify in rng.sample(cases, len(cases)):
                for slot, name in enumerate(rng.sample(list(arms), len(arms))):
                    cmd = [*arms[name], *FLAGS, '-j'+str(len(cpus)), *args]
                    ns, actual = runner(cmd, cpus)
                    checked = verify(actual)
                    writer.writerow([r, key, mode, slot, name, '+'.join(map(str, cpus)),
                                     ns, len(checked), digest(checked)])
            out.flush()


def exact(expected):
    def check(data):
        if data != expected:
            raise ValueError((len(data), data[:100], len(expected)))
        return data
    return check


def log_cases():
    answers = corpus(LOG)
    for key, pattern in PATTERNS.items():
        lines = answers[key]
        count = str(lines.count(b'\n')).encode()+b'\n'
        yield key, 'count', ['-c', pattern, LOG], exact(count)
        yield key, 'lines', [pattern, LOG], exact(lines)


def sweep():
    arms = {'k'+str(k): [EXE, '--buffer-kib='+str(k)] for k in (16, 32, 64, 128, 256, 512, 1024)}
    arms.update({'mapped': [EXE, '--mmap'], 'pairs': [EXE, '--strategy=sparse'],
                 'b2': [ROOT / 'b2.exe']})
    schedule(ROOT / 'sweep.csv', arms, [next(log_cases())], [core()], 15)




def main():
    from trees import trees
    parser = argparse.ArgumentParser()
    parser.add_argument('--blood', type=Path)
    parser.add_argument('--rg16', type=Path)
    parser.add_argument('--rust', type=Path)
    parser.add_argument('--cpp', type=Path)
    parser.add_argument('--python', type=Path)
    parser.add_argument('--runs', type=int, default=30)
    parser.add_argument('--sweep', action='store_true')
    parser.add_argument('--pilot', action='store_true')
    parser.add_argument('--repeat', action='store_true')
    args = parser.parse_args()
    ROOT.mkdir(parents=True, exist_ok=True)
    if args.sweep:
        return sweep()
    cpu = core()
    topo = {i: (p, level) for i, p, level in topology()}
    many = [cpu, cpu+2, cpu+4, cpu+6]
    if len({topo[i][0] for i in many}) != 4 or any(topo[i][1] != topo[cpu][1] for i in many):
        raise ValueError('need four separate P-cores')
    programs = {'spite': [EXE], 'blood': [args.blood], 'rg16': [args.rg16]}
    single = dict(programs, control=[EXE], b2=[ROOT / 'b2.exe'])
    if args.repeat:
        with (ROOT / 'programs.csv').open() as f:
            for row in csv.DictReader(f):
                if row['sha256'] != digest(single[row['arm']][0].read_bytes()):
                    raise ValueError('program changed')
        return schedule(ROOT / 'repeat.csv', single, list(log_cases())[:2], [cpu], seed=91731)
    with (ROOT / 'programs.csv').open('w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['arm', 'version', 'sha256'])
        for arm, (exe,) in single.items():
            version = subprocess.check_output([exe, '--version']).splitlines()[0].decode()
            w.writerow([arm, version, digest(exe.read_bytes())])
    src = list(trees(ROOT, vars(args)))
    log = list(log_cases())
    for label, cpus, arms, cases in [('log', [cpu], single, log), ('parallel', many, programs, log),
                                    ('tree1', [cpu], programs, src), ('tree4', many, programs, src)]:
        print(label, cpus, flush=True)
        if args.pilot:
            for key, mode, opts, verify in cases:
                for arm, exe in arms.items():
                    print(key, mode, arm, end=' ')
                    verify(execute([*exe, *FLAGS, '-j'+str(len(cpus)), *opts], cpus)[1])
                print()
        else:
            schedule(ROOT / (label+'.csv'), arms, cases, cpus, args.runs)


if __name__ == '__main__':
    main()
