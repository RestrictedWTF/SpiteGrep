import csv
import hashlib
import re
import subprocess
from pathlib import Path

binary = Path("target/release/lab.exe")
maps = list(Path("target/release/build").rglob("lab.map"))
if len(maps) != 1:
    raise ValueError("use a clean release build")
out = Path("target/asm")
out.mkdir(exist_ok=True)
table = maps[0].read_text()
symbols = {}
for name, addr in re.findall(r'^\s*0001:\w+\s+(\S+)\s+([0-9a-fA-F]+)\s+f\s+', table, re.M):
    symbols[name] = int(addr, 16)
names = [f'{name}_{kind}' for name in ['rust', 'archmage', 'fearless', 'ispc', 'highway']
         for kind in 'rfpm'] + ['scalar', 'auto_loop', 'library', 'rust_zip', 'archmage_zip', 'fearless_zip']
binary_id = hashlib.sha256(binary.read_bytes()).hexdigest()
print('lab.exe', binary_id)
with (out / 'index.csv').open('w', newline='') as index:
    rows = csv.writer(index)
    rows.writerow(['kernel', 'instructions', 'vpcmpeqb', 'vpmovmskb', 'popcnt', 'calls',
                   'normalized_sha256'])
    for name in names:
        start = symbols[name]
        end = min(a for a in symbols.values() if a > start)
        command = ['llvm-objdump', '-d', '--x86-asm-syntax=intel', '--no-show-raw-insn',
                   f'--start-address={start}', f'--stop-address={end}', str(binary)]
        lines = []
        normalized = []
        for line in subprocess.check_output(command, text=True).splitlines():
            parsed = re.match(r'^\s*([0-9a-f]+):\s+(.+)', line)
            if not parsed:
                continue
            pc = int(parsed[1], 16)
            text = ' '.join(parsed[2].split())
            if text == 'int3':
                continue
            lines.append(f'{pc:09x}  {text}')
            op = text.split()[0]
            text = re.sub(r'\s*#.*', '', text)
            text = re.sub(r'\[rip [+-] 0x[0-9a-f]+\]', '[rip+constant]', text)
            if op.startswith('j'):
                text = re.sub(r'0x([0-9a-f]+) <[^>]*>',
                              lambda m: f'+{int(m[1],16)-start:x}', text)
            normalized.append(text)
        if not lines or not any(word.startswith('ret') for word in normalized):
            raise ValueError(name)
        (out / f'{name}.asm').write_text('\n'.join(lines)+'\n', encoding='ascii')
        ops = [line.split()[0] for line in normalized]
        digest = hashlib.sha256('\n'.join(normalized).encode()).hexdigest()
        rows.writerow([name, len(ops), *(ops.count(op) for op in
                      ['vpcmpeqb', 'vpmovmskb', 'popcnt', 'call']), digest])
