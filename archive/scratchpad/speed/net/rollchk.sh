#!/bin/bash
# rollchk.sh: the techniques agent's rollout studies, first 64 games, CPU path against the flight with the CPU stand-in (G2048_FAKEGPU=1), same binary (tech_luck6)
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; N=$P/speed/net
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_HUGE=0 G2048_TTBITS=14 G2048_LCBITS=16 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
B=$P/tech_luck6; NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
run() { # name pool seed mode extra...
  nm=$1 pool=$2 seed=$3 mode=$4; shift 4
  if [ $mode = cpu ]; then /usr/bin/time -f "$nm: %e s wall %U s user" $B $NET 8x6 64 $seed 4 --pool $pool --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold --out $N/rc_$nm.out "$@" > $N/rc_$nm.log 2>$N/rc_$nm.err
  else G2048_FAKEGPU=1 /usr/bin/time -f "$nm: %e s wall %U s user" $B $NET 8x6 64 $seed 4 --pool $pool --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold --out $N/rc_$nm.out "$@" --gpuflight 256 > $N/rc_$nm.log 2>$N/rc_$nm.err; fi
  tail -1 $N/rc_$nm.err
}
run Acpu $P/tech_epool0.bin 13 cpu
run Afake $P/tech_epool0.bin 13 fake
cmp $N/rc_Acpu.out $N/rc_Afake.out && echo "A (entry rollouts): same bytes" || echo "A: DIFFERENT"
run Bcpu $P/tech_rpool2.bin 17 cpu --pafter --pstop 512
run Bfake $P/tech_rpool2.bin 17 fake --pafter --pstop 512
cmp $N/rc_Bcpu.out $N/rc_Bfake.out && echo "B (loss rollouts): same bytes" || echo "B: DIFFERENT"
wc -l $N/rc_*.out
