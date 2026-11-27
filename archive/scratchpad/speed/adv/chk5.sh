#!/bin/bash
# chk5.sh SEED F (architecture agent 2026-11-27 05:40, coordinator's condition on the rescue): replay chunk F of stack5_empty_SEED,
# already played on the card, on the CPU path with rescue.sh's exact command, and cmp with the card's t_cF.out. If it differs, the
# rescued chunks in rescue/LIST are replayed later and the seed reads wait.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
SEED=$1; F=$2; R=$A/rescue/chk_s${SEED}_c$F; D=$M/pairtest/stack5_empty_$SEED; mkdir -p $R
cd /home/amipo/workspace/Glass-of-water/g2048; for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do [ "$v" = G2048_QJOB ] || unset $v; done
t0=$(date +%s)
PLAYER_FLIGHT=0 PLAYER_CONF=runs/player_stack5.conf bash runs/player.sh 250 $SEED $R/t_c$F.part.out "" --first $F > $R/t_c$F.run 2>&1 || { echo "chk5: seed $SEED chunk $F failed: $(tail -2 $R/t_c$F.run)"; exit 3; }
if cmp -s $R/t_c$F.part.out $D/t_c$F.out; then echo "chk5: seed $SEED chunk $F on the CPU path EQUALS the card's t_c$F.out ($(wc -l < $D/t_c$F.out) games, $(( $(date +%s) - t0 )) s)"
else echo "chk5: seed $SEED chunk $F on the CPU path DIFFERS from the card: $(paste -d' ' $R/t_c$F.part.out $D/t_c$F.out | awk '{h=NF/2; d=0; for(k=1;k<=h;k++) if($k!=$(k+h)) d=1; c+=d} END{print c+0}') of 250 games differ"; fi
