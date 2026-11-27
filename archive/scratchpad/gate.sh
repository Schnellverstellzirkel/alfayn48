#!/bin/bash
# after the filler: (a) --cornerout, (b) --plysum 28672:31744:1, each in the whole player at rung 4 from empty, seeds 30001 to 30008, 500 games a seed, paired with the rung-4 arms (r4e_SEED.out, luck_v22, same bytes when off)
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
fit() { python3 runs/luckfit.py $1 --pair $2 2>&1 | tail -1; }
while ps -eo cmd | grep -q "^bash $S/filler.sh"; do sleep 30; done
for arm in co ps; do
  [ $arm = co ] && { X="--cornerout"; N="--cornerout (search move when a layer keeps the largest tile in its corner and the search leaves it)"; } || { X="--plysum 28672:31744:1"; N="--plysum 28672:31744:1 (one more ply in the 2048 and 1024 builds)"; }
  for sd in 30001 30002 30003 30004 30005 30006 30007 30008; do
    runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$S/player_r4b2.conf PLAYER_BIN=$M/bin/luck_v22g bash runs/player.sh 500 $sd $S/${arm}_$sd.out $S/pool_start.bin $X > $S/gate_q.txt 2>&1
    r=$(fit $S/r4e_$sd.out $S/${arm}_$sd.out); echo "$arm seed $sd: $r" >> $S/gate_fit.txt
    log "$arm, seed $sd (500 pairs from empty, rung 4, test minus whole player): $r | $(grep -h 'cornerout\|plysum' $S/${arm}_$sd.log | cut -c7-130)"
  done
  cat $S/r4e_300{01,02,03,04,05,06,07,08}.out > $S/gate_base.out; cat $S/${arm}_300{01,02,03,04,05,06,07,08}.out > $S/gate_${arm}_all.out
  r=$(fit $S/gate_base.out $S/gate_${arm}_all.out); echo "$arm all: $r" >> $S/gate_fit.txt
  log "**$N in the whole player at rung 4 from empty, 4,000 pairs (seeds 30001 to 30008), test minus whole player: $r**"
done
echo done
