#!/bin/bash
# cascrun.sh (tech A 2026-11-26, stack5 version of 2026-11-27): rollouts of the 250 boards of casc_boards.txt (200 forward, 50 reverse)
# with the live player stack5 (runs/player.conf, key 5ba50e4da816) on luck_v43d, both arms on the same binary: the afterstate of the
# merge move against the afterstate of the wait move, K 96 paired games each (--pafter, seed 71, the same spawn stream per game index),
# chunks of 4,000 with --first, 3 passes against card failures. Finished chunks are kept, so the job is resumable.
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
M=/mnt/steamlibrary/g2048math; D=$M/techA/free11/casc; export G2048_ALLOCWAIT=900
for pass in 1 2 3; do for f in 0 4000 8000 12000 16000 20000; do for a in merge wait; do
  [ -s $D/s5_${a}_$f.out ] && continue
  env PLAYER_CONF=runs/player.conf PLAYER_BIN=$M/bin/luck_v43d bash runs/player.sh 4000 71 $D/s5_${a}_$f.part $D/pool_$a.bin --pafter --first $f > $D/s5_${a}_$f.run 2>&1 && mv $D/s5_${a}_$f.part $D/s5_${a}_$f.out
  echo "$a $f: $(tail -1 $D/s5_${a}_$f.run) ($(date +%H:%M))"
done; done; done
