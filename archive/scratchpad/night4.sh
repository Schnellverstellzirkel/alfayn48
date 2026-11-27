#!/bin/bash
# night4.sh: check of the GPU build of 00:44 (coroutine games, --luck2 in one batch) against the build before the speed scripts,
# then seeds 22 to 24 of the whole-player test (the unchanged player and --plyempty 0:4,1:4 in turn), on the GPU if the check
# says SAME for gpuflight, else on the CPU with the old build.
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 22 --gpu 6800 -- runs/speed_check_luck.sh $S/luck_ref $S/luck_g2 256 256 gpuflight plain > $S/speed_check.log 2>&1
if grep -q "^SAME: gpuflight" $S/speed_check.log; then W=wpg2.sh; Q="2 22 --gpu 6800"; X="--gpuflight 256"; else W=wp.sh; Q="3 22"; X=""; fi
echo "night: $W $Q $X" >> $S/speed_check.log
for sd in 22 23 24; do
  runs/qrun.sh net $Q -- bash $S/$W A $sd 3600 $X > $S/wp_A_$sd.runlog 2>&1
  runs/qrun.sh net $Q -- bash $S/$W B $sd 3600 --plyempty 0:4,1:4 --dlog $S/wp_B_dlog_SEED.txt $X > $S/wp_B_$sd.runlog 2>&1
done
echo done > $S/night_done.txt
