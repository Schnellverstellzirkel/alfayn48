# st12moves.py RECDIR VIS_LIVE_LOG GAMES: on the arm's own st12i boards (G2048_U6LOG records of table 5), the moves the live player
# could not play (outside the live st12i set), the visits where the c0.99 set differs, and where the live table has no entry.
import sys, re, glob, numpy as np
rd, vl, G = sys.argv[1], sys.argv[2], int(sys.argv[3])
V = {int(x[2], 16): (int(x[4]), int(x[3])) for x in (m.split() for m in re.findall(r"blist \d+ [0-9a-f]{16} \d \d+ [01] \d+ \d+", open(vl).read()))}
r = np.concatenate([np.fromfile(f, dtype=np.dtype([("b", "<u8"), ("m", "u1"), ("d", "u1"), ("s", "u1"), ("t", "u1"), ("g", "<u4")])) for f in glob.glob(rd + "/u6_*.bin")])
lm = np.array([V.get(b, (255, 9))[0] for b in r["b"].tolist()]); lv = np.array([V.get(b, (255, 9))[1] for b in r["b"].tolist()]); have = lm != 255
am = r["m"].astype(int); d = r["d"].astype(int); played = d != 9
out = have & played & (lm > 0) & ((lm >> np.where(played, d, 0)) & 1 == 0); new = have & (lm == 0) & (am > 0); dif = have & (lm != am)
print(f"st12moves: {G} games, {len(r)} arm visits of st12i boards ({len(r) / G:.1f} a game), live mask known on {have.mean():.4f}")
print(f"st12moves: the c0.99 set differs from the live set on {dif.sum() / G:.1f} visits a game; the live table has no entry and c0.99 has one on {new.sum() / G:.2f}")
print(f"st12moves: moves changed (the arm plays a move outside the live set): {out.sum() / G:.2f} a game, from st12i on {(out & (r['t'] == 5)).sum() / G:.2f}; "
  f"games with at least one: {len(np.unique(r['g'][out]))} of {G}; the fresh-board live move differs from the arm's on {(have & played & (lv != 9) & (lv != d)).sum() / G:.2f} a game")
