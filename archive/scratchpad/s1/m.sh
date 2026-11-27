#!/bin/bash
# m.sh N TAG [TAG...] : workload W1L (late boards, only the late tables loaded, under 2 GB) under perf stat, N rounds,
# the tags interleaved; median user cycles and instructions; every output is compared with the reference ref.games
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
R=$S/s1/res; N=$1; shift; G=${GAMES:-256}
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=2 G2048_LOADFROM=32256 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
for i in $(seq $N); do for T in "$@"; do
  B=$S/s1/bin/$T/luck; [ $T = v0 ] && B=target_opt/v0/release/luck
  taskset -c 2,3 perf stat -x, -o $R/$T.$i.perf -e cycles:u,instructions:u,cache-misses:u,branch-misses:u -- $B /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $G 7 3 --pool /mnt/steamlibrary/g2048math/pools/f94_chain9.bin --out $R/$T.$i.games > $R/$T.$i.out 2> $R/$T.$i.err || echo "FAILED $T $i"
  [ -f $R/ref$G.games ] || { [ $T = v0 ] && cp $R/$T.$i.games $R/ref$G.games; }
  cmp -s $R/$T.$i.games $R/ref$G.games || echo "DIFFERENT OUTPUT $T run $i"
done; done
for T in "$@"; do
  for e in cycles instructions cache-misses branch-misses; do
    v=$(for i in $(seq $N); do grep ",$e:u," $R/$T.$i.perf | cut -d, -f1; done | sort -n | awk '{a[NR]=$1} END{print a[int((NR+1)/2)]}')
    printf "%s %s %.3fe9  " $T $e $(echo "$v/1000000000" | bc -l)
  done; echo " cyc: $(for i in $(seq $N); do grep ",cycles:u," $R/$T.$i.perf | cut -d, -f1 | awk '{printf "%.2f ",$1/1e9}'; done)"
done
