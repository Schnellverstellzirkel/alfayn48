#!/bin/bash
# full.sh : the two checks on the whole network (5.9 GB), reference binary against the final one. Run through runs/q.py.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
F=$S/s1/full; mkdir -p $F
cd /home/amipo/workspace/Glass-of-water/g2048
unset G2048_LOADFROM
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
for T in ref final; do
  B=$S/s1/bin/final/luck; [ $T = ref ] && B=target_opt/v0/release/luck
  perf stat -x, -o $F/w1.$T.perf -e cycles:u,instructions:u,cache-misses:u,branch-misses:u -- $B $NET 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin --out $F/w1.$T.games > $F/w1.$T.out 2> $F/w1.$T.err; echo "w1 $T rc=$?"
  perf stat -x, -o $F/empty.$T.perf -e cycles:u,instructions:u,cache-misses:u,branch-misses:u -- $B $NET 8x6 8 11 3 --out $F/empty.$T.games > $F/empty.$T.out 2> $F/empty.$T.err; echo "empty $T rc=$?"
done
cmp $F/w1.ref.games $F/w1.final.games && echo "W1 IDENTICAL"
cmp $F/empty.ref.games $F/empty.final.games && echo "EMPTY IDENTICAL"
cmp $F/w1.ref.games $S/res/nh1.v0.w1.games && echo "W1 REF MATCHES THE EARLIER REFERENCE"
md5sum $F/*.games; wc -l $F/*.games
for f in $F/*.perf; do echo "$f $(grep -v '^#' $f | awk -F, 'NF>2{printf "%s=%.3fe9 ",$3,$1/1e9}')"; done
echo DONE
