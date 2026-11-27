#!/bin/bash
# (b) --plysum 28672:31744:1 on luck_v22g (checked), while the --cornerum byte check runs on the CPU; then (a') --cornerum on luck_v22g2 if its check passed. Whole player at rung 4 from empty, seeds 30001 to 30008, paired with r4e_SEED.out
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/leaf_f94_16384.bin
log() { echo "- Networks agent $(date +%H:%M): $*" >> JOURNAL.md; }
fit() { python3 runs/luckfit.py $1 --pair $2 2>&1 | tail -1; }
( r() { runs/qrun.sh net 4 7 --membound --shared f94:6 -- env G2048_HUGE=0 PLAYER_FLIGHT=0 PLAYER_BIN=$1 bash runs/player.sh 16 7 $2 $P "${@:3}" > $2.q 2>&1; }
  r $M/bin/luck_v22g2 $S/g2_off.out; r $M/bin/luck_v22g2 $S/g2_cu.out --cornerum
  cmp -s $S/g_ref.out $S/g2_off.out && a=same || a=DIFFERENT; cmp -s $S/g2_off.out $S/g2_cu.out && c="does NOT act" || c=acts
  echo "$a $c" > $S/g2_check.txt
  log "--cornerum (the step-out gate on the moves of the --umask tables only, on A's finding that uni8q and uni6x refuse it) pinned as \$M/bin/luck_v22g2 (md5 $(md5sum $M/bin/luck_v22g2 | cut -c1-12)). 16 games from the 16384 pool, CPU path: off gives $a bytes as luck_v22, and --cornerum $c ($(grep -h 'cornerum' $S/g2_cu.log | cut -c7-200))." ) &
run() { local arm=$1 bin=$2 X=$3 N=$4
  for sd in 30001 30002 30003 30004 30005 30006 30007 30008; do
    runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env G2048_HUGE=0 PLAYER_CONF=$S/player_r4b2.conf PLAYER_BIN=$bin bash runs/player.sh 500 $sd $S/${arm}_$sd.out $S/pool_start.bin $X > $S/gate_q.txt 2>&1
    r=$(fit $S/r4e_$sd.out $S/${arm}_$sd.out); echo "$arm seed $sd: $r" >> $S/gate_fit.txt
    log "$arm, seed $sd (500 pairs from empty, rung 4, test minus whole player): $r | $(grep -h 'cornerout\|plysum' $S/${arm}_$sd.log | cut -c7-130)"
  done
  cat $S/r4e_300{01,02,03,04,05,06,07,08}.out > $S/gate_base.out; cat $S/${arm}_300{01,02,03,04,05,06,07,08}.out > $S/gate_${arm}_all.out
  r=$(fit $S/gate_base.out $S/gate_${arm}_all.out); echo "$arm all: $r" >> $S/gate_fit.txt
  log "**$N in the whole player at rung 4 from empty, 4,000 pairs (seeds 30001 to 30008), test minus whole player: $r**"; }
run ps $M/bin/luck_v22g "--plysum 28672:31744:1" "--plysum 28672:31744:1 (one more ply in the 2048 and 1024 builds)"
wait
if grep -q "^same acts" $S/g2_check.txt; then run cu $M/bin/luck_v22g2 "--cornerum" "--cornerum (the step-out gate on the uni8q and uni6x moves)"; else log "--cornerum check failed ($(cat $S/g2_check.txt)); its test is not run."; fi
echo done
