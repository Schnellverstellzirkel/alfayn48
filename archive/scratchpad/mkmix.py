"""mkmix.py BASE OTHER OUT FROM SETV SETT OFF OFFT: OUT = BASE with the tables FROM (T,T,..) taken from OTHER, then the tables SETT set
to SETV each (weights SETV/64), then OFF added to the boards of the tables OFFT (weights + OFF/64); '-' for an empty list (8<<24 floats a table)"""
import sys, numpy as np, os
L = lambda s: [] if s == '-' else [int(x) for x in s.split(',')]
base, oth, out = sys.argv[1:4]; fr = L(sys.argv[4]); sv = float(sys.argv[5]); st = L(sys.argv[6]); off = float(sys.argv[7]); ot = L(sys.argv[8])
TL = 8 << 24; CH = 1 << 24; n = os.path.getsize(base) // 4; assert os.path.getsize(oth) == 4 * n
a = np.memmap(base, dtype=np.float32, mode='r'); b = np.memmap(oth, dtype=np.float32, mode='r'); d = np.memmap(out, dtype=np.float32, mode='w+', shape=(n,))
for i in range(0, n, CH):
    t = i // TL; x = np.array(b[i:i+CH] if t in fr else a[i:i+CH])
    if t in st: x[:] = np.float32(sv / 64)
    if t in ot: x += np.float32(off / 64)
    d[i:i+CH] = x
d.flush(); print("written", out, "| from other", fr, "| set", sv, "on", st, "| offset", off, "on", ot)
