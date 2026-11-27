#!/bin/bash
# data agent 2026-11-25 23:55: free12 policy iteration I, pass A (args: I [OPEN0]). Live moves of all batches (f12pi/blist*_*.txt) ->
# live.bin; repr_freesolve9 FREE_PI from the 562 roots at 2^-25, stop at 31744 valued by the layout fit, cut children (0, 1), deviations
# at OPEN0 (default 1/1024) following the live policy. Writes the stop boards (probe set of the exact leaf), the boards without a live
# move (next batch), and the layout-leaf override stores on live-move states: certified (Q_L alt > Q_U live), loose (Q_L alt > Q_L live + 1e-2).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi; I=$1; O=${2:-0.0009765625}; T=$D/it${I}A
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
echo "$(ls $D/blist*_*.txt | wc -l) live move files"; target/release/repr_blistpol $D/live.bin $D/blist*_*.txt
FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_STOPDUMP=$D/it${I}_stop.u64 FREE_POLICY=$D/live.bin FREE_OPEN0=$O FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_UNKNOWN=${T}_unk.bin FREE_GAINDUMP=${T}_gain.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=90000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve9 $S/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-420
python3 $S/f12pi_stores.py $T $D $I
