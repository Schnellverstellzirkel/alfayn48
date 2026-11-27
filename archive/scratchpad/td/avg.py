# avg.py OUT IN1 IN2 ..: the entry-by-entry mean of raw tables of the same layout (in pieces, to stay small in memory)
import sys, numpy as np
ins = [np.memmap(f, dtype='<f4', mode='r') for f in sys.argv[2:]]; n = len(ins[0]); assert all(len(x) == n for x in ins)
with open(sys.argv[1], 'wb') as f:
    for i in range(0, n, 1 << 24):
        (sum(np.asarray(x[i:i + (1 << 24)], dtype=np.float64) for x in ins) / len(ins)).astype('<f4').tofile(f)
print('mean of', len(ins), 'tables,', n, 'numbers')
