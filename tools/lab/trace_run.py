import csv
import os
import subprocess as sp
import time
from pathlib import Path

from baseline import DIGEST
from b3 import LOG, digest
from host import affinity, api, core, mask
from windows import ticks

ROOT = Path('target/b5')
TRACE = ROOT / 'trace'
EXE = ROOT / 'entry.exe'


def run(kind, cpu):
    count = kind == 'count'
    args = ['-c', 'ERROR|WARN', LOG] if count else ['--version']
    with affinity(cpu):
        start = ticks()
        p = sp.Popen([EXE, *args], stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.PIPE)
        returned = ticks()
    with p:
        active = mask(int(p._handle))
        out, err = p.communicate(timeout=5)
        end = ticks()
    entry, done = map(int, err.split(b','))
    if p.returncode or active != 1 << cpu or not start <= entry <= done <= end:
        raise ValueError('process or clock failure')
    if out != (b'50029\n' if count else b'spitegrep 0.3.0\n'):
        raise ValueError(out)
    return [kind, p.pid, start, returned, entry, done, end]


def main():
    if digest(LOG.read_bytes()) != DIGEST:
        raise ValueError('check input')
    cpu = core()
    hz = ticks(api.QueryPerformanceFrequency)
    TRACE.mkdir(parents=True)
    script = Path(__file__).resolve().with_name('capture.ps1')
    shell = Path(os.environ['SystemRoot'])/'System32/WindowsPowerShell/v1.0/powershell.exe'
    cmd = """$ErrorActionPreference='Stop'
    $p=Start-Process -FilePath $PSHOME\\powershell.exe -Verb RunAs -WindowStyle Hidden -PassThru -Wait -ArgumentList ('-NoProfile -NonInteractive -File "'+$env:SPITE_CAPTURE+'"')
    exit $p.ExitCode"""
    helper = sp.Popen([shell, '-NoProfile', '-NonInteractive', '-Command', cmd],
                      env=dict(os.environ, SPITE_CAPTURE=str(script)))
    try:
        limit = time.monotonic()+120
        while not (TRACE/'ready').exists():
            if helper.poll() is not None or time.monotonic() >= limit:
                raise RuntimeError('kernel trace unavailable, see controller.txt if present')
            time.sleep(.04)
        time.sleep(.2)
        for kind in ('version', 'count'):
            run(kind, cpu)
        with (TRACE/'runs.csv').open('w', newline='') as f:
            w = csv.writer(f)
            w.writerow(['round', 'hz', 'kind', 'pid', 'start', 'returned', 'entry', 'done', 'end'])
            for i in range(32):
                for kind in (('version', 'count') if i%2 else ('count', 'version')):
                    w.writerow([i, hz, *run(kind, cpu)])
    finally:
        (TRACE/'done').touch()
    if helper.wait(timeout=45):
        raise RuntimeError('check kernel logger status')
    print('Captured', (TRACE/'kernel.etl').stat().st_size, 'bytes')


if __name__ == '__main__':
    main()
