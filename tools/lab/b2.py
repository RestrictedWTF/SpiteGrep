import argparse
import csv
import hashlib
import random
import subprocess
from pathlib import Path

from baseline import PATTERNS, corpus, launch
from host import affinity, core


def main():
    cli = argparse.ArgumentParser()
    cli.add_argument('tools', nargs='*', help='name=path')
    cli.add_argument('--runs', type=int, default=30)
    cli.add_argument('--warmups', type=int, default=5)
    cli.add_argument('--out', type=Path, default=Path('target/b2'))
    cli.add_argument('--skip-memory', action='store_true')
    cli.add_argument('--verification', action='store_true')
    args = cli.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    cpu = core()
    path = Path('target/log50m.txt')
    answers = corpus(path)
    executable = Path('target/release/spitegrep.exe')
    tools = dict(entry.split('=', 1) for entry in args.tools)
    programs = {label: [str(executable), '--backend='+label, '--strategy=sparse'] for label in
                ('archmage', 'ispc', 'highway')}
    programs['fused'] = [str(executable), '--backend=archmage', '--strategy=fused']
    programs['control'] = programs['archmage']
    if args.verification:
        programs = {label: [str(executable), '--backend=archmage', '--strategy='+strategy]
                    for label, strategy in [('archmage', 'sparse'), ('filtered', 'filtered'),
                                            ('regex', 'regex'), ('control', 'sparse')]}
    for label, exe in tools.items():
        if label in programs:
            raise ValueError(label)
        programs[label] = [exe]
    print('CPU', cpu)
    with (args.out / 'programs.csv').open('w', newline='') as stream:
        rows = csv.writer(stream)
        rows.writerow(['program', 'version', 'sha256'])
        for label, exe in [('spitegrep', executable), *tools.items()]:
            version = subprocess.check_output([exe, '--version']).splitlines()[0].decode()
            rows.writerow([label, version, hashlib.sha256(Path(exe).read_bytes()).hexdigest()])
        if not args.skip_memory:
            driver = Path('target/release/examples/measure.exe')
            rows.writerow(['memory', 'B2', hashlib.sha256(driver.read_bytes()).hexdigest()])
            with affinity(cpu), (args.out / 'memory.csv').open('wb') as out:
                subprocess.run([driver], check=True, stdout=out)
    rng = random.Random(20261227)
    with (args.out / 'process.csv').open('w', newline='') as out:
        rows = csv.writer(out)
        rows.writerow(['round', 'slot', 'arm', 'query', 'mode', 'ns', 'bytes', 'sha256'])
        for repeat in range(-args.warmups, args.runs):
            cells = [(query, mode) for query in PATTERNS for mode in ('count', 'lines')]
            rng.shuffle(cells)
            for query, mode in cells:
                order = list(programs)
                rng.shuffle(order)
                expected = answers[query]
                flags = ['--no-config', '--color=never', '-j1']
                if mode == 'count':
                    expected = str(expected.count(b'\n')).encode()+b'\n'
                    flags.append('-c')
                for slot, arm in enumerate(order):
                    ns, output = launch([*programs[arm], *flags, PATTERNS[query], str(path)], cpu)
                    if output != expected:
                        raise ValueError((repeat, arm, query, mode, len(output), output[:70]))
                    rows.writerow([repeat, slot, arm, query, mode, ns, len(output),
                                   hashlib.sha256(output).hexdigest()])
            out.flush()


if __name__ == '__main__':
    main()
