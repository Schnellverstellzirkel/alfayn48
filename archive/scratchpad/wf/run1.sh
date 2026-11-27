#!/bin/bash
# run1.sh (networks agent 2026-11-27, whole-frame step 2): frame retention. The table-free judge (wf/tf_r3.conf) from macroxue d8's own
# boards at 30592 (977, square frame) and from ours (952, row frame), one game a board, seed 1, traced; then the live player (stack5
# body on luck_v43d) from d8's boards. Read: wf/read1.py.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; W=$S/wf; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP PLAYER_BIN PLAYER_CONF PLAYER_FLIGHT G2048_U6LOG
for src in d8 own; do P=$W/pool_${src}_30592.bin; N=$(( $(stat -c %s $P) / 8 )); O=$W/tf_${src}_30592
  [ -s $O.out ] || PLAYER_CONF=$W/tf_r3.conf bash runs/player.sh $N 1 $O.out $P --trace $O.tr --tracex | tail -2 | cut -c1-250
done
P=$W/pool_d8_30592.bin; N=$(( $(stat -c %s $P) / 8 )); O=$W/s5_d8_30592
[ -s $O.out ] || PLAYER_BIN=$M/bin/luck_v43d bash runs/player.sh $N 1 $O.out $P --trace $O.tr --tracex | tail -2 | cut -c1-250
python3 $W/read1.py
