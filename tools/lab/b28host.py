import sys
from pathlib import Path

import b22
import b22check

if __name__ == "__main__":
    root, bg, rg14, rg16 = map(Path, sys.argv[1:])
    b22.OUT = root / "session"
    b22.OUT.mkdir(exist_ok=True, parents=True)
    b22.ORACLE = (b22.OUT / "expected.bin").resolve()
    b22check.shell()
    b22.run(
        {
            "control": root / "control.exe",
            "prior": Path("target/b21/b21.exe"),
            "bgrep": bg,
            "rg14": rg14,
            "rg16": rg16,
        }
    )
