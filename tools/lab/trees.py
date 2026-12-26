import csv
import hashlib
import io
import re
import subprocess
import zipfile
from pathlib import Path

TREES = {
    'rust': ('669cb4c755db20b26c3af3d923c042ae224c7496', ['crates'], ('.rs',),
             'Result|Option', 'pub fn [a-z_]+'),
    'cpp': ('2607d3b5b0113992fe84d3848859eae13b3b52c1', ['hwy'], ('.cc', '.h'),
            'HWY_API|HWY_INLINE', 'template *<class [A-Z]'),
    'python': ('ebf955df7a89ed0c7968f79faec1de49f61ed7cb', ['Objects', 'Python', 'Modules'],
               ('.c', '.h'), 'PyErr_SetString|PyErr_Format', 'Py[A-Za-z]+_Check\\('),
}


def extract(repo, base, rev, paths, extensions):
    raw = subprocess.check_output(['git', '-C', repo, 'archive', '--format=zip', rev, *paths])
    files = {}
    sha = hashlib.sha256()
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        for name in sorted(z.namelist()):
            if not name.endswith(extensions) or any(p.startswith('.') for p in name.split('/')):
                continue
            data = z.read(name)
            if b'\0' in data or data.startswith(b'\xef\xbb\xbf'):
                continue
            sha.update(name.encode()+b'\0'+hashlib.sha256(data).digest())
            files[base / name] = data
    if base.exists():
        present = {p for p in base.rglob('*') if p.is_file()}
        if present != set(files) or any(p.read_bytes() != data for p, data in files.items()):
            raise ValueError('stale tree '+str(base))
    else:
        for path, data in files.items():
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(data)
    return files, sha.hexdigest()


def normalize(data):
    grouped = {}
    data = bytes(data)
    if not data.endswith(b'\n'):
        raise ValueError('missing LF')
    for record in data[:-1].split(b'\n'):
        path, sep, tail = record.partition(b':')
        if not sep:
            raise ValueError(record[:100])
        key = path.replace(b'\\', b'/')
        grouped.setdefault(key, []).append(tail)
    return b''.join(path+b':'+line+b'\n' for path in sorted(grouped) for line in grouped[path])


def checker(expected):
    def check(data):
        actual = normalize(data)
        if actual != expected:
            delta = set(actual.split(b'\n')) ^ set(expected.split(b'\n'))
            raise ValueError((len(actual), len(expected), [x[:140] for x in list(delta)[:4]]))
        return actual
    return check


def trees(root, repos):
    with (root / 'trees.csv').open('w', newline='') as out:
        w = csv.writer(out)
        w.writerow(['case', 'revision', 'files', 'bytes', 'tree_sha256', 'pattern',
                    'matched_files', 'matched_lines'])
        for name, (rev, paths, ext, literal, regex) in TREES.items():
            base = root / 'trees' / name
            files, sha = extract(repos[name], base, rev, paths, ext)
            for suffix, pattern in [('L', literal), ('R', regex)]:
                rule = re.compile(pattern.encode())
                counts, lines = bytearray(), bytearray()
                for path, data in files.items():
                    prefix = str(path).encode() + b':'
                    n = 0
                    for line in data.split(b'\n'):
                        if rule.search(line):
                            n += 1
                            lines.extend(prefix+line+b'\n')
                    if n:
                        counts.extend(prefix+str(n).encode()+b'\n')
                key = name+suffix
                w.writerow([key, rev, len(files), sum(map(len, files.values())), sha,
                            pattern, counts.count(b'\n'), lines.count(b'\n')])
                opts = ['--no-ignore', '-a', pattern, base]
                yield key, 'count', ['-c', *opts], checker(normalize(counts))
                yield key, 'lines', opts, checker(normalize(lines))
