import csv
import ctypes as c
import random
import subprocess as sp
from pathlib import Path

from b3 import EXE, LOG, digest
from baseline import corpus
from host import affinity, api, core, mask

ROOT = Path('target/b4')
EXAMPLES = EXE.parent / 'examples'
ENTRY = EXAMPLES / 'entry.exe'
TINY = EXAMPLES / 'tiny.exe'
IO = EXAMPLES / 'io.exe'


def ticks(fn=api.QueryPerformanceCounter):
    t = c.c_int64()
    if not fn(c.byref(t)):
        raise c.WinError(c.get_last_error())
    return t.value


def startup(cpu):
    hz = ticks(api.QueryPerformanceFrequency)
    rng = random.Random(4568)
    labels = ['normal', 'stamped', 'tiny', 'wait', 'one_pipe', 'count']
    with (ROOT/'startup.csv').open('w', newline='') as out:
        w = csv.writer(out)
        w.writerow(['round', 'slot', 'arm', 'wall_ns', 'popen_ns', 'pre_main_ns',
                    'body_ns', 'post_body_ns'])
        for r in range(-5, 50):
            for slot, label in enumerate(rng.sample(labels, len(labels))):
                stamped = label in ('stamped', 'count')
                exe = ENTRY if stamped else TINY if label == 'tiny' else EXE
                cmd = [exe, '-c', 'ERROR|WARN', LOG] if label == 'count' else [exe, '--version']
                expected = b'50029\n' if label == 'count' else b'spitegrep 0.3.0\n'
                stderr = sp.DEVNULL if label == 'one_pipe' else sp.PIPE
                with affinity(cpu):
                    start = ticks()
                    p = sp.Popen(cmd, stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=stderr)
                    spawned = ticks()
                with p:
                    active = mask(int(p._handle))
                    if label in ('wait', 'one_pipe'):
                        p.wait(timeout=60)
                        data = p.stdout.read()
                        err = p.stderr.read() if p.stderr else b''
                    else:
                        data, err = p.communicate(timeout=60)
                    end = ticks()
                if active != 1 << cpu or p.returncode or data != expected or (not stamped and err):
                    raise ValueError((cmd, data, err))
                durations = [end-start, spawned-start]
                if stamped:
                    entry, done = map(int, err.split(b','))
                    if not start <= entry <= done <= end:
                        raise ValueError('counter order')
                    durations.extend([entry-start, done-entry, end-done])
                w.writerow([r, slot, label, *(round(t*1e9/hz) for t in durations),
                            *(['']*3 if not stamped else [])])


def main():
    ROOT.mkdir(exist_ok=True, parents=True)
    corpus(LOG)
    cpu = core()
    with (ROOT/'windows.csv').open('w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['program', 'bytes', 'sha256'])
        for path in (EXE, TINY, ENTRY, IO):
            w.writerow([path.name, path.stat().st_size, digest(path.read_bytes())])
    with affinity(cpu), (ROOT/'io.csv').open('wb') as f:
        sp.run([IO], stdout=f, check=True)
    startup(cpu)


if __name__ == '__main__':
    main()
