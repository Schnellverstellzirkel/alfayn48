#!/bin/bash
# techA/surv/arm.sh SEED GAMES (techniques agent A, 2026-11-23, Lean 9.84 and 9.85): survival override arm, paired from an empty board.
# Arm: on boards with tile sum 20480 to 31743, 0 or 1 empty cell, where a masked table forced the move, play the move of best exact
# survival over 10 tiles when it beats the table move by 2 points or more. Base and arm use the rebased binary (shared luck.rs 39cdd3a068f4
# plus off-by-default flags). Checks: (1) flags off gives the bytes of luck_v23 on 32 games; (2) the arm in full equals its follow run on 16 games.
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; G=$2; O=/mnt/steamlibrary/g2048math/techA/surv; MY=/mnt/steamlibrary/g2048math/techA/luck_surv2; unset PLAYER_DROP
ARM="--survive 10 --seps 0.02 --survall --survemp 1 --survforced --survbest --survmin 20480 --survmax 31744"
if ! [ -e $O/bytes.ok ]; then
  PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v23 bash runs/player.sh 32 $S $O/v23.chk.out > /dev/null 2>&1
  PLAYER_BIN=$MY bash runs/player.sh 32 $S $O/my.chk.out > /dev/null 2>&1
  [ -s $O/v23.chk.out ] && cmp -s $O/v23.chk.out $O/my.chk.out && touch $O/bytes.ok || { echo "CHECK 1 FAILED: flags off differs from luck_v23"; exit 3; }
  echo "check 1 passed $(date +%H:%M)"; fi
export PLAYER_BIN=$MY
if ! [ -e $O/follow.ok ]; then
  bash runs/player.sh 16 $S $O/arm.chk.out "" $ARM > /dev/null 2>&1
  bash runs/sched/follow.sh 20480 16 $S - $O/arm.chkf.out $ARM > /dev/null 2>&1
  [ -s $O/arm.chk.out ] && cmp -s $O/arm.chk.out $O/arm.chkf.out && touch $O/follow.ok || { echo "CHECK 2 FAILED: full differs from follow"; exit 3; }
  echo "check 2 passed $(date +%H:%M)"; fi
t0=$(date +%s)
bash runs/sched/follow.sh 20480 $G $S - $O/arm_$S.out $ARM --srclog $O/arm_$S.src --slog $O/arm_$S.slog | tee $O/arm_$S.follow
echo "arm done in $(( $(date +%s) - t0 )) s ($(date +%H:%M))"
B=$(grep -o "base .*" $O/arm_$S.follow | cut -d' ' -f2); python3 runs/luckfit.py $B --pair $O/arm_$S.out > $O/arm_$S.read 2>&1; cat $O/arm_$S.read
grep "survive" $O/arm_$S.log 2>/dev/null | tail -1
