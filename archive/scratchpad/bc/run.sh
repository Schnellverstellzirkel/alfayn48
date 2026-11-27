#!/bin/bash
# data agent byte check: the whole player (3-ply on the CPU, the depth rule left out), 100 games from the 16384 pool,
# st13c in the old form against the block form (M/blkz/st13c), same binary; then cmp of the .out files
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/bc
M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_DROP=rule PLAYER_BIN=target_data2/release/luck
for r in 1 2; do
/usr/bin/time -f "off user %U sys %S wall %e" bash runs/player.sh 100 777 $S/off$r.out $M/pools/leaf_f94_16384.bin 2>&1 | tail -2
PLAYER_CONF=$S/player_blkz.conf /usr/bin/time -f "on user %U sys %S wall %e" bash runs/player.sh 100 777 $S/on$r.out $M/pools/leaf_f94_16384.bin 2>&1 | tail -2
done
grep "umask 4" $S/off1.log $S/on1.log
cmp $S/off1.out $S/on1.out && echo "SAME BYTES off1 on1"; cmp $S/off1.out $S/off2.out && echo "SAME BYTES off1 off2"; cmp $S/on1.out $S/on2.out && echo "SAME BYTES on1 on2"
sha256sum $S/*.out | cut -c1-16
