#!/bin/bash
# architecture agent 2026-11-26: uni6x exit afterstates above 31744 (to 32848, uni6x's scap) from the same traced games (archcal trace),
# then a pool stratified by 64-wide bands of the exit afterstate's tile sum, 30720 to 32848: up to 400 exits a band, drawn over occurrences.
A=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv; M=/mnt/steamlibrary/g2048math; T=$M/traces/base; O=$M/u6log/cal
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
[ -s $O/x19x_uni6x_hi.rec ] || $A/archcal trace $M/nets/x19x_ema.bin 8x6 $M/blkz/uni6x $O/x19x_uni6x_hi.rec 31744 32849 -- $T/c_a81d905e0877_empty_4000_1.tr $T/c_a81d905e0877_empty_4000_2.tr $T/c_a81d905e0877_empty_4000_3.tr
python3 - $O <<'PY'
import sys, numpy as np
O = sys.argv[1]; dt = np.dtype([("y", "<u8"), ("g", "<u4"), ("v", "<f4"), ("c", "u1"), ("pl", "u1"), ("w", "u1"), ("d", "u1"), ("s", "<u4")])
r = np.concatenate([np.fromfile(f"{O}/{f}", dtype=dt) for f in ("x19x_uni6x.rec", "x19x_uni6x_hi.rec")]); r = r[r["c"] == 1]
nib = np.stack([(r["y"] >> np.uint64(4 * i)) & np.uint64(15) for i in range(16)]).astype(np.int64); s = np.where(nib > 0, 1 << nib, 0).sum(0)
sw = 425984 - np.where(nib > 0, (1 << nib) * (nib - 1), 0).sum(0); P = r["v"] / (1032768 + sw)
rng = np.random.default_rng(1126); idx = []
for lo in range(30720, 32849, 64):
    k = np.flatnonzero((s >= lo) & (s < lo + 64)); take = rng.choice(k, min(400, len(k)), replace=False) if len(k) else k; idx.extend(take.tolist())
    print(f"cal4: band {lo}: {len(k)} exit occurrences, {len(take)} drawn")
idx = np.array(idx); boards = []
for i in idx:
    y = int(r["y"][i]); e = [c for c in range(16) if (y >> (4 * c)) & 15 == 0]; c = e[rng.integers(len(e))]; boards.append(y | ((1 if rng.random() < 0.9 else 2) << (4 * c)))
np.array(boards, dtype="<u8").tofile(f"{O}/exitpool2.bin"); r["y"][idx].tofile(f"{O}/exitpool2.bin.y"); P[idx].astype("<f4").tofile(f"{O}/exitpool2.bin.p")
print(f"cal4: pool exitpool2.bin, {len(boards)} boards")
PY
