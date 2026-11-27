# rowb.py (Lean 2026-11-27, coordinator's top-row break study): reads lean_sq/rowbreak.txt (dropstat rowbreak 31744 32640 with uni8q
# and uni6x, base traces). A break is for good when the row is not whole again under 32640. Windows: 512 carry 31744-32256, 32256-32512,
# 128 carry 32512-32640. Forced: no legal move keeps the row. Chosen: one does. For chosen ones, the governing table is the first of
# uni8q, uni6x with advice (the live order; sq8y starts at 32640, st11k ends at 31232): does its advice allow a row-keeping move?
import numpy as np, collections
L = [l.split() for l in open("/mnt/steamlibrary/g2048math/lean_sq/rowbreak.txt")]
R = [dict(g=int(l[0]), w=int(l[1]), s=int(l[2]), k=int(l[3]), legal=int(l[4]), keep=int(l[5]), pd=int(l[6]), a1=int(l[7]), a2=int(l[8]), again=int(l[9]), b=l[10]) for l in L]
print(f"{len(R)} breaking moves at 31744-32639 in {len({r['g'] for r in R})} games; for good (row never whole again under 32640): {sum(r['again'] == 0 for r in R)}")
def win(lo, hi): return [r for r in R if lo <= r["s"] < hi and r["again"] == 0]
for name, lo, hi in (("512 carry", 31744, 32256), ("256 carry", 32256, 32512), ("128 carry", 32512, 32640)):
    E = win(lo, hi); f = [r for r in E if r["keep"] == 0]; c = [r for r in E if r["keep"] != 0]
    print(f"{name} {lo}-{hi}: {len(E)} breaks for good; forced {len(f)} (32768 {np.mean([r['w'] for r in f]) if f else float('nan'):.3f}), chosen {len(c)} (32768 {np.mean([r['w'] for r in c]) if c else float('nan'):.3f})")
    who = collections.Counter()
    for r in c:
        a = r["a1"] if r["a1"] != 16 else r["a2"]; t = "uni8q" if r["a1"] != 16 else ("uni6x" if r["a2"] != 16 else "no table")
        if t == "no table": who["no table (frames or search)"] += 1
        elif a & r["keep"] == 0: who[f"{t}: advice keeps no row move (exact value breaks)"] += 1
        else: who[f"{t}: allowed a row move, the search broke"] += 1
    for k, v in who.most_common(): print(f"    {k}: {v}")
    nk = collections.Counter(bin(r["legal"]).count("1") for r in f); print(f"    forced: legal moves count {dict(sorted(nk.items()))}")
