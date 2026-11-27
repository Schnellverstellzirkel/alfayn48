#!/usr/bin/env python3
# Replace the weights that still hold their optimistic start value (exactly 5000.0, never updated) by X.
# Usage: pess.py OUT IN X [late]   (late = only the last half of the file, the late stage)
import sys, numpy as np
out, inp, x = sys.argv[1], sys.argv[2], float(sys.argv[3])
w = np.fromfile(inp, dtype=np.float32)
lo = w.size // 2 if len(sys.argv) > 4 and sys.argv[4] == 'late' else 0
m = w[lo:] == 5000.0
w[lo:][m] = x
w.tofile(out)
print(f'{out}: {int(m.sum())} of {w.size - lo} weights set to {x}')
