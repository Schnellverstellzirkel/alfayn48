#!/bin/bash
# techniques agent A, 2026-11-21: the block opening (THEORY 11.22) as a measurement. --topen 16384:17408:0.01:3 against off, whole player
# (CPU), from the 16384 pool (pools/leaf_f94_16384.bin, first 1,000 entries), seed 41, full games, --blockstat, traces of both arms kept.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_open; M=/mnt/steamlibrary/g2048math; T=$M/tech_open
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_open
OPEN="--topen 16384:17408:0.01:3"
python3 -c "
d=open('$M/pools/leaf_f94_16384.bin','rb').read()
open('$D/p32.bin','wb').write(d[:32*8])
for c in range(4): open('$D/pc%d.bin'%c,'wb').write(d[c*250*8:(c+1)*250*8])"
runs/player.sh 32 41 $D/sm_off.out $D/p32.bin --pstop 2048 --blockstat > $D/sm_off.txt 2>&1
runs/player.sh 32 41 $D/sm_on.out $D/p32.bin --pstop 2048 --blockstat $OPEN > $D/sm_on.txt 2>&1
echo "smoke: $(grep -h topen $D/sm_on.log) | off $(grep -h blockstat $D/sm_off.log | grep -o ': .*') | on $(grep -h blockstat $D/sm_on.log | grep -o ': .*')"
for c in 0 1 2 3; do
  runs/player.sh 250 41 $D/off$c.out $D/pc$c.bin --blockstat --trace $T/off$c.trace --tracex > $D/off$c.txt 2>&1
  runs/player.sh 250 41 $D/on$c.out $D/pc$c.bin --blockstat --trace $T/on$c.trace --tracex $OPEN > $D/on$c.txt 2>&1
  A=$(ls $D/off[0-9].out | sort); B=$(for f in $A; do echo ${f/off/on}; done)
  echo "after chunk $c: $(grep -h topen $D/on$c.log) | $(python3 runs/luckfit.py $A --pair $B 2>&1 | tail -1)"
  echo "   blockstat off $(grep -h blockstat $D/off$c.log | grep -o ': .*') | on $(grep -h blockstat $D/on$c.log | grep -o ': .*')"
done
echo "open: done"
