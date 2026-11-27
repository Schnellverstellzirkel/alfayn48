"""mkseam.py BASE OUT C T,T,.. [=V U,U,..]: OUT = BASE with C/64 added to every weight of the listed tables (8<<24 floats a table), in chunks;
an optional pair =V U,..: every weight of the tables U set to V/64 (each of their boards worth V) before the add"""
import sys, numpy as np, os
base, out, c, tl = sys.argv[1], sys.argv[2], float(sys.argv[3]), [int(x) for x in sys.argv[4].split(',')]
sv, su = (float(sys.argv[5][1:]), [int(x) for x in sys.argv[6].split(',')]) if len(sys.argv) > 6 else (None, [])
TL = 8 << 24; CH = 1 << 24; n = os.path.getsize(base) // 4; add = np.float32(c / 64)
src = np.memmap(base, dtype=np.float32, mode='r'); dst = np.memmap(out, dtype=np.float32, mode='w+', shape=(n,))
for i in range(0, n, CH):
    x = np.array(src[i:i+CH]); t = i // TL
    if t in su: x[:] = np.float32(sv / 64)
    if t in tl: x += add
    dst[i:i+CH] = x
    if (i // CH) % 32 == 31: dst.flush(); os.posix_fadvise(dst.fileno() if hasattr(dst,'fileno') else os.open(out, os.O_RDONLY), 0, 0, os.POSIX_FADV_DONTNEED) if False else None
dst.flush(); print("written", out, n, "floats, +", c, "on tables", tl, "| set", sv, "on", su)
