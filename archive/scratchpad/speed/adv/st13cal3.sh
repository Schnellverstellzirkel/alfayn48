#!/bin/bash
# architecture agent 2026-11-26 09:20: st13cal2's V step again. luck's --goal asserts G <= 10 (relax.rs Geo), so the V games stop with
# --stopmore 13 (luck_v41c: the game ends as a success when the board holds more tiles of 8192 or more than its first board). The trace,
# the pool (6,812 exits, all with one tile of 8192 or more) and the W games (862) of st13cal2 stay.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; O=/mnt/steamlibrary/g2048math/u6log/cal
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_CONF PLAYER_BIN G2048_U6LOG G2048_F12 G2048_MSTORE G2048_BLIST G2048_UMALT G2048_ENVUM
f=$O/st13pool_k1.bin; N=$(( $(stat -c %s $f) / 8 ))
PLAYER_CONF=$A/player_f256.conf PLAYER_BIN=$A/luck_v41c bash runs/player.sh $N 20261128 ${f%.bin}.out $f --stopmore 13 | tail -1 | cut -c1-200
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
     "# V = stage success: the live player (luck_v26 bytes, FLIGHT 256) makes an 8192 before the game dies (--stopmore 13 stops the game there).",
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
