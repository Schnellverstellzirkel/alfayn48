#!/bin/bash
# c.sh : bit-identity checks under 2 GB (only the tables 1, 8, 9, 10 loaded): the late workload and games from an empty board
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
C=$S/s1/chk; mkdir -p $C
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=2 G2048_LOADFROM=32256 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for T in v0 final dbg; do
  B=$S/s1/bin/$T/luck; [ $T = v0 ] && B=target_opt/v0/release/luck
  taskset -c 2,3 $B $NET 8x6 256 7 3 --pool /mnt/steamlibrary/g2048math/pools/f94_chain9.bin --out $C/late.$T.games > $C/late.$T.out 2> $C/late.$T.err; echo "late $T rc=$?"
  taskset -c 2,3 $B $NET 8x6 8 11 3 --out $C/empty.$T.games > $C/empty.$T.out 2> $C/empty.$T.err; echo "empty $T rc=$?"
done
for W in late empty; do for T in final dbg; do cmp $C/$W.v0.games $C/$W.$T.games && echo "$W: $T IDENTICAL to v0"; done; done
md5sum $C/*.games; for W in late empty; do awk -v w=$W '{m+=$3} END{print w, NR, "games", m, "moves"}' $C/$W.v0.games; done; tail -1 $C/empty.v0.out | cut -c1-250
