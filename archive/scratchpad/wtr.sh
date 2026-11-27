#!/bin/bash
# 1,500 more whole-player games from empty with full traces (flight, luck_v22, player.conf), 500 per seed 30002 30003 30004, then mx_cmp2.py on all 2,000 against mx_d4
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; T=$M/traces
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
for sd in 30002 30003 30004; do
  [ -s $T/whole_s$sd.out ] && continue; t0=$(date +%s)
  runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 bash runs/player.sh 500 $sd $T/whole_s$sd.out $S/pool_start.bin --trace $T/whole_s$sd.bin --tracex > $S/wtr_$sd.q 2>&1
  log "whole-player traces, seed $sd: 500 games from empty, flight, $(( $(date +%s) - t0 )) s: $(tail -1 $T/whole_s$sd.log | cut -c1-110); \$M/traces/whole_s$sd.bin $(( $(stat -c %s $T/whole_s$sd.bin) / 1000000 )) MB"
done
cat $T/whole_s3000{1,2,3,4}.bin > $T/whole_2000.bin; cat $T/whole_s3000{1,2,3,4}.out > $S/whole_2000.out
python3 runs/luckfit.py $S/whole_2000.out --line > $S/whole_2000_fit.txt 2>&1
runs/qrun.sh net 1 2 -- python3 $S/mx_cmp2.py whole=$T/whole_2000.bin mx_d4=$M/macroxue/run/mx_d4_a.bin > $S/mx_cmp_whole2000.txt 2>&1
rm -f $T/whole_2000.bin
log "whole-player traces: 2,000 games from empty (seeds 30001 to 30004): $(cat $S/whole_2000_fit.txt | tail -1 | cut -c1-150). Build table against the record player's d4 in \$S/mx_cmp_whole2000.txt."
echo done
