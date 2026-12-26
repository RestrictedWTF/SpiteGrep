import argparse
import csv
import subprocess
from pathlib import Path

from b3 import EXE, digest, log_cases, schedule
from host import affinity, core, topology
from trees import trees

ROOT = Path('target/b4')


def main():
    parser = argparse.ArgumentParser()
    for name in ('blood', 'rg16', 'rust', 'cpp', 'python'):
        parser.add_argument('--'+name, type=Path, required=True)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--repeat', action='store_true')
    mode.add_argument('--checks', action='store_true')
    args = parser.parse_args()
    ROOT.mkdir(exist_ok=True, parents=True)
    programs = {'auto': [EXE], 'first': [EXE, '--strategy=first'], 'b3': [ROOT/'b3.exe'],
                'blood': [args.blood], 'rg16': [args.rg16], 'control': [EXE]}
    fingerprints = []
    for name, (path, *_) in programs.items():
        version = subprocess.check_output([path, '--version']).splitlines()[0].decode()
        fingerprints.append([name, version, digest(path.read_bytes())])
    manifest = ROOT / 'programs.csv'
    if args.repeat or args.checks:
        with manifest.open() as stream:
            if list(csv.reader(stream))[1:] != fingerprints:
                raise ValueError('different binaries')
    else:
        with manifest.open('w', newline='') as stream:
            w = csv.writer(stream)
            w.writerow(['arm', 'version', 'sha256'])
            w.writerows(fingerprints)
    by_cpu = {i: (p, level) for i, p, level in topology()}
    if core() != 8 or len({by_cpu[c][0] for c in [8, 10, 12, 14]}) != 4:
        raise ValueError('expected the B3 host layout')
    sources = list(trees(ROOT, vars(args)))
    focus = [case for case in sources if case[0] == 'pythonL']
    if args.repeat:
        schedule(ROOT/'repeat.csv', programs, focus, [8], seed=84322)
        schedule(ROOT/'repeat4.csv', programs, focus, [8, 10, 12, 14], seed=84324)
        return
    if args.checks:
        probe = EXE.parent/'examples/probes.exe'
        with (ROOT/'resident.csv').open('w', newline='') as stream:
            w = csv.writer(stream)
            w.writerow(['program', 'sha256'])
            w.writerow([probe.name, digest(probe.read_bytes())])
        with affinity(8), (ROOT/'probes.csv').open('wb') as stream:
            subprocess.run([probe], stdout=stream, check=True)
        other = [case for case in sources if case[0] in ('rustL', 'cppL')]
        schedule(ROOT/'check.csv', {k: programs[k] for k in ('auto', 'first', 'b3')},
                 other + list(log_cases()), [8], seed=84325)
        return
    for jobs in [1, 4]:
        print('CPython', jobs, flush=True)
        schedule(ROOT/f'python{jobs}.csv', programs, [case for case in sources
                 if case[0].startswith('python')], [8, 10, 12, 14][:jobs], seed=84320+jobs)
    print('Regression checks', flush=True)
    other = [case for case in sources if case[0] in ('rustL', 'cppL')]
    schedule(ROOT/'other.csv', {k: programs[k] for k in ('auto', 'first', 'b3')},
             other + list(log_cases()), [8], seed=84323)


if __name__ == '__main__':
    main()
