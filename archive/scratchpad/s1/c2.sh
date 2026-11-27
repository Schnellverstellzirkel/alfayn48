#!/bin/bash
# c2.sh : more boards for the assertions and the identity check, still under 2 GB: games from earlier pools with only the
# late tables loaded (the other tables read as zeros for every binary alike, so the outputs must still be identical)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
C=$S/s1/chk; mkdir -p $C
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=2 G2048_LOADFROM=32256 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for T in v0 final dbg; do
  B=$S/s1/bin/$T/luck; [ $T = v0 ] && B=target_opt/v0/release/luck
  taskset -c 2,3 $B $NET 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin --out $C/p30720.$T.games > $C/p30720.$T.out 2> $C/p30720.$T.err; echo "p30720 $T rc=$?"
  taskset -c 2,3 $B $NET 8x6 16 11 3 --pool /mnt/steamlibrary/g2048math/pools/combo_w64b_16384.bin --out $C/p16384.$T.games > $C/p16384.$T.out 2> $C/p16384.$T.err; echo "p16384 $T rc=$?"
done
for W in p30720 p16384; do for T in final dbg; do cmp $C/$W.v0.games $C/$W.$T.games && echo "$W: $T IDENTICAL to v0"; done; awk -v w=$W '{m+=$3} END{print w, NR, "games", m, "moves"}' $C/$W.v0.games; done
