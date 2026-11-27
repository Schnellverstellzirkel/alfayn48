#!/usr/bin/env python3
"""mixnets.py OUT A B ALPHA: the weight file (1 - ALPHA) A + ALPHA B (f32, same size), in chunks.
The value of the network is linear in the weights, so this is the same mix of the two value functions: an ensemble
of two networks of one architecture costs nothing at play time."""
import sys, os, numpy as np
out, a, b, al = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4])
A = np.memmap(a, dtype=np.float32, mode='r'); B = np.memmap(b, dtype=np.float32, mode='r'); assert A.size == B.size
o = np.memmap(out + '.tmp', dtype=np.float32, mode='w+', shape=(A.size,)); step = 1 << 24
for i in range(0, A.size, step):
    o[i:i + step] = ((1.0 - al) * A[i:i + step].astype(np.float64) + al * B[i:i + step].astype(np.float64)).astype(np.float32)
o.flush(); del o; os.rename(out + '.tmp', out)
