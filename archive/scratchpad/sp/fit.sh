#!/bin/bash
# sp1 fit (networks agent 2026-11-23, coordinator's on-policy order): f94 tables 6 to 10 (tile sums 30720 up) by TD(0) with the pairwise
# margin (G2048_TDMARGIN 1000), points target with --mcbias, eta 0.01, 3 epochs. Data: our rung-4 games r4_s300* (s30003 held out)
# plus the sp traces (splitting at 28672 and backplay, played by the live 4-ply player). Held out: r4_s30003.
# SPOUT=sp0: the control, same recipe on the r4 games alone.
export G2048_TDMARGIN=${G2048_TDMARGIN:-1000} G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_TDLOAD=0,1,2,3,4,5,6,7,8,9,10 G2048_TDCOW=1 G2048_NETSHARE=0
T=/mnt/steamlibrary/g2048math/traces; D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sp
/mnt/steamlibrary/g2048math/tgt_net/release/tdtrace /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $D/${SPOUT:-sp1}_f94.bin --tables 6,7,8,9,10 --lo 30720 --hi 65536 --eta 0.01 --epochs 3 --mcbias $(ls $T/r4_s300*.bin | grep -v s30003) $( [ "${SPOUT:-sp1}" = sp0 ] || ls $T/sp_*.bin) m:$T/r4_s30003.bin 2>&1 | grep -v "afterstates outside"
echo "fit done $(date +%H:%M)"
