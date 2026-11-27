#!/bin/bash
# architecture agent 2026-11-26 08:05: the band table of st13c's list exits for Lean's re-solve (u6log/cal/bands64_st13c.txt), the
# recipe of bands64.txt. (1) archcal trace: every legal move of every board st13c advises (tile sum 23552 to 25088) in the 12,000 traced
# live games from empty (bases of seeds 1 to 3), class 1 = list exit. (2) Pool: up to 400 exit afterstates a 64-wide band of tile sum,
# drawn over the occurrences, one new tile each. (3) One live-player game from each (FLIGHT 256, same bytes), with a board trace.
# (4) V = the stage success of st13c: a later board of the game holds an 8192 (the exit afterstate has none: an afterstate with the
# target or the doubled rule is class 3, not 1). W = the 32768 win, for reference. "LO HI V N SE W", written by rename.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; T=$M/traces/base; O=$M/u6log/cal
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM
[ -s $O/x19x_st13c.rec ] || ( export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
  $A/archcal trace $M/nets/x19x_ema.bin 8x6 $M/blkz/st13c $O/x19x_st13c.rec.part 23552 25089 -- $T/c_a81d905e0877_empty_4000_1.tr $T/c_a81d905e0877_empty_4000_2.tr $T/c_a81d905e0877_empty_4000_3.tr \
  && mv $O/x19x_st13c.rec.part $O/x19x_st13c.rec )
[ -s $O/x19x_st13c.rec ] || { echo "st13cal: trace failed"; exit 3; }
python3 - $O <<'PY'
import sys, numpy as np
O = sys.argv[1]; dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.fromfile(f"{O}/x19x_st13c.rec", dtype=dt); print(f"st13cal: {len(r)} records, classes {np.bincount(r['c'], minlength=4).tolist()}, {len(np.unique(r['g']))} games")
r = r[r["c"] == 1]; s = r["s"].astype(np.int64); rng = np.random.default_rng(1126013); idx = []
for lo in range(23552, 25089, 64):
    k = np.flatnonzero((s >= lo) & (s < lo + 64)); take = rng.choice(k, min(400, len(k)), replace=False) if len(k) else k; idx.extend(take.tolist())
    print(f"st13cal: band {lo}: {len(k)} exit occurrences in {len(np.unique(r['g'][k]))} games, {len(take)} drawn, live win of those games {r['w'][k].mean() if len(k) else float('nan'):.4f}")
boards = []
for i in idx:
    y = int(r["y"][i]); e = [c for c in range(16) if (y >> (4 * c)) & 15 == 0]; c = e[rng.integers(len(e))]; boards.append(y | ((1 if rng.random() < 0.9 else 2) << (4 * c)))
np.array(boards, dtype="<u8").tofile(f"{O}/st13pool.bin"); r["y"][np.array(idx)].tofile(f"{O}/st13pool.bin.y"); print(f"st13cal: pool st13pool.bin, {len(boards)} boards")
PY
N=$(( $(stat -c %s $O/st13pool.bin) / 8 ))
PLAYER_CONF=$A/player_f256.conf bash runs/player.sh $N 20261128 $O/st13pool.out $O/st13pool.bin --trace $O/st13pool.tr | tail -2
python3 - $O <<'PY'
import os, sys, numpy as np
O = sys.argv[1]; y = np.fromfile(O + "/st13pool.bin.y", dtype="<u8"); w = np.array([int(l.split()[0]) for l in open(O + "/st13pool.out")], dtype=float)
t = np.fromfile(O + "/st13pool.tr", dtype="<u8"); z = np.flatnonzero(t == 0); st = np.concatenate([[0], z[:-1] + 1])
assert len(w) == len(y) == len(z), (len(w), len(y), len(z))
h13 = np.zeros(len(t), dtype=bool)
for i in range(16): h13 |= ((t >> np.uint64(4 * i)) & np.uint64(15)) == 13
v = np.array([h13[a:b].any() for a, b in zip(st, z)], dtype=float)
nib = np.stack([(y >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]).astype(np.int64); s = np.where(nib > 0, 1 << nib, 0).sum(0)
L = ["# architecture agent 2026-11-26: st13c list exits (class 1 of archcal trace, table blkz/st13c, target 13, --dup 9), one new tile each,",
     "# drawn up to 400 a 64-wide band over the exit occurrences in the 12,000 traced live games from empty (bases of seeds 1 to 3),",
     "# one live-player game each (luck_v26 bytes, FLIGHT 256). V = stage success: a later board of the game holds an 8192.",
     f"# W = the 32768 win of the same games, for reference. All {len(w)} games: V {v.mean():.4f}, W {w.mean():.4f}", "# LO HI V N SE W"]
for lo in range(23552, 25089, 64):
    m = (s >= lo) & (s <= lo + 63); n = int(m.sum())
    if n == 0: L.append(f"# {lo} {lo + 63}: no exit drawn"); continue
    p = v[m].mean(); L.append(f"{lo} {lo + 63} {p:.4f} {n} {np.sqrt(max(p * (1 - p), 1e-9) / n):.4f} {w[m].mean():.4f}")
open(O + "/bands64_st13c.txt.tmp", "w").write("\n".join(L) + "\n"); os.rename(O + "/bands64_st13c.txt.tmp", O + "/bands64_st13c.txt"); print("\n".join(L))
PY
echo "st13cal end $(date +%H:%M)"
