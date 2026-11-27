#!/bin/bash
# awayA.sh (Lean 2026-11-27, coordinator's (c) step ii): st11k top from 30592 with live's settings (byte-checked: --u16 --outv 0 --away 0.5
# gives live's 624 of 624 layer files from 30784) except --away 0.593 (the measured away/home 32768 ratio, SQ/pi/away.txt), spliced on
# live below 30592 (PI/hybA), then the stack4n player with it on the 11,333 entry boards (seed 1127, --stopmore 11, luck_v41c CPU path,
# traced) and pairaway.py against live0. Steps are marked done in PI/A.N.done.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq; PI=/mnt/steamlibrary/g2048math/lean_pi; M=/mnt/steamlibrary/g2048math
T=$M/tgt_lean/release; B=$M/blk/st11k; Q="bash runs/qrun.sh math"; LB=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/luck_v41c
cd /home/amipo/workspace/Glass-of-water/g2048
if [ ! -f $PI/A.1.done ]; then echo "== solve $(date +%H:%M)"; $Q 4 4 --est 1200 --value 65 -- /usr/bin/time -f "%e s %M KB" $T/blkud 6 $B/arr.bin --arrin $B/arr.bin --smin 30592 --target 11 --scap 31232 --dup 7 --hcap 80 \
    --homew bcde --homed acde --away 0.593 --u16 --outv 0 --eps 0.0002 --maskout $PI/topA 2>&1 | grep -E "^G = |mask table| s [0-9]+ KB|rror|panic" || exit 1; touch $PI/A.1.done; fi
if [ ! -f $PI/A.2.done ]; then rm -rf $PI/hybA; $T/dropstat splice $B $PI/topA $PI/hybA 30592 || exit 2
  sed "s#\"\$M/blk/st11k\"#\"$PI/hybA\"#" runs/player_stack4n.conf > $PI/conf_hybA.conf; [ "$(diff runs/player_stack4n.conf $PI/conf_hybA.conf | grep -c '^>')" = 1 ] || { echo "conf diff is not one line"; exit 2; }; touch $PI/A.2.done; fi
if [ ! -f $PI/A.3.done ]; then echo "== play $(date +%H:%M)"; N=$(( $(stat -c %s $PI/entry30528.bin) / 8 ))
  $Q 4 4 --gpu 0 --est 900 --value 64 -- env -u G2048_GPUW -u G2048_GPUCHUNK -u G2048_GPUWAIT PLAYER_FLIGHT=0 PLAYER_CONF=$PI/conf_hybA.conf PLAYER_BIN=$LB bash runs/player.sh $N 1127 $PI/playA.out $PI/entry30528.bin --stopmore 11 --trace $PI/playA.tr --tracex | tail -2
  [ "$(wc -l < $PI/playA.out)" = "$N" ] || exit 3; touch $PI/A.3.done; fi
echo "== read $(date +%H:%M)"; $Q 1 3 --est 300 --value 65 -- python3 $S/pi/pairaway.py playA
