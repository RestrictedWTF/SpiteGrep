import sys
from pathlib import Path

import b28

if __name__ == "__main__":
    folder = Path(sys.argv[1])
    b28.SAMPLES = {
        "literal": 60,
        "regex_null": 25,
        "tree_serial": 15,
        "tree_default": 25,
        "regex_pipe": 20,
        "compiler_pipe": 20,
        "cpy_lines": 20,
        "glob": 20,
        "fold_absent": 20,
    }
    b28.ARMS = ["b31", "b28", "bgrep", "rg14", "rg16"]
    comparisons = [("b31", a) for a in b28.ARMS[1:]]
    if len(sys.argv) == 2:
        b28.report(folder, comparisons)
    else:
        programs = dict(
            zip(b28.ARMS, (Path(p).resolve() for p in sys.argv[2:]), strict=True)
        )
        b28.run(folder, programs, comparisons)
