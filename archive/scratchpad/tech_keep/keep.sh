#!/bin/bash
# techniques agent A, 2026-11-22: the Lean agent's root filter on 4x4 (--tkeep 16384:32768, THEORY 9.54): after the 16384 arrives, play the
# best search move that keeps the largest tile in a corner with the second-largest next to it on an edge (fallback: the search move).
# Smoke on 32 entries to +4096, then 500 paired full games from pools/leaf_f94_16384.bin (entries 0 to 499), seed 41, both arms traced
# for a build-by-build reading (mx_cmp2). One binary, frozen conf.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_keep; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_keep PLAYER_CONF=$S/tech_frozen_0113.conf
python3 -c "d=open('$M/pools/leaf_f94_16384.bin','rb').read(); open('$D/p32.bin','wb').write(d[:256]); open('$D/p500.bin','wb').write(d[:4000])"
runs/player.sh 32 41 $D/sm.out $D/p32.bin --pstop 4096 --tkeep 16384:32768 > $D/sm.txt 2>&1
grep -h tkeep $D/sm.log > $D/smoke.txt
runs/player.sh 500 41 $D/base.out $D/p500.bin --trace $M/tech_open/keep_base.trace --tracex > $D/base.txt 2>&1
runs/player.sh 500 41 $D/arm.out $D/p500.bin --tkeep 16384:32768 --trace $M/tech_open/keep_arm.trace --tracex > $D/arm.txt 2>&1
echo "keep: $(grep -h tkeep $D/arm.log) | $(python3 runs/luckfit.py $D/base.out --pair $D/arm.out | tail -1)" > $D/result.txt
python3 $S/mx_cmp2.py base=$M/tech_open/keep_base.trace arm=$M/tech_open/keep_arm.trace > $D/builds.txt 2>&1
# 09:05 add, after THEORY 9.56 (coordinator): forbid the exit only from the arrival to 20480, played from the 2,688 exit boards
# (vm_exit.bin, first 500), paired, both traced, read build by build. A loss here means the exit is part of the plan.
python3 -c "d=open('$S/vm_exit.bin','rb').read(); open('$D/x500.bin','wb').write(d[:4000])"
runs/player.sh 500 43 $D/xbase.out $D/x500.bin --trace $M/tech_open/keepx_base.trace --tracex > $D/xbase.txt 2>&1
runs/player.sh 500 43 $D/xarm.out $D/x500.bin --tkeep 16384:20480 --trace $M/tech_open/keepx_arm.trace --tracex > $D/xarm.txt 2>&1
echo "keepx 16384:20480 from exit boards: $(grep -h tkeep $D/xarm.log) | $(python3 runs/luckfit.py $D/xbase.out --pair $D/xarm.out | tail -1)" > $D/resultx.txt
python3 $S/mx_cmp2.py base=$M/tech_open/keepx_base.trace arm=$M/tech_open/keepx_arm.trace > $D/buildsx.txt 2>&1
