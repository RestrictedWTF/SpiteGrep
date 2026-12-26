import subprocess
from pathlib import Path

from host import affinity, core

if __name__ == '__main__':
    cpu = core()
    print('logical CPU', cpu)
    with affinity(cpu), Path('target/b1.csv').open('wb') as output:
        subprocess.run(['target/release/lab.exe'], stdout=output, check=True)
