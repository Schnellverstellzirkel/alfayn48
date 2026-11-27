#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/leaf_f94_16384.bin
r() { runs/qrun.sh net 4 7 --membound --shared f94:6 -- env G2048_HUGE=0 PLAYER_FLIGHT=0 PLAYER_BIN=$1 bash runs/player.sh 16 7 $2 $P "${@:3}" > $2.q 2>&1; }
r $M/bin/luck_v22 $S/g_ref.out; r $M/bin/luck_v22g $S/g_off.out
r $M/bin/luck_v22g $S/g_co.out --cornerout; r $M/bin/luck_v22g $S/g_ps.out --plysum 28672:31744:1
cmp -s $S/g_ref.out $S/g_off.out && a=same || a=DIFFERENT
cmp -s $S/g_off.out $S/g_co.out && c="does NOT act" || c=acts; cmp -s $S/g_off.out $S/g_ps.out && p="does NOT act" || p=acts
echo "- Networks agent $(date +%H:%M): --cornerout and --plysum LO:HI:ADD built in luck.rs, pinned as \$M/bin/luck_v22g (md5 $(md5sum $M/bin/luck_v22g | cut -c1-12)). Whole player at rung 4, 16 games from the 16384 pool, seed 7, CPU path: off gives $a bytes as luck_v22; --cornerout $c ($(grep -h 'cornerout' $S/g_co.log | cut -c7-200)); --plysum 28672:31744:1 $p ($(grep -h 'plysum' $S/g_ps.log | cut -c7-120)). Times: $(for f in ref off co ps; do echo -n "$f $(grep -h 'wall\|s wall' $S/g_$f.out.q | tail -1 | cut -c1-40); "; done)" >> JOURNAL.md
echo done $a $c $p
