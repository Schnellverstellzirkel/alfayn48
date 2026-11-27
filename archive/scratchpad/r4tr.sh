#!/bin/bash
# after the night chain: rung-4 traces from empty on seeds 30001 to 30004 (the same games as r4e_*.out, now with --trace --tracex), then mx_cmp2.py rung 3 against rung 4
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; T=$M/traces
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
while ps -eo cmd | grep -q "^bash $S/night.sh"; do sleep 60; done
for sd in 30001 30002 30003 30004; do
  runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$S/player_r4b2.conf bash runs/player.sh 500 $sd $T/r4_s$sd.out $S/pool_start.bin --trace $T/r4_s$sd.bin --tracex > $S/r4tr_$sd.q 2>&1
  cmp -s $T/r4_s$sd.out $S/r4e_$sd.out && same=same || same=DIFFERENT
  log "rung-4 traces, seed $sd: 500 games from empty, $same games as the untraced rung-4 run; \$M/traces/r4_s$sd.bin $(( $(stat -c %s $T/r4_s$sd.bin) / 1000000 )) MB"
done
cat $T/r4_s3000{1,2,3,4}.bin > $T/r4_2000.bin
runs/qrun.sh net 1 2 -- python3 $S/mx_cmp2.py rung3=$T/whole_2000.bin rung4=$T/r4_2000.bin > $S/mx_cmp_r3r4.txt 2>&1
rm -f $T/r4_2000.bin
log "build table, rung 3 against rung 4 in the whole player (2,000 paired games from empty each, seeds 30001 to 30004), in \$S/mx_cmp_r3r4.txt: $(grep -E '^ +(8192|4096|2048|1024|512|256|128|cascade) \|' $S/mx_cmp_r3r4.txt | awk -F'|' '{gsub(/ /,"",$1); printf "%s %s; ", $1, $4}')"
echo done
