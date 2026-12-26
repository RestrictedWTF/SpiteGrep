import argparse
import csv
import os
import random
import shutil
import subprocess as sp
from pathlib import Path

from baseline import corpus
from host import affinity, api, mask
from windows import ticks

ROOT = Path('target/b6')
BIN = Path('target/release')
COPIES = [(ROOT / side / 'entry.exe').resolve() for side in ('left', 'right')]


def prepare():
    ROOT.mkdir(exist_ok=True, parents=True)
    for key, output in corpus(Path('target/log50m.txt')).items():
        (ROOT / f'{key}.expected').write_bytes(output)
    for path in COPIES:
        path.parent.mkdir(exist_ok=True)
        shutil.copyfile(BIN / 'examples/entry.exe', path)


def python_trial(cpu, path, env):
    with affinity(cpu):
        begin = ticks()
        child = sp.Popen([path, '--version'], env=env, stdin=sp.DEVNULL,
                         stdout=sp.PIPE, stderr=sp.PIPE)
    with child:
        active = mask(int(child._handle))
        out, err = child.communicate(timeout=60)
        end = ticks()
    entry, done, present = map(int, err.split(b','))
    if (active != 1 << cpu or child.returncode or out != b'spitegrep 0.5.0\n'
            or not begin <= entry <= done <= end or present != 1):
        raise ValueError((active, out, err))
    return end-begin, entry-begin, done-entry, end-done


def control(cpu, module):
    rng = random.Random(369)
    hz = ticks(api.QueryPerformanceFrequency)
    env = dict(os.environ, SPITE_MEASURE_MODULE=module)
    with (ROOT/'control.csv').open('w', newline='') as f:
        writer = csv.writer(f)
        writer.writerow(['block', 'order', 'parent', 'round', 'slot', 'arm',
                         'wall_ns', 'pre_ns', 'body_ns', 'post_ns'])
        for block in range(12):
            for order, parent in enumerate(rng.sample(['python', 'rust'], 2)):
                if parent == 'rust':
                    cmd = [BIN/'launch.exe', str(cpu), '10', str(800+block),
                           'startup', *COPIES, module]
                    rows = sp.check_output(cmd, text=True, timeout=60).splitlines()
                    for row in csv.DictReader(rows):
                        if row['present'] != '1':
                            raise ValueError(row)
                        writer.writerow([block, order, parent, *[row[k] for k in
                                         ('round', 'slot', 'arm', 'wall_ns', 'pre_ns',
                                          'body_ns', 'post_ns')]])
                else:
                    for r in range(-5, 10):
                        for slot, index in enumerate(rng.sample([0, 1], 2)):
                            intervals = python_trial(cpu, COPIES[index], env)
                            writer.writerow([block, order, parent, r, slot, ('left', 'right')[index],
                                             *(round(t*1e9/hz) for t in intervals)])


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('stage', choices=['prepare', 'control'])
    parser.add_argument('--module')
    parser.add_argument('--cpu', type=int, default=8)
    args = parser.parse_args()
    if args.stage == 'prepare':
        prepare()
    elif args.module:
        control(args.cpu, args.module)
    else:
        parser.error('control needs --module NAME.dll')
