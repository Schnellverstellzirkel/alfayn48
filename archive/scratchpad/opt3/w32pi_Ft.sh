#!/bin/bash
# data agent 2026-11-27 04:50: w32pi_F.sh with user and sys time in the time line. Frontier pass I of the after-31744 PI (coordinator 04:15, option a). Args: I [FLOOR] (I is F1, F2, ...).
# w32pi_A3.sh on repr_freesolve15 with FREE_FRONTIER=1: a state without a live move is a leaf (0, 1), not expanded. Its board goes to
# w32pi/itIA_unk.bin when it has policy weight (written as the next pool, w32pi/poolI_NNN.bin) and to itIA_dev.bin when it is reached only
# through a deviation (kept for later). The closure prints won, dead, floor and the frontier (unknown) mass, all as policy weight.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; I=$1; F=${2:-24}; P=$D/it${I}A
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin RAYON_NUM_THREADS=2
nb=$(ls $D/blist*_*.txt 2>/dev/null | wc -l); echo "$nb live move files"
target/release/repr_blistpol $D/live.bin $D/blist*_*.txt
env FREE_POLICY=$D/live.bin FREE_FRONTIER=1 FREE_UNKSTRICT=1 FREE_PI=1 FREE_GAINDUMP=${P}_gain.bin FREE_BOARDDUMP=${P}_boards.bin FREE_OPEN0=0.0009765625 FREE_UNKNOWN=${P}_unk.bin FREE_UNKDEV=${P}_dev.bin CLOS_FLOOR=$F FREE_ROUNDS=1 FREE_RMAX=120000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %U user %S sys %M KB" target/release/repr_freesolve15 $S/w32/roots31744.bin 5567 2>&1 | grep -E "UNKSTRICT|FRONTIER|roots|layer (0|64|128|192|256|320|384|448|512) |live|round 0:|PI,|KB|panicked|FREE_RMAX" | cut -c1-420
python3 -c "
import numpy as np; b = np.fromfile('${P}_unk.bin', dtype='<u8'); print(len(b), 'frontier boards with policy weight')
for i in range(0, len(b), 2000000): b[i:i + 2000000].tofile('$D/pool${I}_%03d.bin' % (i // 2000000))
print('written as', (len(b) + 1999999) // 2000000, 'pool files $D/pool${I}_NNN.bin')"
rm -f ${P}_unk.bin
