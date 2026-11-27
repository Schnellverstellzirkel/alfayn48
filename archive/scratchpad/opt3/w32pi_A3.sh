#!/bin/bash
# data agent 2026-11-27 03:20: w32pi_A2.sh on repr_freesolve14 with FREE_UNKSTRICT=1 (a state without a live move takes (0, 1), so the gain
# dump certificates hold whatever the live player does there; the forward closure, the pool files and the dead mass are those of
# repr_freesolve13, checked on pass 1). From 00:58: w32pi_A.sh plus the gain dump (itIA_gain.bin, 27-byte records with the policy reach) and the board dump
# (itIA_boards.bin, 16-byte records) for the share of reach by live source and table. From 2026-11-26 21:45: policy iteration of the stage after 31744 (coordinator 21:40), pass A of iteration I (args: I [FLOOR]).
# Roots: the 5,567 real rung-4 arrivals at 31744 (f12stop_r4.npz). Free model (free12 keys), no stop: the closure runs to the second
# 2048, an exact leaf worth 1 (0.9997 in 9,075 base games); death 0; a child cut under the floor (0, 1). Deviations at 1/1024.
# Live moves: every BLIST batch of this window (w32pi/blist*_*.txt, live conf player_stack5) -> w32pi/live.bin; f94 elsewhere.
# Writes the boards without a live move as pool files w32pi/poolI_NNN.bin (2M boards each) for the next BLIST batch.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/w32pi; I=$1; F=${2:-26}; P=$D/it${I}A
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin RAYON_NUM_THREADS=2
POL=""; nb=$(ls $D/blist*_*.txt 2>/dev/null | wc -l); echo "$nb live move files"
if [ $nb -gt 0 ]; then target/release/repr_blistpol $D/live.bin $D/blist*_*.txt; POL="FREE_POLICY=$D/live.bin"; fi
env $POL FREE_UNKSTRICT=1 FREE_PI=1 FREE_GAINDUMP=${P}_gain.bin FREE_BOARDDUMP=${P}_boards.bin FREE_OPEN0=0.0009765625 FREE_UNKNOWN=${P}_unk.bin CLOS_FLOOR=$F FREE_ROUNDS=1 FREE_RMAX=120000000 FREE_LMAX=40000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve14 $S/w32/roots31744.bin 5567 2>&1 | grep -E "UNKSTRICT|roots|layer (0|64|128|192|256|320|384|448|512) |live|round 0:|PI,|KB|panicked|FREE_RMAX" | cut -c1-420
python3 -c "
import numpy as np; b = np.fromfile('${P}_unk.bin', dtype='<u8'); print(len(b), 'boards without a live move')
for i in range(0, len(b), 2000000): b[i:i + 2000000].tofile('$D/pool${I}_%03d.bin' % (i // 2000000))
print('written as', (len(b) + 1999999) // 2000000, 'pool files $D/pool${I}_NNN.bin')"
rm -f ${P}_unk.bin
