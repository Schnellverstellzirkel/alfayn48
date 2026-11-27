#!/bin/bash
# data agent 2026-11-26 03:35 (copy of f12pi_P.sh: L = H takes the home-guarded exact leaf exact/itI_exact_home.bin). free12 policy evaluation of iteration I with leaf L (args: I L [OPEN0]); L = A: layout fit at 31744,
# L = B: exact last-stage value (exact/itI_exact.bin), layout fit for boards outside the table. repr_freesolve10 FREE_PI (cuts 0 and 1),
# live moves from f12pi/live.bin, 27-byte gain dump with the reach, then f12pi_stores2.py (stores and reach-weighted sums).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi; I=$1; L=$2; O=${3:-0.0009765625}; T=$D/it${I}${L}
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
env $( [ $L = H ] && echo FREE_STOPVAL=$S/exact/it${I}_exact_home.bin ) FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_POLICY=$D/live.bin FREE_OPEN0=$O FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_GAINDUMP=${T}_gain.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=90000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve10 $S/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | grep -E "exact|stop lookups|PI,|lambda|KB|panicked|FREE_RMAX" | cut -c1-420
python3 $S/f12pi_stores2.py $T
