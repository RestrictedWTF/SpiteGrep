import csv
import hashlib
import re
from pathlib import Path

from trees import TREES

ROOT = Path('target/b8')
BASE = ROOT/'python'
EDIT = 'Objects/listobject.c'


def verify():
    with Path('docs/research/b5/trees.csv').open() as f:
        reference = next(r for r in csv.DictReader(f) if r['case'] == 'pythonL')
    paths = [p for p in BASE.rglob('*') if p.is_file()]
    files = {p.relative_to(BASE).as_posix(): p.read_bytes() for p in paths}
    digest = hashlib.sha256()
    for path, data in sorted(files.items()):
        digest.update(path.encode()+b'\0'+hashlib.sha256(data).digest())
    if digest.hexdigest() != reference['tree_sha256'] or len(paths) != int(reference['files']):
        raise ValueError('expected a pristine B5 CPython fixture')
    return files


def prepare():
    if not BASE.exists():
        source = Path('target/b5/trees/python')
        if not source.is_dir():
            raise ValueError('prepare B5 fixtures first')
        BASE.mkdir(parents=True)
        for path in source.rglob('*'):
            if path.is_file():
                dest = BASE/path.relative_to(source)
                dest.parent.mkdir(parents=True, exist_ok=True)
                with dest.open('xb') as f:
                    f.write(path.read_bytes())
    files = verify()
    original = files[EDIT]
    before = b'if (!PyList_Check(op)) {\n        PyErr_SetString(PyExc_TypeError, "expected a list");'
    after = b'if (!PyList_CheckExact(op)) {\n        PyErr_BadInternalCall();'
    if b'\r\n' in original:
        before, after = (s.replace(b'\n', b'\r\n') for s in (before, after))
    edited = original.replace(before, after.ljust(len(before)), 1)
    if edited == original or len(original) != len(edited):
        raise ValueError('unexpected listobject.c')
    for v, data in enumerate((original, edited)):
        (ROOT/f'file{v}').write_bytes(data)
        files[EDIT] = data
        for key, pattern in zip('LR', TREES['python'][-2:]):
            rule = re.compile(pattern.encode())
            lines, counts = bytearray(), bytearray()
            for path in sorted(files, key=lambda p: p.split('/')):
                prefix = str(BASE/path).encode()+b':'
                hits = [line for line in files[path].split(b'\n') if rule.search(line)]
                if hits:
                    counts.extend(prefix+str(len(hits)).encode()+b'\n')
                    for line in hits:
                        lines.extend(prefix+line+b'\n')
            if lines.count(b'\n') != {'L': 4898, 'R': 2719}[key]-v:
                raise ValueError('unexpected total')
            for mode, output in [('count', counts), ('lines', lines), ('pattern', pattern.encode())]:
                (ROOT/f'{key}{v}.{mode}').write_bytes(output)
            print(v, len(data), key, len(lines), lines.count(b'\n'))


if __name__ == '__main__':
    prepare()
