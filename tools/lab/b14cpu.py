import ctypes as c
import os
import subprocess as sp
import sys
import time

from b12 import RELEASE, digest
from b12stats import rows, write
from b14 import ROOT
from host import affinity, api

api.GetProcessTimes.argtypes = [c.c_void_p] + [c.POINTER(c.c_uint64)] * 4
api.QueryProcessCycleTime.argtypes = [c.c_void_p, c.POINTER(c.c_uint64)]


def sample(proc):
    created, exited, kernel, user, cycles = (c.c_uint64() for _ in range(5))
    handle = int(proc._handle)
    if not api.GetProcessTimes(
        handle, c.byref(created), c.byref(exited), c.byref(kernel), c.byref(user)
    ) or not api.QueryProcessCycleTime(handle, c.byref(cycles)):
        raise c.WinError(c.get_last_error())
    if proc.poll() is not None:
        raise ValueError("peer exited")
    return kernel.value * 100, user.value * 100, cycles.value


def search(client, expected):
    client.stdin.write(b"lines\tPyErr_SetString|PyErr_Format\n")
    client.stdin.flush()
    received = bytearray()
    while True:
        op, raw = client.stdout.readline().rstrip(b"\n").split(b"\t")
        if op == b"ok":
            if received != expected or int(raw) != expected.count(b"\n"):
                raise ValueError("incorrect idle probe")
            return
        if op != b"data":
            raise ValueError(op)
        received.extend(client.stdout.read(int(raw)))


def trial(exe, flag, expected):
    name = f"b14-{os.getpid()}"
    endpoint = f"--connect={name}"
    tree = r"target\b10\cpython"
    processes = {}
    try:
        with affinity(8, 10, 12, 14):
            server = processes["server"] = sp.Popen(
                [exe, f"--serve={name}", "-j4", "--cache-lines", tree],
                stdin=sp.DEVNULL,
                stdout=sp.PIPE,
            )
        if server.stdout.readline() != b"ready\n":
            raise ValueError("server")
        client = processes["client"] = sp.Popen(
            [exe, endpoint, flag, "--session"], stdin=sp.PIPE, stdout=sp.PIPE
        )
        if client.stdout.readline() != b"ready\n":
            raise ValueError("client")
        search(client, expected)
        time.sleep(0.1)
        start = {k: sample(p) for k, p in processes.items()}
        begin = time.perf_counter_ns()
        time.sleep(5)
        elapsed = time.perf_counter_ns() - begin
        end = {k: sample(p) for k, p in processes.items()}
        search(client, expected)
        client.stdin.write(b"quit\n")
        client.stdin.flush()
        if client.wait(timeout=5):
            raise ValueError("client shutdown")
        sp.run([exe, endpoint, "--stop"], timeout=5, check=True)
        if server.wait(timeout=5):
            raise ValueError("server shutdown")
        for key, baseline in start.items():
            k, u, cycles = [b - a for a, b in zip(baseline, end[key], strict=True)]
            yield key, elapsed, k, u, cycles, 100 * (k + u) / elapsed
    finally:
        for p in reversed(processes.values()):
            if p.poll() is None:
                p.kill()
            p.wait()


def main():
    adaptive = sys.argv[1:] == ["adaptive"]
    root = ROOT / "adaptive" if adaptive else ROOT
    hashes = {r["arm"]: r["sha256"] for r in rows(root, "programs")}
    expected = (ROOT.parent / "b10/cpython-oracle/0-0").read_bytes()
    records = []
    trials = (
        [("B14", "--adaptive")]
        if adaptive
        else [
            ("B13", "--mailbox"),
            ("B14", "--mailbox"),
            ("B14", "--park"),
        ]
    )
    for program, flag in trials:
        exe = (ROOT if program == "B13" else RELEASE) / "spitegrep.exe"
        if digest(exe.read_bytes()) != hashes[program]:
            raise ValueError(exe)
        for row in trial(exe, flag, expected):
            records.append([program, flag, *row])
    write(
        root,
        "idle",
        "program mode process elapsed_ns kernel_ns user_ns cycles percent_core",
        records,
    )


if __name__ == "__main__":
    main()
