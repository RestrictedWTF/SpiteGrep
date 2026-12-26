import argparse
import csv
import hashlib
import random
import re
import subprocess
import time
from pathlib import Path

from host import affinity, core, mask

PATTERNS = {'L': 'ERROR|WARN', 'R': 'svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}'}
DIGEST = '5cd8bb327d8124c941add4ff761722957628528ea7ac02b142b62b2ff62663a4'


def corpus(path):
    words = 'alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu'.split()
    answers = {key: bytearray() for key in PATTERNS}
    s, t = 7, 11
    with path.open('wb') as output:
        for i in range(500000):
            s, t = (251*s+11) % 32749, (241*t+7) % 32719
            r = 32719*s+t
            level = ('ERROR', 'WARN', 'DEBUG')[r % 20] if r % 20 < 3 else 'INFO'
            ms = r % 900+1
            suffix = ' NEEDLE_A' if i % 997 == 0 else ''
            line = (f'2026-12-10T12:{i//60%60:02}:{i%60:02}Z level={level} '
                    f'svc=svc-{r%32:02} host=node-{r%128:03} req={i:07} ms={ms:03} '
                    f'trace={r:08x} msg={words[r%12]}{suffix}\n').encode()
            output.write(line)
            if level in ('ERROR', 'WARN'):
                answers['L'].extend(line)
            if r % 32 < 16 and ms >= 800:
                answers['R'].extend(line)
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != DIGEST:
        raise ValueError('input digest mismatch')
    for key, pattern in PATTERNS.items():
        expected = answers[key]
        regex = re.compile(pattern.encode())
        if b''.join(line for line in data.splitlines(True) if regex.search(line)) != expected:
            raise ValueError('reference disagreement')
        print(key, expected.count(b'\n'), len(expected), hashlib.sha256(expected).hexdigest())
    return answers


def launch(args, cpu):
    with affinity(cpu):
        start = time.perf_counter_ns()
        proc = subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                stdin=subprocess.DEVNULL)
    with proc:
        active = mask(int(proc._handle))
        output, errors = proc.communicate(timeout=60)
        ns = time.perf_counter_ns()-start
    if proc.returncode or errors or active != 1 << cpu:
        raise ValueError((proc.returncode, errors[:200], active))
    return ns, output


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('arms', nargs='*', help='label=executable')
    parser.add_argument('--runs', type=int, default=30)
    parser.add_argument('--out', type=Path, default=Path('target/b0.csv'))
    args = parser.parse_args()
    cpu = core()
    print('logical CPU', cpu)
    path = Path('target/log50m.txt')
    path.parent.mkdir(exist_ok=True)
    answers = corpus(path)
    if not args.arms:
        return
    tools = dict(entry.split('=', 1) for entry in args.arms)
    for name, exe in tools.items():
        print(name, subprocess.check_output([exe, '--version']).splitlines()[0].decode(),
              hashlib.sha256(Path(exe).read_bytes()).hexdigest())
    rng = random.Random(20261226)
    with args.out.open('w', newline='') as output:
        rows = csv.writer(output)
        rows.writerow(['round', 'slot', 'tool', 'query', 'mode', 'ns', 'bytes', 'sha256'])
        for repeat in range(-5, args.runs):
            cases = [(key, mode) for key in PATTERNS for mode in ('count', 'lines')]
            rng.shuffle(cases)
            for key, mode in cases:
                expected = answers[key]
                extra = []
                if mode == 'count':
                    expected = str(expected.count(b'\n')).encode() + b'\n'
                    extra.append('-c')
                order = list(tools)
                rng.shuffle(order)
                for slot, name in enumerate(order):
                    cmd = [tools[name], '--no-config', '--color=never', '-j1',
                           *extra, PATTERNS[key], str(path)]
                    ns, actual = launch(cmd, cpu)
                    if actual != expected:
                        raise ValueError((name, key, mode, len(actual), actual[:110], expected[:110]))
                    rows.writerow([repeat, slot, name, key, mode, ns, len(actual),
                                   hashlib.sha256(actual).hexdigest()])
            output.flush()


if __name__ == '__main__':
    main()
