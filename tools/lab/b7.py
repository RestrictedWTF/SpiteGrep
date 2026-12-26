import csv
import hashlib
import re
from pathlib import Path

from baseline import DIGEST
from host import topology
from trees import TREES


def prepare():
    root = Path('target/b7')
    root.mkdir(parents=True, exist_ok=True)
    cpu = {i: (p, c) for i, p, c in topology()}
    pins = [cpu[i] for i in (8, 10, 12, 14)]
    if len(set(pins)) != 4 or any(c != max(v[1] for v in cpu.values()) for _, c in pins):
        raise ValueError('expected B5 core layout')
    if hashlib.sha256(Path('target/log50m.txt').read_bytes()).hexdigest() != DIGEST:
        raise ValueError('check log')
    with Path('docs/research/b5/trees.csv').open() as f:
        expected = {r['case']: r for r in csv.DictReader(f)}
    for name, (rev, _, _, literal, regex) in TREES.items():
        base = Path('target/b5/trees')/name
        files = {p.relative_to(base).as_posix(): p.read_bytes() for p in base.rglob('*') if p.is_file()}
        digest = hashlib.sha256()
        for path, data in sorted(files.items()):
            digest.update(path.encode()+b'\0'+hashlib.sha256(data).digest())
        for suffix, pattern in [('L', literal), ('R', regex)]:
            key = name+suffix
            info = expected[key]
            if (rev != info['revision'] or digest.hexdigest() != info['tree_sha256']
                    or len(files) != int(info['files']) or pattern != info['pattern']):
                raise ValueError('tree mismatch '+key)
            rule = re.compile(pattern.encode())
            lines, counts = bytearray(), bytearray()
            for path in sorted(files, key=lambda p: p.split('/')):
                prefix = str(base/path).encode()+b':'
                selected = [line for line in files[path].split(b'\n') if rule.search(line)]
                if selected:
                    counts.extend(prefix+str(len(selected)).encode()+b'\n')
                    for line in selected:
                        lines.extend(prefix+line+b'\n')
            if (lines.count(b'\n') != int(info['matched_lines'])
                    or counts.count(b'\n') != int(info['matched_files'])):
                raise ValueError(key)
            for kind, data in [('lines', lines), ('count', counts), ('pattern', pattern.encode())]:
                (root/f'{key}.{kind}').write_bytes(data)
            print(key, len(files), lines.count(b'\n'), counts.count(b'\n'))


if __name__ == '__main__':
    prepare()
