# data agent 2026-11-27 16:17: Lean's 53,427 real arrivals at 31744 (lean_sq/entry31744.bin, base traces from empty) split by game index:
# entry_E.bin = index % 10 != 0 (the closure of cut E), entry_hold.bin = index % 10 == 0 (held out: the MSMISS replay of both stores).
import numpy as np, sys
e = np.fromfile('/mnt/steamlibrary/g2048math/lean_sq/entry31744.bin', '<u8'); W = sys.argv[1]; i = np.arange(len(e))
e[i % 10 != 0].tofile(f'{W}/entry_E.bin'); e[i % 10 == 0].tofile(f'{W}/entry_hold.bin'); d = np.fromfile(f'{W}/u8_entry.bin', '<u8')
def canon(b):
    c = [(int(b) >> (4 * k)) & 15 for k in range(16)]; g = [c[r * 4:r * 4 + 4] for r in range(4)]; out = []
    for _ in range(4):
        g = [list(r) for r in zip(*g[::-1])]
        for h in (g, [r[::-1] for r in g]): out.append(sum(v << (4 * k) for k, v in enumerate(sum(h, []))))
    return min(out)
cs = lambda a: set(canon(b) for b in a)
E, H, D = cs(e[i % 10 != 0]), cs(e[i % 10 == 0]), cs(d)
print(f'{len(e)} arrivals: E {int((i % 10 != 0).sum())} ({len(E)} distinct up to symmetry), held out {int((i % 10 == 0).sum())} ({len(H)} distinct, {len(H & E)} also in E, {len(H & D)} in the recipe set); recipe set {len(d)} ({len(D)} distinct, {len(D & E)} in E)')
print(f'held-out arrivals whose board is in E: {sum(1 for b in e[i % 10 == 0] if canon(b) in E)} of {int((i % 10 == 0).sum())}; in the recipe set: {sum(1 for b in e[i % 10 == 0] if canon(b) in D)}; floor for E at the recipe depth per arrival: 2^-{29.5 + np.log2((i % 10 != 0).sum() / len(d)):.2f}')
