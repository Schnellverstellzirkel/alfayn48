#!/bin/bash
# 1024-build hand-off: same-bytes check of the chain gate, then the whole player against the whole player with --layoff chain:14:11, flight, seeds 7 8 9, 903 games each from tech_p30720.bin
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; B=$M/bin/luck_v22lo
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
c() { runs/qrun.sh net 4 7 --membound --shared f94:6 -- env G2048_HUGE=0 PLAYER_FLIGHT=0 PLAYER_BIN=$B bash runs/player.sh 32 7 $1 $S/tech_p30720.bin "${@:2}" > $1.q 2>&1; }
c $S/lo_off.out; c $S/lo_on.out --layoff chain:14:11
cmp -s $S/lo_ref.out $S/lo_off.out && a=same || a=DIFFERENT; cmp -s $S/lo_off.out $S/lo_on.out && k="does NOT act" || k=acts
log "--layoff chain:M:T added (techniques agent A's chain state: largest 2^M, ranks read down while present once, tail 2^T), pinned as \$M/bin/luck_v22lo (md5 $(md5sum $B | cut -c1-12)). Whole player, 32 games from tech_p30720.bin, CPU path: off gives $a bytes as luck_v22, and with --layoff chain:14:11 the option $k ($(grep -h 'layoff' $S/lo_on.log | cut -c7-150))."
[ $a = same ] || exit 1
f() { runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_BIN=$B bash runs/player.sh 903 $1 $2 $S/tech_p30720.bin "${@:3}" > $2.q 2>&1; }
for sd in 7 8 9; do
  f $sd $S/hd_base_$sd.out; f $sd $S/hd_off_$sd.out --layoff chain:14:11
  r=$(python3 runs/luckfit.py $S/hd_base_$sd.out --pair $S/hd_off_$sd.out 2>&1 | tail -1); echo "seed $sd: $r" >> $S/hd_fit.txt
  log "1024 hand-off, seed $sd (903 pairs from tech_p30720.bin, flight; hand-off minus whole player): $r | $(grep -h 'layoff' $S/hd_off_$sd.log | cut -c7-120)"
done
cat $S/hd_base_{7,8,9}.out > $S/hd_base_all.out; cat $S/hd_off_{7,8,9}.out > $S/hd_off_all.out
r=$(python3 runs/luckfit.py $S/hd_base_all.out --pair $S/hd_off_all.out 2>&1 | tail -1); echo "all: $r" >> $S/hd_fit.txt
log "**1024 hand-off, seeds 7 to 9 (2,709 pairs): $r**"
