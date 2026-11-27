#!/bin/bash
# p.sh N REF TAG [TAG...] : paired comparison on the late workload (GAMES games, default 96): N rounds, the binaries
# interleaved; per tag the median over rounds of (user cycles / user cycles of REF in the same round), and instructions
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
R=$S/s1/res; N=$1; shift; G=${GAMES:-96}
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=2 G2048_LOADFROM=32256 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
run() { B=$S/s1/bin/$1/luck; [ $1 = v0 ] && B=target_opt/v0/release/luck
  taskset -c 2,3 perf stat -x, -o $R/$1.p$2.perf -e cycles:u,instructions:u,cache-misses:u,branch-misses:u -- $B /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $G 7 3 --pool /mnt/steamlibrary/g2048math/pools/f94_chain9.bin --out $R/$1.p$2.games > $R/$1.p$2.out 2> $R/$1.p$2.err || echo "FAILED $1 $2"; }
[ -f $R/ref$G.games ] || { run v0 0; cp $R/v0.p0.games $R/ref$G.games; }
for i in $(seq $N); do for T in "$@"; do run $T $i; cmp -s $R/$T.p$i.games $R/ref$G.games || echo "DIFFERENT OUTPUT $T round $i"; done; done
REF=$1
for T in "$@"; do
  r=$(for i in $(seq $N); do a=$(grep ",cycles:u," $R/$T.p$i.perf | cut -d, -f1); b=$(grep ",cycles:u," $R/$REF.p$i.perf | cut -d, -f1); echo "$a/$b" | bc -l; done | sort -n | awk '{a[NR]=$1} END{printf "%.3f (min %.3f max %.3f)", a[int((NR+1)/2)], a[1], a[NR]}')
  c=$(for i in $(seq $N); do grep ",cycles:u," $R/$T.p$i.perf | cut -d, -f1; done | sort -n | awk '{a[NR]=$1} END{printf "%.2f min %.2f", a[int((NR+1)/2)]/1e9, a[1]/1e9}')
  echo "$T cycles/ref $r | cycles median $c e9 | instr $(grep ",instructions:u," $R/$T.p1.perf | cut -d, -f1 | awk '{printf "%.3f", $1/1e9}')e9 | L2miss $(grep ",cache-misses:u," $R/$T.p1.perf | cut -d, -f1 | awk '{printf "%.3f", $1/1e9}')e9"
done
