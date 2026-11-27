#!/usr/bin/env python3
"""Build a many-table network file from tables of other files.
Usage: assemble.py OUT FILE:K [FILE:K ...]   (table K of FILE, counted from 0; each table is 512 MiB of float32)
The tables are copied in the order given, one at a time (512 MiB of memory at the peak)."""
import sys, os
T = 512 << 20
out = sys.argv[1]
with open(out + '.tmp', 'wb') as f:
    for spec in sys.argv[2:]:
        path, k = spec.rsplit(':', 1); k = int(k)
        assert os.path.getsize(path) >= (k + 1) * T, spec
        with open(path, 'rb') as g:
            g.seek(k * T); buf = g.read(T); assert len(buf) == T
        f.write(buf)
os.replace(out + '.tmp', out)
print(out, os.path.getsize(out) // T, 'tables')
