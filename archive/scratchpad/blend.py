# blend.py F94 X19X OUT ALPHA TABLES: OUT = f94 with tables TABLES replaced by (1-ALPHA) f94 + ALPHA (a + k x19x),
# a and k fitted per table by least squares on the weights x19x changed (unchanged weights keep f94's value).
import sys, numpy as np, shutil
f, x, out, al = sys.argv[1], sys.argv[2], sys.argv[3], float(sys.argv[4]); tabs = [int(t) for t in sys.argv[5].split(',')]
T = 536870912 // 4
shutil.copyfile(f, out)
F = np.memmap(f, dtype=np.float32, mode='r'); X = np.memmap(x, dtype=np.float32, mode='r'); O = np.memmap(out, dtype=np.float32, mode='r+')
assert len(F) == 11 * T and len(X) == 11 * T
for t in tabs:
    wf = np.array(F[t * T:(t + 1) * T]); wx = np.array(X[t * T:(t + 1) * T])
    ch = wf != wx
    k, a = np.polyfit(wx[ch].astype(np.float64), wf[ch].astype(np.float64), 1) if ch.sum() > 100 else (1.0, 0.0)
    r = np.corrcoef(wx[ch], wf[ch])[0, 1] if ch.sum() > 100 else 1.0
    wb = wf.copy(); wb[ch] = (1 - al) * wf[ch] + al * (a + k * wx[ch])
    O[t * T:(t + 1) * T] = wb
    print(f"table {t}: {ch.sum()} of {T} weights changed by x19x | f94 = {a:.1f} + {k:.4f} x19x | weight correlation {r:.3f}", flush=True)
O.flush()
