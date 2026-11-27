#!/bin/bash
# chk41_cpu.sh (architecture agent 2026-11-27 01:40, coordinator): the same check on the CPU path (PLAYER_FLIGHT=0), into chk41cpu/.
# architecture agent 2026-11-27 01:05 (Lean's question): does luck_v41c (luck_v40's code plus --stopmore, the same library build time) play
# runs/player_stack4n.conf byte for byte like luck_v40? Chunk 0 of stack4n_own26880_1 (250 games, own26880, seed 1, --first 0) again with
# PLAYER_BIN=luck_v41c, compared with the luck_v40 t_c0.out of that pairtest. luck_v42 the same way (its library is newer).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math; D=$A/chk41cpu
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do unset $v; done
R=$M/pairtest/stack4n_own26880_1/t_c0.out
for b in $A/luck_v41c $M/bin/luck_v42; do n=$(basename $b)
  PLAYER_FLIGHT=0 PLAYER_CONF=runs/player_stack4n.conf PLAYER_BIN=$b bash runs/player.sh 250 1 $D/$n.out $M/pools/own/own26880.bin --first 0 > $D/$n.run 2>&1
  if cmp -s $D/$n.out $R; then echo "chk41: $n equals luck_v40 on 250 of 250 stack4n games"; else echo "chk41: $n DIFFERS from luck_v40: $(paste -d" " $D/$n.out $R | awk '{h=NF/2; d=0; for(k=1;k<=4;k++) if($k!=$(k+h)) d=1; c+=d} END{print c+0}') of 250 games differ in the first four fields"; fi
done
