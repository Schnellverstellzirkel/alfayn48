#!/bin/bash
# architecture agent 2026-11-26 09:30: the band table of st13c's list exits for Lean's re-solve (u6log/cal/bands64_st13c.txt), short form
# (coordinator 09:25). (1) archcal trace: every legal move of every board st13c advises (tile sum 23552 to 25088) in the 12,000 traced
# live games from empty (bases of seeds 1 to 3), class 1 = list exit. (2) Pool: up to 400 exit afterstates a 64-wide band of tile sum,
# drawn over the occurrences, one new tile each. (3) V: one live-player game from each, stopped at the first 8192 or at death: --goal 13:K,
# K = the tiles of 8192 or more on the board (1: the 16384; an 8192 made makes them 2). (4) W: the first 50 of each band played to the
# end, the 32768 win, for reference. "LO HI V N SE W NW", written by rename. Live bytes (luck_v26, FLIGHT 256).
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
r = r[r["c"] == 1]; s = r["s"].astype(np.int64); rng = np.random.default_rng(1126013); idx = []; wi = []
for lo in range(23552, 25089, 64):
    k = np.flatnonzero((s >= lo) & (s < lo + 64)); take = rng.choice(k, min(400, len(k)), replace=False) if len(k) else k
    wi.extend(range(len(idx), len(idx) + min(50, len(take)))); idx.extend(take.tolist())
    print(f"st13cal: band {lo}: {len(k)} exit occurrences in {len(np.unique(r['g'][k]))} games, {len(take)} drawn, live win of those games {r['w'][k].mean() if len(k) else float('nan'):.4f}")
boards = []
for i in idx:
    y = int(r["y"][i]); e = [c for c in range(16) if (y >> (4 * c)) & 15 == 0]; c = e[rng.integers(len(e))]; boards.append(y | ((1 if rng.random() < 0.9 else 2) << (4 * c)))
b = np.array(boards, dtype="<u8"); b.tofile(f"{O}/st13pool.bin"); r["y"][np.array(idx)].tofile(f"{O}/st13pool.bin.y")
K = sum((((b >> np.uint64(4 * i)) & np.uint64(15)) >= 13).astype(int) for i in range(16)); np.save(f"{O}/st13pool_k.npy", K)
for k in np.unique(K): b[K == k].tofile(f"{O}/st13pool_k{k}.bin")
b[np.array(wi)].tofile(f"{O}/st13w.bin"); np.array(wi).astype("<u4").tofile(f"{O}/st13w.idx")
print(f"st13cal: pool st13pool.bin, {len(b)} boards, tiles of 8192 or more: {dict(zip(*np.unique(K, return_counts=True)))}; W pool st13w.bin, {len(wi)} boards")
PY
for f in $O/st13pool_k*.bin; do k=$(basename $f .bin | cut -c11-); N=$(( $(stat -c %s $f) / 8 ))
  PLAYER_CONF=$A/player_f256.conf bash runs/player.sh $N 20261128 ${f%.bin}.out $f --goal 13:$k | tail -1 | cut -c1-200; done
N=$(( $(stat -c %s $O/st13w.bin) / 8 )); PLAYER_CONF=$A/player_f256.conf bash runs/player.sh $N 20261129 $O/st13w.out $O/st13w.bin | tail -1 | cut -c1-200
python3 - $O <<'PY'
import os, sys, numpy as np
O = sys.argv[1]; y = np.fromfile(O + "/st13pool.bin.y", dtype="<u8"); K = np.load(O + "/st13pool_k.npy"); v = np.full(len(y), np.nan)
for k in np.unique(K):
    o = np.array([int(l.split()[0]) for l in open(f"{O}/st13pool_k{k}.out")], dtype=float); assert len(o) == (K == k).sum(); v[K == k] = o
wi = np.fromfile(O + "/st13w.idx", dtype="<u4"); wo = np.array([int(l.split()[0]) for l in open(O + "/st13w.out")], dtype=float); assert len(wo) == len(wi)
w = np.full(len(y), np.nan); w[wi] = wo
nib = np.stack([(y >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]).astype(np.int64); s = np.where(nib > 0, 1 << nib, 0).sum(0)
L = ["# architecture agent 2026-11-26: st13c list exits (class 1 of archcal trace, table blkz/st13c, target 13, --dup 9), one new tile each,",
     "# drawn up to 400 a 64-wide band over the exit occurrences in the 12,000 traced live games from empty (bases of seeds 1 to 3).",
     "# V = stage success: the live player (luck_v26 bytes, FLIGHT 256) makes an 8192 before the game dies (--goal 13:K stops the game there).",
     f"# W = the 32768 win of the first 50 of each band, played to the end, for reference (NW games). All {len(y)}: V {np.nanmean(v):.4f}; W {np.nanmean(w):.4f} on {len(wi)}",
     "# LO HI V N SE W NW"]
for lo in range(23552, 25089, 64):
    m = (s >= lo) & (s <= lo + 63); n = int(m.sum())
    if n == 0: L.append(f"# {lo} {lo + 63}: no exit drawn"); continue
    p = v[m].mean(); mw = m & ~np.isnan(w)
    L.append(f"{lo} {lo + 63} {p:.4f} {n} {np.sqrt(max(p * (1 - p), 1e-9) / n):.4f} {w[mw].mean() if mw.any() else float('nan'):.4f} {int(mw.sum())}")
open(O + "/bands64_st13c.txt.tmp", "w").write("\n".join(L) + "\n"); os.rename(O + "/bands64_st13c.txt.tmp", O + "/bands64_st13c.txt"); print("\n".join(L))
PY
echo "st13cal end $(date +%H:%M)"
