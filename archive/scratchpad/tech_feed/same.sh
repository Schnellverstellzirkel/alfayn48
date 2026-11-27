#!/bin/bash
# same-bytes check: luck_v22 against the --tfeed build with the flag off, 100 games from the first 100 entries, seed 31 (compared with base0.out)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_feed
cd /home/amipo/workspace/Glass-of-water/g2048
python3 -c "d=open('$D/pool28672.bin','rb').read(); open('$D/first100.bin','wb').write(d[:800])"
PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22 runs/player.sh 100 31 $D/v22_100.out $D/first100.bin --pstop 3072 > $D/v22_100.txt 2>&1
PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_feed runs/player.sh 100 31 $D/feedoff_100.out $D/first100.bin --pstop 3072 > $D/feedoff_100.txt 2>&1
echo "v22 $(md5sum < $D/v22_100.out) | feed build, flag off $(md5sum < $D/feedoff_100.out) | base0 first 100 $(head -100 $D/base0.out 2>/dev/null | md5sum)"
