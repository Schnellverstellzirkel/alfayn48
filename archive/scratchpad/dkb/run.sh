#!/bin/bash
# dkb (networks agent 2026-11-22, THEORY 9.59): does a death gap rescue the collapsed blk1? One job, three runs, the same first 200
# games of the block gate (pools/leaf_f94_16384.bin, seed 41), binary luck_v22n_dk (live src of 04:57 + DEADV/DEADK, off by default).
# (0) f94, no gap: must equal the first 200 of gb_f94.out (same play as luck_v22f). (1) f94, G2048_DEADK=1. (2) blk1 through its
# overlay (G2048_NETOVL), G2048_DEADK=1. Fixed counts, read once: 200 games each.
cd /home/amipo/workspace/Glass-of-water/g2048; S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
B=$S/speed/net/luck_v22n_dk; P=/mnt/steamlibrary/g2048math/pools/leaf_f94_16384.bin
export PLAYER_BIN=$B G2048_HUGE=0 PLAYER_CONF=$S/dkb/conf_noumply.conf
bash runs/player.sh 200 41 $S/dkb/f94_k0.out $P > /dev/null 2>&1
head -200 $S/gb_f94.out | cmp -s - $S/dkb/f94_k0.out && echo "k0 SAME as gb_f94" || echo "k0 DIFFERENT from gb_f94"
G2048_DEADK=1 bash runs/player.sh 200 41 $S/dkb/f94_k1.out $P --trace $S/dkb/f94_k1.tr --tracex > /dev/null 2>&1
G2048_NETSHARE=0 G2048_NETOVL=/mnt/steamlibrary/g2048math/ovl/blk1_f94.ovl G2048_DEADK=1 bash runs/player.sh 200 41 $S/dkb/blk1_k1.out $P --trace $S/dkb/blk1_k1.tr --tracex > /dev/null 2>&1
for f in f94_k0 f94_k1 blk1_k1; do echo "$f: $(awk '{s+=$1} END {print s}' $S/dkb/$f.out) of 200 won"; done
echo "gb_f94 first 200: $(head -200 $S/gb_f94.out | awk '{s+=$1} END {print s}'), gb_blk1 first 200: $(head -200 $S/gb_blk1.out | awk '{s+=$1} END {print s}')"
