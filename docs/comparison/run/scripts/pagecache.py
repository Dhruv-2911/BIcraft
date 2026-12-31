"""What the page cache holds of files, and what emptying it is worth on this machine.

  resident FILE...   bytes of the files, and those of them in the page cache (mincore)
  probe DIR          a file of random bytes read from the disk three times, the cache emptied of it before each, then
                     once from the cache: megabytes a second. The rate out of the cache is that of the virtual disk, whose
                     host may keep the file in a memory of its own that nothing here empties or sees

Standard library alone.
"""

import ctypes
import json
import mmap
import os
import sys
import time

SIZE = 512 << 20
CHUNK = 1 << 20


def resident(path):
    size = os.path.getsize(path)
    if size == 0:
        return 0, 0
    libc = ctypes.CDLL(None, use_errno=True)
    libc.mincore.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_ubyte)]
    page = mmap.PAGESIZE
    with open(path, "r+b") as f, mmap.mmap(f.fileno(), size) as m:
        # (a map of its own, which reads nothing)
        first = ctypes.c_char.from_buffer(m)
        pages = (ctypes.c_ubyte * (size // page + 1))()
        failed = libc.mincore(ctypes.addressof(first), size, pages)
        del first
        if failed:
            raise OSError(ctypes.get_errno(), "mincore")
    return size, min(size, page * sum(p & 1 for p in pages))


def evict(path):
    with open(path, "rb") as f:
        os.fsync(f.fileno())
        os.posix_fadvise(f.fileno(), 0, 0, os.POSIX_FADV_DONTNEED)


def rate(path):
    t = time.perf_counter()
    with open(path, "rb", buffering=0) as f:
        while f.read(CHUNK):
            pass
    return round(SIZE / (1 << 20) / (time.perf_counter() - t))


def probe(folder):
    path = os.path.join(folder, "pagecache.probe")
    with open(path, "wb") as f:
        for _ in range(SIZE // CHUNK):
            f.write(os.urandom(CHUNK))
        os.fsync(f.fileno())
    cold, left = [], 0
    for _ in range(3):
        evict(path)
        left = max(left, resident(path)[1])
        cold.append(rate(path))
    said = {"emptied_mb_s": cold, "left_in_cache": left, "cached_mb_s": rate(path)}
    os.remove(path)
    return said


if __name__ == "__main__":
    if sys.argv[1] == "probe":
        print(json.dumps(probe(sys.argv[2])))
    else:
        sizes = [resident(p) for p in sys.argv[2:]]
        print(json.dumps({"bytes": sum(s for s, _ in sizes), "resident": sum(r for _, r in sizes)}))
