#!/bin/bash
# data agent 2026-11-26 06:05: late free11 window policy iteration I, pass A (args: I [T] [N]). Roots: the first free11 board (16384 8192
# 4096, no 2048) of tile sum 28672 + T (default 1536: 94% of the free11 deaths come after it) in N (default 562) base games; the closure
# runs through the 2048 and the free12 window to the 31744 stop (repr_freesolve12 FREE_STAGE11, 2^-25, deviations at 1/1024, cut children
# 0 and 1, stop valued by the layout fit in this pass). Live moves: every f12pi and f11pi BLIST batch -> f11pi/live.bin; f94 elsewhere.
# Writes the stop boards (probe set of the exact leaf), the boards without a live move as pool files f11pi/poolI_NNN.bin (next batch).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f11pi; I=$1; T=${2:-1536}; N=${3:-562}; P=$D/it${I}A
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
echo "$(ls $S/f12pi/blist*_*.txt $D/blist*_*.txt 2>/dev/null | wc -l) live move files"; target/release/repr_blistpol $D/live.bin $S/f12pi/blist*_*.txt $(ls $D/blist*_*.txt 2>/dev/null)
FREE_STAGE11=1 FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_STOPDUMP=$D/it${I}_stop.u64 FREE_POLICY=$D/live.bin FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_UNKNOWN=${P}_unk.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=120000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve12 $S/f11/roots11_$T.bin $N 2>&1 | grep -E "roots|layer (0|64|128|192|256|320|384|448|512|576) |live|round 0:|PI,|KB|panicked|FREE_RMAX" | cut -c1-420
python3 -c "
import numpy as np; b = np.fromfile('${P}_unk.bin', dtype='<u8'); print(len(b), 'boards without a live move')
for i in range(0, len(b), 2000000): b[i:i + 2000000].tofile('$D/pool${I}_%03d.bin' % (i // 2000000))
print('written as', (len(b) + 1999999) // 2000000, 'pool files $D/pool${I}_NNN.bin')"
rm -f ${P}_unk.bin
