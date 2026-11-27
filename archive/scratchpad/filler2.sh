#!/bin/bash
# card filler (coordinator 01:54): rung 3 and rung 4 whole player from empty, seeds 30009 on, 500 games a seed, both traced; stops at a seed boundary when $S/filler_stop exists
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; T=$M/traces
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
sd=30010
while [ ! -e $S/filler_stop ] && [ $sd -le 30017 ]; do
  a=$(df --output=avail -BG /mnt/steamlibrary | tail -1 | tr -dc 0-9); [ $a -lt 30 ] && { log "filler stops: only $a GB free on /mnt."; break; }
  for r in 3 4; do c=$S/player_r3.conf; [ $r = 4 ] && c=$S/player_r4b2.conf
    runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$c bash runs/player.sh 500 $sd $T/r${r}_s$sd.out $S/pool_start.bin --trace $T/r${r}_s$sd.bin --tracex > $S/filler_q.txt 2>&1; done
  r=$(python3 runs/luckfit.py $T/r3_s$sd.out --pair $T/r4_s$sd.out 2>&1 | tail -1); echo "seed $sd: $r" >> $S/filler_fit.txt
  log "filler, rung 4 minus rung 3 from empty, seed $sd (500 pairs, both traced in \$M/traces/r3_s$sd and r4_s$sd): $r"
  sd=$((sd+1))
done
log "filler stops after seed $((sd-1))."
T=/mnt/steamlibrary/g2048math/traces
ls $T/r4_s300{10,11,12,13,14,15,16,17}.out >/dev/null 2>&1
b=""; t=""; for s in 30001 30002 30003 30004 30005 30006 30007 30008; do b="$b $S/r4e_base8.out"; done
cat $S/r4e_base8.out $(for s in $(seq 30009 30017); do [ -s $T/r3_s$s.out ] && [ -s $T/r4_s$s.out ] && echo $T/r3_s$s.out; done) > $S/r4all_base.out
cat $S/r4e_test8.out $(for s in $(seq 30009 30017); do [ -s $T/r3_s$s.out ] && [ -s $T/r4_s$s.out ] && echo $T/r4_s$s.out; done) > $S/r4all_test.out
n=$(( $(wc -l < $S/r4all_base.out) ))
echo "- Networks agent $(date +%H:%M): **rung 4 minus rung 3 in the whole player from empty, all pairs so far (seeds 30001 to $((sd-1))): $(python3 runs/luckfit.py $S/r4all_base.out --pair $S/r4all_test.out 2>&1 | tail -1)**" >> JOURNAL.md
