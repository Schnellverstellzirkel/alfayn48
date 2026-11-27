#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math
r() { runs/qrun.sh net 4 7 --membound --shared f94:6 -- env G2048_HUGE=0 PLAYER_FLIGHT=0 PLAYER_BIN=$1 bash runs/player.sh 32 7 $2 $S/tech_p30720.bin "${@:3}" > $2.q 2>&1; }
r $M/bin/luck_v22 $S/lo_ref.out
r $M/bin/luck_v22lo $S/lo_off.out
r $M/bin/luck_v22lo $S/lo_on.out --layoff 30720:31744
cmp -s $S/lo_ref.out $S/lo_off.out && a=same || a=DIFFERENT; cmp -s $S/lo_off.out $S/lo_on.out && c="does NOT act" || c=acts
echo "- Networks agent $(date +%H:%M): --layoff LO:HI built (luck.rs; pinned as \$M/bin/luck_v22lo, md5 $(md5sum $M/bin/luck_v22lo | cut -c1-12)). Whole player, 32 games from tech_p30720.bin, seed 7, CPU path: off gives $a bytes as luck_v22, and with --layoff 30720:31744 the option $c ($(grep -h 'layoff' $S/lo_on.log | cut -c7-140))." >> JOURNAL.md
echo done $a $c
