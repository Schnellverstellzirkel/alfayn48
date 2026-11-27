#!/bin/bash
# rescue2.sh MODE SEED F DIR CONF (architecture agent 2026-11-27 11:10, coordinator's order): a cliff rescue of chunk F (250 games)
# of the pairtest directory DIR, played with the arm conf CONF. MODE card: on the card with luck_v43b (PLAYER_BIN, bytes equal to
# luck_v40 on 6 runs of 250 games) and G2048_ALLOCWAIT=300, so a chunk that still cannot get room fails after 5 minutes; it then
# queues itself in MODE cpu (qrun --gpu 0) and ends, so the card reservation is not held for an hour. MODE cpu: PLAYER_FLIGHT=0
# (--fold, no card) with the conf's own BIN, as rescue.sh (chk41, bl5chk and chk5 equal). Queue MODE card with
#   runs/qrun.sh speed 1 6 --gpu 900 --gshared f94:5800 --shared f94:6 --value V --est 900 -- bash rescue2.sh card SEED F DIR CONF
# The result is placed as DIR/t_cF.out (cp then mv inside DIR); if the arm wrote t_cF.out first, the two are compared.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; M=/mnt/steamlibrary/g2048math
MODE=$1; SEED=$2; F=$3; D=$4; CONF=$5
[ -n "$CONF" ] && [ -d "$D" ] || { echo "usage: rescue2.sh card|cpu SEED F DIR CONF"; exit 2; }
R=$A/rescue/$(basename $D)_c$F; mkdir -p $R
cd /home/amipo/workspace/Glass-of-water/g2048; [ -f "$CONF" ] || { echo "rescue2: no conf $CONF"; exit 2; }
for v in $(env | grep -E "^(G2048_|PLAYER_)" | cut -d= -f1); do [ "$v" = G2048_QJOB ] || unset $v; done
t0=$(date +%s); out=$R/t_c$F.$MODE.out; rm -f $out
if [ "$MODE" = card ]; then
  G2048_ALLOCWAIT=300 PLAYER_BIN=$M/bin/luck_v43b PLAYER_CONF=$CONF bash runs/player.sh 250 $SEED $out "" --first $F > $R/t_c$F.card.run 2>&1
  n=$(wc -l < $out 2>/dev/null || echo 0)
  if [ "$n" != 250 ]; then
    echo "rescue2: $(basename $D) chunk $F on the card with luck_v43b failed after $(( $(date +%s) - t0 )) s ($n games; $(grep -o 'no room on the card for [0-9]* bytes' ${out%.out}.log | tail -1)); queued on the CPU path ($(date +%H:%M))"
    setsid nohup runs/qrun.sh speed 2 8 --timed --gpu 0 --shared f94:6 --value 67.06 --est 1500 -- bash $A/rescue2.sh cpu $SEED $F $D $CONF > $R/cpu.txt 2>&1 < /dev/null &
    exit 0; fi
elif [ "$MODE" = cpu ]; then
  PLAYER_FLIGHT=0 PLAYER_CONF=$CONF bash runs/player.sh 250 $SEED $out "" --first $F > $R/t_c$F.cpu.run 2>&1 || { echo "rescue2: cpu $(basename $D) chunk $F failed: $(tail -2 $R/t_c$F.cpu.run)"; exit 3; }
  n=$(wc -l < $out); [ "$n" = 250 ] || { echo "rescue2: cpu $(basename $D) chunk $F has $n of 250 games"; exit 3; }
else echo "rescue2: MODE is card or cpu"; exit 2; fi
if [ -f $D/t_c$F.out ]; then
  cmp -s $out $D/t_c$F.out && echo "rescue2: $(basename $D) chunk $F: the arm wrote it first; the $MODE rescue is EQUAL on 250 games ($(( $(date +%s) - t0 )) s)" || echo "rescue2: $(basename $D) chunk $F: the arm wrote it first; the $MODE rescue DIFFERS"
else
  cp $out $D/.t_c$F.out.$MODE && mv $D/.t_c$F.out.$MODE $D/t_c$F.out && echo "rescue2: $(basename $D) chunk $F done ($MODE) in $(( $(date +%s) - t0 )) s, placed as $D/t_c$F.out at $(date +%H:%M)"
fi
