import ctypes as c
import os
from contextlib import contextmanager

api = c.WinDLL('kernel32', use_last_error=True)
api.GetCurrentProcess.restype = c.c_void_p
api.SetProcessAffinityMask.argtypes = [c.c_void_p, c.c_size_t]
api.GetProcessAffinityMask.argtypes = [c.c_void_p, c.c_void_p, c.c_void_p]


def mask(handle):
    allowed, system = c.c_size_t(), c.c_size_t()
    if not api.GetProcessAffinityMask(handle, c.byref(allowed), c.byref(system)):
        raise c.WinError(c.get_last_error())
    return allowed.value


def topology():
    count = c.c_ulong()
    query = api.GetSystemCpuSetInformation
    query(None, 0, c.byref(count), None, 0)
    info = c.create_string_buffer(count.value)
    if not query(info, count, c.byref(count), None, 0):
        raise c.WinError(c.get_last_error())
    records = []
    start = 0
    while start < count.value:
        size = int.from_bytes(info.raw[start:start+4], 'little')
        if not size:
            raise ValueError('empty CPU record')
        fields = info.raw[start:start+size]
        if fields[4:8] == bytes(4) and fields[12:14] == bytes(2):
            records.append((fields[14], fields[15], fields[18]))
        start += size
    return records


def core():
    cpus = topology()
    top = max(efficiency for _, _, efficiency in cpus)
    allowed = mask(api.GetCurrentProcess())
    valid = [index for index, physical, efficiency in cpus
             if efficiency == top and allowed & (1 << index)
             and sum(other == physical for _, other, _ in cpus) == 2]
    selected = int(os.getenv('SPITE_CPU', valid[len(valid)//2] if valid else '-1'))
    if selected not in valid:
        raise ValueError(f'No eligible P-core. CPU sets {cpus}')
    return selected


@contextmanager
def affinity(index, *extra):
    process = api.GetCurrentProcess()
    old = mask(process)
    if not api.SetProcessAffinityMask(process, sum(1 << i for i in {index, *extra})):
        raise c.WinError(c.get_last_error())
    try:
        yield
    finally:
        if not api.SetProcessAffinityMask(process, old):
            raise c.WinError(c.get_last_error())


if __name__ == '__main__':
    print(topology(), core())
