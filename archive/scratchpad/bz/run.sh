#!/bin/bash
# data agent: (A) 500-game byte check of THE player with the block-form tables (luck_v22q) against the luck_v22p run
# p4s_30001 (pool_start.bin, seed 30001, rung 4 on the flight); (B) timing old form against block form, same build
# luck_v22q, whole player at 3-ply on the CPU (depth rule left out), 100 games from the 16384 pool, alternated twice.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
/usr/bin/time -f "A block user %U sys %S wall %e" env PLAYER_CONF=runs/player_blkz.conf bash runs/player.sh 500 30001 $S/bz/A_blkz_30001.out $S/pool_start.bin 2>&1 | tail -3
cmp <(cut -d' ' -f1-4 $S/p4s_30001.out) <(cut -d' ' -f1-4 $S/bz/A_blkz_30001.out) && echo "A: columns 0 to 3 SAME as luck_v22p"
cmp $S/p4s_30001.out $S/bz/A_blkz_30001.out && echo "A: SAME BYTES as luck_v22p p4s_30001"
grep -E "umask|frame tables" $S/p4s_30001.log | md5sum; grep -E "umask|frame tables" $S/bz/A_blkz_30001.log | md5sum
export PLAYER_DROP=rule PLAYER_BIN=$M/bin/luck_v22q
for r in 1 2; do
  /usr/bin/time -f "B old$r user %U sys %S wall %e" bash runs/player.sh 100 777 $S/bz/B_old$r.out $M/pools/leaf_f94_16384.bin 2>&1 | tail -1
  /usr/bin/time -f "B blk$r user %U sys %S wall %e" env PLAYER_CONF=runs/player_blkz.conf bash runs/player.sh 100 777 $S/bz/B_blk$r.out $M/pools/leaf_f94_16384.bin 2>&1 | tail -1
done
sha256sum $S/bz/B_*.out | cut -c1-16 | sort | uniq -c
