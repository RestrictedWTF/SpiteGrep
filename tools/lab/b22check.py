import ctypes as ct
import os
import shutil
import subprocess as sp
import tempfile
import time
from pathlib import Path

import b12
import b22


def shell(module=None):
    if module is None:
        module = b22.HOST / "SpiteGrep"
    kernel = ct.WinDLL("kernel32", use_last_error=True)
    kernel.CreateJobObjectW.restype = ct.c_void_p
    job = ct.c_void_p(kernel.CreateJobObjectW(None, None))
    assert job.value
    try:
        with sp.Popen(
            [
                "pwsh",
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "$ErrorActionPreference='Stop'; [void][Console]::ReadLine(); & ./tools/pwsh/test.ps1 $env:SG_TEST_MODULE",
            ],
            env={**os.environ, "SG_TEST_MODULE": str(module.resolve())},
            stdin=sp.PIPE,
            stdout=sp.PIPE,
        ) as proc:
            if not kernel.AssignProcessToJobObject(job, ct.c_void_p(int(proc._handle))):
                proc.kill()
                raise ct.WinError(ct.get_last_error())
            output = proc.communicate(b"go\n", timeout=30)[0]
            assert not proc.returncode and b"checks passed" in output
        counts = (ct.c_uint32 * 12)()
        if not kernel.QueryInformationJobObject(
            job, 1, counts, ct.sizeof(counts), None
        ):
            raise ct.WinError(ct.get_last_error())
        assert counts[9] == 1
        print("PowerShell job total processes", counts[9])
    finally:
        kernel.CloseHandle(job)


def compare():
    os.environ.pop("RIPGREP_CONFIG_PATH", None)
    expected = b12.prepare()
    cases = {
        k: (b12.ROOT, b12.CASES[k][0])
        for k in ("literal", "regex_pipe", "compiler_pipe", "tree_default")
    }
    for n, records in enumerate(b22.reference()):
        key = ("count", "lines")[n]
        expected[key] = records
        cases[key] = (
            Path.cwd(),
            ["-j4", *([] if n else ["-c"]), b22.PATTERN, str(b22.TREE)],
        )
    rows = []
    builds = {
        "prior": Path("target/b21/b21.exe"),
        "B22": b22.OUT / "release/spitegrep.exe",
    }
    with tempfile.TemporaryDirectory(dir=b22.OUT) as temp:
        for run in range(2):
            programs = {}
            for slot, key in enumerate(list(builds)[:: 1 - 2 * run]):
                exe = Path(temp).resolve() / str(slot) / "spitegrep.exe"
                exe.parent.mkdir(exist_ok=True)
                shutil.copyfile(builds[key], exe)
                programs[key] = exe
            for name in list(cases)[:: 1 - 2 * run]:
                cwd, args = cases[name]
                for i in range(-2, 20):
                    for key in list(programs)[:: 1 - 2 * (i % 2)]:
                        start = time.perf_counter_ns()
                        p = sp.run(
                            [programs[key], *args],
                            cwd=cwd,
                            capture_output=True,
                            check=True,
                            timeout=30,
                        )
                        elapsed = time.perf_counter_ns() - start
                        answer = expected[name]
                        actual = p.stdout
                        if isinstance(answer, list):
                            actual = sorted(actual.removesuffix(b"\n").split(b"\n"))
                        assert actual == answer and not p.stderr
                        if i >= 0:
                            rows.append((run, name, i, key, elapsed))
    b22.write(b22.OUT / "paired.csv", "pass case round arm ns", rows)


if __name__ == "__main__":
    shell()
    compare()
