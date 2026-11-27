#!/bin/bash
# architecture agent 2026-11-26 14:05: bandcal2.sh NAME LO HI E PAT: bandcal.sh with a home code (Lean 14:00, st11k). The V games also write
# --trace --tracex, whose last word of a game is the board at the stop (the first board with the new 2^E) or the dead board. NAME.v is then a
# code: 0 death, 1 the new 2^E made at home (the stop board fits the pattern PAT in one of its 8 turns, as blku::fits(b, &pattern8(PAT))),
# 2 made away. NAMEpool.end holds the stop board (u64, 0 at death). The band file adds VH (home) and VA (away) after NW.
# The rest is bandcal.sh (11:45):
# NAME: the table in M/blkz (st12i); window LO to HI (the table's scap); E: the stage tile exponent (12 for the 4096).
# (1) archcal trace: every legal move of every board the table advises (tile sum LO to HI) in the 12,000 traced live games from empty
# (bases of seeds 1 to 3), class 1 = list exit (an afterstate with the target or the doubled rule is class 3). (2) Pool: up to 400 exit
# afterstates a 64-wide band, drawn over the occurrences, one new tile each. (3) V: one live-player game from each (luck_v41c, live bytes,
# FLIGHT 256), stopped at the first 2^E (--stopmore E: more tiles of 2^E or more than the first board) or at death. (4) W: the first 50
# of each band played to the end. Out: u6log/cal/bands64_NAME.txt "LO HI V N SE W NW" by rename; NAMEpool.bin (boards), .bin.y (exit
# afterstates), .v (u8 V a pool board), .w (u8 W, 255 where not played).
NAME=$1; LO=$2; HI=$3; E=$4; PAT=$5
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; T=$M/traces/base; O=$M/u6log/cal
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM G2048_S3VETO G2048_DEATHVETOHI
R=$O/x19x_$NAME.rec; P=$O/${NAME}pool
[ -s $R ] || ( export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  $A/archcal trace $M/nets/x19x_ema.bin 8x6 $M/blkz/$NAME $R.part $LO $((HI + 1)) -- $T/c_a81d905e0877_empty_4000_1.tr $T/c_a81d905e0877_empty_4000_2.tr $T/c_a81d905e0877_empty_4000_3.tr \
  && mv $R.part $R )
[ -s $R ] || { echo "bandcal: trace failed"; exit 3; }
python3 - $R $P $LO $HI <<'PY'
import sys, numpy as np
R, P, lo0, hi0 = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile(R, dtype=dt); print(f"bandcal: {len(r)} records, classes {np.bincount(r['c'], minlength=4).tolist()}, {len(np.unique(r['g']))} games")
r = r[r["c"] == 1]; s = r["s"].astype(np.int64); rng = np.random.default_rng(1126012); idx = []; wi = []
for lo in range(lo0, hi0 + 1, 64):
    k = np.flatnonzero((s >= lo) & (s < lo + 64)); take = rng.choice(k, min(400, len(k)), replace=False) if len(k) else k
    wi.extend(range(len(idx), len(idx) + min(50, len(take)))); idx.extend(take.tolist())
    print(f"bandcal: band {lo}: {len(k)} exit occurrences in {len(np.unique(r['g'][k]))} games, {len(take)} drawn, live win of those games {r['w'][k].mean() if len(k) else float('nan'):.4f}")
boards = []
for i in idx:
    y = int(r["y"][i]); e = [c for c in range(16) if (y >> (4 * c)) & 15 == 0]; c = e[rng.integers(len(e))]; boards.append(y | ((1 if rng.random() < 0.9 else 2) << (4 * c)))
b = np.array(boards, dtype="<u8"); b.tofile(P + ".bin"); r["y"][np.array(idx)].tofile(P + ".bin.y")
b[np.array(wi)].tofile(P + "_w.bin"); np.array(wi).astype("<u4").tofile(P + "_w.idx"); print(f"bandcal: pool {P}.bin, {len(b)} boards; W pool {len(wi)} boards")
PY
N=$(( $(stat -c %s $P.bin) / 8 )); PLAYER_CONF=$A/player_f256.conf PLAYER_BIN=$A/luck_v41c bash runs/player.sh $N 20261130 $P.out $P.bin --stopmore $E --trace $P.tr --tracex | tail -1 | cut -c1-200
N=$(( $(stat -c %s ${P}_w.bin) / 8 )); PLAYER_CONF=$A/player_f256.conf bash runs/player.sh $N 20261131 ${P}_w.out ${P}_w.bin | tail -1 | cut -c1-200
python3 - $P $NAME $LO $HI $E $PAT <<'PY'
import os, sys, numpy as np
P, name, lo0, hi0, E, pat = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), int(sys.argv[6], 16); O = os.path.dirname(P)
def turns(p):   # the 8 turns of a pattern on the 4 by 4 board (cell 4 r + c), as (mask, values) pairs
    out = []
    for t in range(8):
        q = 0
        for i in range(16):
            e = (p >> (4 * i)) & 15; r, c = divmod(i, 4)
            if t & 4: r, c = c, r
            if t & 1: c = 3 - c
            if t & 2: r = 3 - r
            q |= e << (4 * (4 * r + c))
        out.append((sum(15 << (4 * i) for i in range(16) if (q >> (4 * i)) & 15), q))
    assert len(set(out)) == 8; return out
T8 = turns(pat)
tr = np.fromfile(P + ".tr", dtype="<u8"); z = np.flatnonzero(tr == 0); last = tr[z - 1]; assert len(z) == len(np.fromfile(P + ".bin.y", dtype="<u8"))
assert (tr[np.r_[0, z[:-1] + 1]] == np.fromfile(P + ".bin", dtype="<u8")).all(), "trace starts are not the pool boards"
y = np.fromfile(P + ".bin.y", dtype="<u8"); v = np.array([int(l.split()[0]) for l in open(P + ".out")], dtype=float); assert len(v) == len(y)
wi = np.fromfile(P + "_w.idx", dtype="<u4"); wo = np.array([int(l.split()[0]) for l in open(P + "_w.out")], dtype=float); assert len(wo) == len(wi)
w = np.full(len(y), np.nan); w[wi] = wo
home = np.array([any(int(b) & m == q for m, q in T8) for b in last]); code = np.where(v == 0, 0, np.where(home, 1, 2))
nb = np.array([sum(1 for i in range(16) if (int(b) >> (4 * i)) & 15 >= E) for b in last]); y0 = np.fromfile(P + ".bin", dtype="<u8")
n0 = np.array([sum(1 for i in range(16) if (int(b) >> (4 * i)) & 15 >= E) for b in y0]); assert ((nb > n0) == (v == 1)).all(), "stop boards do not match the wins"
np.where(v == 0, 0, last).astype("<u8").tofile(P + ".end"); print(f"bandcal2: {int((code == 1).sum())} home, {int((code == 2).sum())} away, {int((code == 0).sum())} deaths")
code.astype("u1").tofile(P + ".v"); np.where(np.isnan(w), 255, w).astype("u1").tofile(P + ".w")
nib = np.stack([(y >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]).astype(np.int64); s = np.where(nib > 0, 1 << nib, 0).sum(0)
L = [f"# architecture agent 2026-11-26: {name} list exits (class 1 of archcal trace, table blkz/{name}), one new tile each, drawn up to 400",
     f"# a 64-wide band over the exit occurrences in the 12,000 traced live games from empty (bases of seeds 1 to 3). V = stage success: the",
     f"# live player (luck_v26 bytes, FLIGHT 256) makes a {1 << E} before the game dies (--stopmore {E} stops the game there). Per exit: {os.path.basename(P)}.bin.y",
     f"# (afterstates), .bin (boards with the new tile), .v (code, u8: 0 death, 1 home, 2 away, home = pattern {pat:#x} in one of 8 turns on the stop board),",
     f"# .end (stop board, u64, 0 at death), .w (W, u8, 255 = not played). V = codes 1 and 2. VH, VA: the home and away parts. W = the 32768 win of the first 50 of each",
     f"# band played to the end (NW games). All {len(y)}: V {v.mean():.4f}; W {np.nanmean(w):.4f} on {len(wi)}", f"# All: VH {(code == 1).mean():.4f}, VA {(code == 2).mean():.4f}", "# LO HI V N SE W NW VH VA"]
for lo in range(lo0, hi0 + 1, 64):
    m = (s >= lo) & (s <= lo + 63); n = int(m.sum())
    if n == 0: L.append(f"# {lo} {lo + 63}: no exit drawn"); continue
    p = v[m].mean(); mw = m & ~np.isnan(w)
    L.append(f"{lo} {lo + 63} {p:.4f} {n} {np.sqrt(max(p * (1 - p), 1e-9) / n):.4f} {w[mw].mean() if mw.any() else float('nan'):.4f} {int(mw.sum())} {(code[m] == 1).mean():.4f} {(code[m] == 2).mean():.4f}")
f = f"{O}/bands64_{name}.txt"; open(f + ".tmp", "w").write("\n".join(L) + "\n"); os.rename(f + ".tmp", f); print("\n".join(L))
PY
[ -s $P.end ] && rm -f "${P:?}.tr"
echo "bandcal $NAME end $(date +%H:%M)"
