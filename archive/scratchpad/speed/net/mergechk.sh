#!/bin/bash
# mergechk.sh (architecture agent, 2026-11-23): luck_merge = live src + data_far_fastgpu.patch + data_gpushare_fastgpu.patch (crate22). Stand-in, 30 games of
# entry_28672 seed 41 on player_live6.conf, against the live bytes d_live.out; then the guard on an unimplemented leaf setting.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live6.conf
PLAYER_BIN=$N/luck_merge G2048_FAKEGPU=1 bash runs/player.sh 30 41 $N/mg_fake.out $M/pools/entry_28672.bin > /dev/null 2>&1
cmp -s $N/mg_fake.out $N/d_live.out && echo "merge, nothing set, stand-in: same bytes as live" || echo "merge stand-in: DIFFERENT"
PLAYER_BIN=$N/luck_merge G2048_LEAFBLK=1 G2048_GPUWAIT=0 timeout 120 bash runs/player.sh 2 41 $N/mg_guard.out $M/pools/entry_28672.bin > /dev/null 2>&1; echo "guard run exit $? : $(grep -h "does not implement" $N/mg_guard.log | cut -c1-120)"
