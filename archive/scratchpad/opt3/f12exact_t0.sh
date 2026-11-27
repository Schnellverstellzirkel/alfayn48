#!/bin/bash
# data agent 2026-11-26 00:00: validation run of the exact stop leaf while the card works on batch 0. Stop boards of the f94-placeholder
# closure (repr_freesolve9 FREE_PI, no live moves, FREE_STOPDUMP only), then f12exact.sh t0: the exact last-stage solve probing those
# boards, the 5,567 rung-4 arrivals with real labels, and pl_31744.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_STOPDUMP=$D/itt0_stop.u64 FREE_OPEN0=0.0009765625 FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=90000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve9 $S/f12pol/roots562.bin 100000 2>&1 | grep -E "stop boards|roots V_L|KB" | cut -c1-300
bash $S/f12exact.sh t0
