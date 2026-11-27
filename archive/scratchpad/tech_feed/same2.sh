#!/bin/bash
# off-state byte check: luck built from the current source (no --tfeed) against luck_v22, 100 games from the first 100 entries of the
# 2048-build pool, seed 31, to a tile-sum gain of 3072, CPU path; cmp of the .out files
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; D=$S/tech_feed
cd /home/amipo/workspace/Glass-of-water/g2048
CARGO_TARGET_DIR=$S/tech_target cargo build --release --bin luck 2>&1 | grep -E '^error|Finished'; cp $S/tech_target/release/luck $S/tech_luck_cur
python3 -c "d=open('$D/pool28672.bin','rb').read(); open('$D/first100.bin','wb').write(d[:800])"
PLAYER_FLIGHT=0 PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_v22 runs/player.sh 100 31 $D/v22_100.out $D/first100.bin --pstop 3072 > $D/v22_100.txt 2>&1
PLAYER_FLIGHT=0 PLAYER_BIN=$S/tech_luck_cur runs/player.sh 100 31 $D/cur_100.out $D/first100.bin --pstop 3072 > $D/cur_100.txt 2>&1
cmp $D/v22_100.out $D/cur_100.out && echo "SAME BYTES" || echo "DIFFERENT"
