import argparse
import csv
import subprocess
import tempfile
import time
from pathlib import Path

from b3 import EXE, digest, schedule
from host import affinity, core, mask, topology
from trees import trees

ROOT = Path('target/b5')


def redirect(cmd, cpus):
    with tempfile.TemporaryFile(dir=ROOT) as out, tempfile.TemporaryFile(dir=ROOT) as err:
        with affinity(*cpus):
            start = time.perf_counter_ns()
            process = subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=out, stderr=err)
        with process:
            active = mask(int(process._handle))
            result = process.wait(timeout=60)
            ns = time.perf_counter_ns() - start
        err.seek(0)
        if result or active != sum(1 << cpu for cpu in cpus) or err.read():
            raise ValueError('redirected launch failed')
        out.seek(0)
        return ns, out.read()


def main():
    parser = argparse.ArgumentParser()
    for name in ('blood', 'rg16', 'rust', 'cpp', 'python'):
        parser.add_argument('--'+name, type=Path, required=True)
    parser.add_argument('--stage', choices=('pilot', 'main', 'repeat', 'other', 'redirect'), default='main')
    args = parser.parse_args()
    programs = {'queue': [EXE], 'static': [EXE, '--schedule=static'],
                'b4': [ROOT/'b4.exe'], 'blood': [args.blood], 'rg16': [args.rg16],
                'control': [EXE]}
    cpu = [8, 10, 12, 14]
    info = {i: (p, l) for i, p, l in topology()}
    if core() != cpu[0] or len({info[i][0] for i in cpu}) != 4 or len({info[i][1] for i in cpu}) != 1:
        raise ValueError('expected B4 host layout')
    paths = list(trees(ROOT, vars(args)))
    stage = args.stage
    rows = [['arm', 'version', 'sha256']]
    for arm, (exe, *_) in programs.items():
        rows.append([arm, subprocess.check_output([exe, '--version']).splitlines()[0].decode(),
                     digest(exe.read_bytes())])
    if stage == 'main':
        with (ROOT/'programs.csv').open('w', newline='') as f:
            csv.writer(f).writerows(rows)
    elif stage != 'pilot':
        with (ROOT/'programs.csv').open() as f:
            if rows != list(csv.reader(f)):
                raise ValueError('changed executables')
    cases = [case for case in paths if case[0].startswith('python')]
    if stage == 'pilot':
        schedule(ROOT/'pilot.csv', programs, cases[:2], cpu, 10, 502)
    elif stage == 'redirect':
        schedule(ROOT/'redirect.csv', programs, cases, cpu, 40, 506, runner=redirect)
    elif stage == 'other':
        cases = [case for case in paths if case[0] in ('rustL', 'cppL')]
        schedule(ROOT/'other.csv', programs, cases, cpu, 30, 505)
    else:
        schedule(ROOT/(stage+'.csv'), programs, cases, cpu, 40, 503 if stage == 'main' else 504)


if __name__ == '__main__':
    main()
