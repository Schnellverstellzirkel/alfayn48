#!/bin/bash
# t.sh N TAG [TAG...] : late workload, 256 games (60,859 moves), N interleaved rounds; user CPU seconds of the two threads
# and moves per second per thread = moves / user seconds; median over the rounds
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
R=$S/s1/res; N=$1; shift
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=2 G2048_LOADFROM=32256 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for i in $(seq $N); do for T in "$@"; do
  B=$S/s1/bin/$T/luck; [ $T = v0 ] && B=target_opt/v0/release/luck
  taskset -c 2,3 perf stat -x, -o $R/$T.t$i.perf -e user_time,cycles:u,instructions:u,cache-misses:u,branch-misses:u -- $B /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 256 7 3 --pool /mnt/steamlibrary/g2048math/pools/f94_chain9.bin --out $R/$T.t$i.games > $R/$T.t$i.out 2> $R/$T.t$i.err || echo "FAILED $T $i"
  cmp -s $R/$T.t$i.games $R/ref256.games || echo "DIFFERENT OUTPUT $T run $i"
done; done
M=$(awk '{m+=$3} END{print m}' $R/ref256.games)
for T in "$@"; do
  med() { for i in $(seq $N); do grep ",$1," $R/$T.t$i.perf | cut -d, -f1; done | sort -n | awk '{a[NR]=$1} END{print a[int((NR+1)/2)]}'; }
  u=$(med user_time); echo "$T user seconds $(echo "$u/1000000000" | bc -l | cut -c1-6) | moves per second per thread $(echo "$M/($u/1000000000)" | bc -l | cut -c1-7) | cycles $(echo "$(med cycles:u)/1000000000" | bc -l | cut -c1-6)e9 | instructions $(echo "$(med instructions:u)/1000000000" | bc -l | cut -c1-6)e9 | L2 misses $(echo "$(med cache-misses:u)/1000000000" | bc -l | cut -c1-5)e9 | branch misses $(echo "$(med branch-misses:u)/1000000" | bc -l | cut -c1-5)e6"
done
