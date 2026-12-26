import csv
import io
import os
import random
import subprocess
import time
import zipfile
from pathlib import Path

from baseline import PATTERNS, corpus, launch
from host import affinity, core, mask

REV = '1ee0296819e16ef9d3017300f808aca1bac0c0fc'
ROOT = Path('target/b3')
TIMED = r'''
use std::time::{Duration, Instant};
struct Timed<R>(R, Duration, usize);
impl<R: io::Read> io::Read for Timed<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let t = Instant::now();
        let result = self.0.read(buf);
        self.1 += t.elapsed();
        self.2 += 1;
        result
    }
}
'''


def build():
    folder = ROOT / 'snapshot'
    data = subprocess.check_output(['git', 'archive', '--format=zip', REV, 'crates',
                                    'tools/lab', 'Cargo.toml', 'Cargo.lock'])
    zipfile.ZipFile(io.BytesIO(data)).extractall(folder)
    env = dict(os.environ, CARGO_TARGET_DIR=str((folder / 'target').resolve()))
    cmd = ['cargo', 'build', '--locked', '--release', '--features', 'native']
    subprocess.run(cmd, cwd=folder, env=env, check=True)
    exe = folder / 'target/release/spitegrep.exe'
    original = ROOT / 'original.exe'
    original.write_bytes(exe.read_bytes())
    path = folder / 'crates/cli/src/main.rs'
    text = TIMED + path.read_text()
    for before, after in [
        ('let mut count = false;', 'let start = Instant::now(); let mut count = false;'),
        ('let query =', 'let args_done = Instant::now(); let query ='),
        ('let input:', 'let compiled = Instant::now(); let input:'),
        ('let mut output =', '''let opened = Instant::now();
        let mut input = Timed(input, Duration::ZERO, 0);
        let mut output ='''),
        ('query.stream(input,', 'query.stream(&mut input,'),
        ('if count && n > 0', 'let searched = Instant::now(); if count && n > 0'),
        ('Ok(n > 0)', '''let done = Instant::now();
        eprintln!("{},{},{},{},{},{},{}", (args_done-start).as_nanos(),
            (compiled-args_done).as_nanos(), (opened-compiled).as_nanos(),
            input.1.as_nanos(), (searched-opened-input.1).as_nanos(),
            (done-searched).as_nanos(), input.2);
        Ok(n > 0)'''),
    ]:
        assert before in text
        text = text.replace(before, after)
    path.write_text(text)
    subprocess.run(cmd, cwd=folder, env=env, check=True)
    return original, exe


def main():
    original, measured = build()
    cpu = core()
    file = Path('target/log50m.txt')
    expected = str(corpus(file)['L'].count(b'\n')).encode() + b'\n'
    args = ['--no-config', '--color=never', '-j1', '-c', PATTERNS['L'], str(file)]
    rng = random.Random(312)
    with (ROOT / 'profile.csv').open('w', newline='') as out:
        w = csv.writer(out)
        w.writerow(['round', 'wall', 'args', 'compile', 'open', 'read', 'stream_other',
                    'write', 'outside', 'calls', 'unmodified', 'version'])
        for i in range(-5, 30):
            results = {}
            for name in rng.sample(['version', 'original', 'timed'], 3):
                if name == 'timed':
                    with affinity(cpu):
                        start = time.perf_counter_ns()
                        p = subprocess.Popen([measured, *args], stdout=subprocess.PIPE,
                                             stderr=subprocess.PIPE, stdin=subprocess.DEVNULL)
                    with p:
                        assert mask(int(p._handle)) == 1 << cpu
                        data, report = p.communicate(timeout=60)
                        wall = time.perf_counter_ns() - start
                    if p.returncode or data != expected:
                        raise ValueError((data, report))
                    *phases, calls = map(int, report.split(b','))
                else:
                    version = name == 'version'
                    ns, data = launch([original, '--version'] if version else [original, *args], cpu)
                    if data != (b'spitegrep 0.1.0\n' if version else expected):
                        raise ValueError(data)
                    results[name] = ns
            w.writerow([i, wall, *phases, wall-sum(phases), calls,
                        results['original'], results['version']])


if __name__ == '__main__':
    main()
