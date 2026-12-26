import csv
import hashlib
import io
import re
import stat
import subprocess
import sys
import zipfile
from pathlib import Path

import b8
from trees import TREES

ROOT = Path('target/b9')
BLOOD = '103c292fdff467dcdb331371a9d7494658125627'
ASM = 'compiler/asm/lower_x64_tests.blood'
CASES = ('python', 'cpython', 'blood')


def extract(name, repo):
    if name == 'python':
        return b8.verify()
    if name == 'blood':
        archive = ROOT/'blood.zip'
        prefix = f'blood-{BLOOD}/'
        extensions = ('.blood',)
    else:
        archive = io.BytesIO(subprocess.check_output(
            ['git', '-C', repo, 'archive', '--format=zip', TREES['python'][0]]))
        prefix = ''
        extensions = ('.py', '.c', '.h')
    files = {}
    with zipfile.ZipFile(archive) as z:
        for item in z.infolist():
            path = item.filename.removeprefix(prefix)
            parts = path.split('/')
            if not item.filename.startswith(prefix):
                raise ValueError('archive revision')
            if not path.endswith(extensions) or any(p.startswith('.') for p in parts):
                continue
            if stat.S_IFMT(item.external_attr >> 16) not in (0, stat.S_IFREG):
                continue
            if not all(parts) or '\\' in path or ':' in path or path in files:
                raise ValueError(path)
            data = z.read(item)
            if b'\0' not in data and not data.startswith(b'\xef\xbb\xbf'):
                files[path] = data
    return files


def digest(files):
    sha = hashlib.sha256()
    for path, data in sorted(files.items()):
        sha.update(path.encode()+b'\0'+hashlib.sha256(data).digest())
    return sha.hexdigest()


def verify(name):
    base = ROOT/name
    files = {p.relative_to(base).as_posix(): p.read_bytes() for p in base.rglob('*') if p.is_file()}
    return digest(files)


def prepare(name, files, writer):
    base = ROOT/name
    signature = digest(files)
    if not base.exists():
        for path, data in files.items():
            dest = base/path
            dest.parent.mkdir(parents=True, exist_ok=True)
            with dest.open('xb') as f:
                f.write(data)
    if verify(name) != signature:
        raise ValueError(f'stale {name} tree')
    edit = ASM if name == 'blood' else b8.EDIT
    original = files[edit]
    if name == 'blood':
        patterns = ('BirWire|BirBlock', 'pub fn [a-z]+_[a-z_0-9]+.*BirWire', 'xt_three_word_wire')
        edited = original.replace(b'xt_three_word_wire() -> BirWire', b'xt_three_word_wire() -> BirFile', 1)
    else:
        patterns = (*TREES['python'][-2:], r'PyList_Check(Exact)?\(op\)')
        if original != (b8.ROOT/'file0').read_bytes():
            raise ValueError('CPython revision')
        edited = (b8.ROOT/'file1').read_bytes()
    if len(original) != len(edited) or original == edited:
        raise ValueError(edit)
    size = sum(map(len, files.values()))
    for v, data in enumerate((original, edited)):
        (ROOT/f'{name}.file{v}').write_bytes(data)
        files[edit] = data
        for key, pattern in zip('LRS', patterns):
            rule = re.compile(pattern.encode())
            lines, counts = bytearray(), bytearray()
            for path in sorted(files, key=lambda p: p.split('/')):
                prefix = str(base/path).encode()+b':'
                hits = [line for line in files[path].split(b'\n') if rule.search(line)]
                if hits:
                    counts.extend(prefix+str(len(hits)).encode()+b'\n')
                    for line in hits:
                        lines.extend(prefix+line+b'\n')
            if v:
                previous = (ROOT/f'{name}.{key}0.lines').read_bytes()
                if lines == previous or lines.count(10) != previous.count(10)-(key != 'S'):
                    raise ValueError(pattern)
            for mode, output in [('count', counts), ('lines', lines), ('pattern', pattern.encode())]:
                (ROOT/f'{name}.{key}{v}.{mode}').write_bytes(output)
            writer.writerow([name, len(files), size, signature, len(data), key, v, lines.count(10),
                             len(counts), len(lines), hashlib.sha256(lines).hexdigest()])
    print(name, len(files), size, signature, flush=True)


if __name__ == '__main__':
    ROOT.mkdir(parents=True, exist_ok=True)
    if sys.argv[1] == 'verify':
        with (ROOT/'fixtures.csv').open() as f:
            expected = {r['tree']: r['sha256'] for r in csv.DictReader(f)}
        for case in CASES:
            if verify(case) != expected[case]:
                raise ValueError(case)
            print(case, 'verified')
    else:
        b8.prepare()
        with (ROOT/'fixtures.csv').open('w', newline='') as f:
            writer = csv.writer(f, lineterminator='\n')
            writer.writerow('tree files bytes sha256 edit_bytes query version matches count lines lines_sha256'.split())
            for case in CASES:
                prepare(case, extract(case, sys.argv[1]), writer)
