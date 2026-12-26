import csv
import hashlib
import re
import sys
from pathlib import Path

import b9

ROOT = Path('target/b10')
CP = (b9.b8.EDIT, 'Modules/_zstd/zstddict.c', 'Objects/complexobject.c', 'Objects/dictobject.c')
BL = (b9.ASM, 'compiler/llvm/thread_entry_tests.blood', 'compiler/cfg/staged_temp_borrow_tests.blood',
      'compiler/llvm/llvm_buf_check_tests.blood')
EXTRA = ('PyLong_FromLong', 'PyUnicode_FromString', 'PyList_Append', 'PyDict_SetItem',
         'PyObject_Call', 'PyErr_NoMemory', 'PyTuple_New', 'PyExc_IndexError', 'PyFloat_FromDouble')
BLOOD = ('BirWire', 'BirBlock', 'BirInst', 'BirFunc', 'BirValue', 'BirType', 'BirLocal', 'BirParam', 'BirPlace')


def inputs(tree):
    base = ROOT/tree
    return {p.relative_to(base).as_posix(): p.read_bytes() for p in base.rglob('*') if p.is_file()}


def references():
    with Path('docs/research/b9/fixtures.csv').open() as f:
        return {r['tree']: r['sha256'] for r in csv.DictReader(f)}


def verify():
    for tree, expected in references().items():
        if b9.digest(inputs(tree)) != expected:
            raise ValueError(tree)
        print(tree, 'restored')


def prepare(tree, expected, writer):
    base = ROOT/tree
    if not base.exists():
        src = b9.ROOT/tree
        if b9.verify(tree) != expected:
            raise ValueError('prepare B9 first')
        for p in src.rglob('*'):
            if p.is_file():
                dest = base/p.relative_to(src)
                dest.parent.mkdir(parents=True, exist_ok=True)
                with dest.open('xb') as f:
                    f.write(p.read_bytes())
    data = inputs(tree)
    if b9.digest(data) != expected:
        raise ValueError(tree)
    blood = tree == 'blood'
    edits = BL if blood else CP
    prefix = ROOT/(tree+'-oracle')
    prefix.mkdir(exist_ok=True)
    (prefix/'paths').write_text('\n'.join(edits), encoding='utf-8')
    alternatives = {}
    for i, path in enumerate(edits):
        raw = data[path]
        if i == 0:
            new = (b9.ROOT/f'{tree}.file1').read_bytes()
            if raw != (b9.ROOT/f'{tree}.file0').read_bytes():
                raise ValueError(path)
        elif blood:
            new = raw.replace(b'BirWire', b'BirFile', 1)
        else:
            new = raw.replace(b'PyErr_SetString', b'PyErr_Format   ', 1)
        if len(new) != len(raw) or new == raw:
            raise ValueError(path)
        alternatives[path] = (i, new)
        (prefix/f'file{i}').write_bytes(new)
    rules = [(b9.ROOT/f'{tree}.{k}0.pattern').read_text() for k in 'LRS']
    rules.extend(BLOOD if blood else EXTRA)
    (prefix/'patterns').write_text('\n'.join(rules), encoding='utf-8')
    paths = sorted(data, key=lambda p: p.split('/'))
    for q, pattern in enumerate(rules):
        needle = pattern.encode()
        regex = re.compile(needle)

        def scan(path, raw):
            if q >= 3 and needle not in raw:
                return b''
            label = str(base/path).encode()+b':'
            return b''.join(label+line+b'\n' for line in raw.split(b'\n') if regex.search(line))

        pieces = []
        for path in paths:
            original = scan(path, data[path])
            if path in alternatives:
                i, new = alternatives[path]
                pieces.append((1 << i, original, scan(path, new)))
            elif original:
                pieces.append((0, original, original))
        for mask in range(16):
            answer = b''.join(b if bit & mask else a for bit, a, b in pieces)
            (prefix/f'{q}-{mask}').write_bytes(answer)
            writer.writerow([tree, q, pattern, mask, answer.count(10), len(answer), hashlib.sha256(answer).hexdigest()])
            if not mask:
                print(tree, q, pattern, len(answer), flush=True)


if __name__ == '__main__':
    if sys.argv[1:] == ['verify']:
        verify()
    else:
        ROOT.mkdir(parents=True, exist_ok=True)
        with (ROOT/'fixtures.csv').open('w', newline='') as f:
            writer = csv.writer(f, lineterminator='\n')
            writer.writerow('tree query pattern mask matches bytes sha256'.split())
            for name, sha in references().items():
                prepare(name, sha, writer)
