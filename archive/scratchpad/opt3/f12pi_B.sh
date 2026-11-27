#!/bin/bash
# data agent 2026-11-25 23:55: free12 policy iteration I, pass B (args: I [OPEN0]): pass A with the exact stop leaf (FREE_STOPVAL from
# repr_blkuprobe on it{I}_stop.u64; boards outside the table fall back to the layout fit). Writes the exact-leaf override stores.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi; I=$1; O=${2:-0.0009765625}; T=$D/it${I}B
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
FREE_PI=1 FREE_STOPVAL=$S/exact/it${I}_exact.bin FREE_STOPFIT=$S/f12stopfit.txt FREE_POLICY=$D/live.bin FREE_OPEN0=$O FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_GAINDUMP=${T}_gain.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=90000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve9 $S/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-420
python3 $S/f12pi_stores.py $T $D -
