#!/bin/bash
# rescue.sh SEED F (architecture agent 2026-11-27 05:25): chunk F of stack5_empty_SEED (250 games) on the CPU path (PLAYER_FLIGHT=0:
# --fold, no card), for a chunk whose card peak does not fit next to the f94 server even alone (seed 4 chunk 2750 at 05:14: holds
# 1952 MiB, 64 MiB more cannot be had with 85 MiB free and no other client). The CPU path plays luck_v40's card bytes (chk41 250 of
# 250, bl5chk 2,092 of 2,092). The result goes into the pairtest directory as t_cF.out (mv inside that directory), so the next
# try of pairtest skips the chunk; if the card wrote t_cF.out first, the two are compared.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
SEED=$1; F=$2; R=$A/rescue/s${SEED}_c$F; D=$M/pairtest/stack5_empty_$SEED; mkdir -p $R
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do [ "$v" = G2048_QJOB ] || unset $v; done
t0=$(date +%s)
PLAYER_FLIGHT=0 PLAYER_CONF=runs/player_stack5.conf bash runs/player.sh 250 $SEED $R/t_c$F.part.out "" --first $F > $R/t_c$F.run 2>&1 || { echo "rescue: seed $SEED chunk $F failed: $(tail -2 $R/t_c$F.run)"; exit 3; }
n=$(wc -l < $R/t_c$F.part.out); [ "$n" = 250 ] || { echo "rescue: seed $SEED chunk $F has $n of 250 games"; exit 3; }
if [ -f $D/t_c$F.out ]; then
  cmp -s $R/t_c$F.part.out $D/t_c$F.out && echo "rescue: seed $SEED chunk $F: the card wrote it first; CPU path EQUAL to the card on 250 games ($(( $(date +%s) - t0 )) s)" || echo "rescue: seed $SEED chunk $F: the card wrote it first; CPU path DIFFERS from the card"
else
  cp $R/t_c$F.part.out $D/.t_c$F.out.cpu && mv $D/.t_c$F.out.cpu $D/t_c$F.out && echo "rescue: seed $SEED chunk $F done on the CPU path in $(( $(date +%s) - t0 )) s, placed as $D/t_c$F.out at $(date +%H:%M)"
fi
