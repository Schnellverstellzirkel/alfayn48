#!/usr/bin/env python3
"""avgnets.py OUT IN1 IN2 ...: the average of weight files (f32, same size), in chunks of 64 MB.
The value of the network is linear in the weights, so this is the average of the values (MATH.md Measurement 70)."""
import sys, numpy as np
out, ins = sys.argv[1], sys.argv[2:]
maps = [np.memmap(p, dtype=np.float32, mode='r') for p in ins]
n = maps[0].size; assert all(m.size == n for m in maps)
o = np.memmap(out + '.tmp', dtype=np.float32, mode='w+', shape=(n,))
step = 1 << 24
for i in range(0, n, step):
    acc = np.zeros(min(step, n - i), dtype=np.float64)
    for m in maps: acc += m[i:i + step]
    o[i:i + step] = (acc / len(maps)).astype(np.float32)
o.flush(); del o
import os; os.rename(out + '.tmp', out)
print(f"{out}: average of {len(ins)} files")
