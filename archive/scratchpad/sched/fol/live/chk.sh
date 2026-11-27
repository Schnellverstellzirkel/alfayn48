#!/bin/bash
# luck_fol without --follow against the live luck_v23, live player.conf, 50 games from an empty board, one seed (coordinator's condition).
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sched/fol/live
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
PLAYER_BIN=$M/bin/luck_v23 bash runs/player.sh 50 904 $D/v23.out "" > /dev/null 2>&1
PLAYER_BIN=$M/bin/luck_fol bash runs/player.sh 50 904 $D/fol.out "" > /dev/null 2>&1
md5sum $M/bin/luck_v23 $M/bin/luck_fol | cut -c1-8; wc -l $D/v23.out $D/fol.out
cmp $D/v23.out $D/fol.out && echo "luck_fol and luck_v23: same bytes on the live conf"
for f in v23 fol; do tail -1 $D/$f.log | cut -c1-200; done
