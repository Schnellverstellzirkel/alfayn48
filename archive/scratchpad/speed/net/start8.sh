#!/bin/bash
# start6.sh: the threaded start-up (net/luck_startpar) against the plain one (net/luck_startlog), 1 game each, alternated twice; then 32 games of the threaded one for the bytes
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048
O="$M/pools/leaf_f94_16384.bin --luck2 weights/x19x.bin --plyempty 0:4,1:4"
for i in 1 2; do for b in startpar2 startpar3; do G2048_STARTLOG=1 PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_$b bash runs/player.sh 1 31 $N/s8_${b}_$i.out $O > /dev/null 2>&1; echo "$b $i: $(grep startlog $N/s8_${b}_$i.log | awk '{printf "%s %s ", $2, $3}')"; done; done
cmp $N/s8_startpar2_1.out $N/s8_startpar3_1.out && echo "1 game: same bytes"
PLAYER_FLIGHT=0 PLAYER_BIN=$N/luck_startpar3 /usr/bin/time -f "32 games startpar3: %e s wall, %U s user" bash runs/player.sh 32 31 $N/s8_32.out $O 2>&1 | tail -1
cmp $N/prof1.out $N/s8_32.out && echo "32 games: same bytes as the v17 luck (prof1.out)"
