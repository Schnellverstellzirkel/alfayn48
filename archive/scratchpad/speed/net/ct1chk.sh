#!/bin/bash
# ct1chk.sh (architecture agent, 2026-11-23, idea 1 steps 3b and 4, speed idea 2 of round 3): N/luck_ct4 (crate36). Modes, each 100 games of
# entry_28672 seed 7, card client, live conf: off | G2048_CARDTREE=2 (walk in card kernels) | G2048_LEAFTT=22 (leaf cache across requests)
# | the same with G2048_LEAFTTHIST=1 (hits by request distance, inserts per request) | both | G2048_CARDTREE=1 (walk on the server thread), then N/luck_pool (shared tree, rayon pool of cores() threads) and the same with G2048_POOLK=256, then off again (the order effect). Peak RSS per run. Every mode must give lvchk's bytes (b4d82e9809).
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_ct4
run() { local tag=$1; shift; t0=$(date +%s.%N); ( export "$@"; /usr/bin/time -f "%M" -o $N/ct3_$tag.rss bash runs/player.sh 100 7 $N/ct3_$tag.out $M/pools/entry_28672.bin > $N/ct3_$tag.txt 2>&1 )
  echo "$tag ($*): $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s wall, $(wc -l < $N/ct3_$tag.out 2>/dev/null) lines, md5 $(md5sum < $N/ct3_$tag.out | cut -c1-10), peak RSS $(( $(tail -1 $N/ct3_$tag.rss) / 1024 )) MB"
  grep -ho "requests to the GPU.*" $N/ct3_$tag.log 2>/dev/null | head -1 | cut -c1-140; grep -ho "leaf cache:.*" $N/ct3_$tag.log 2>/dev/null | head -1 | cut -c1-200
  grep -h "panicked\|error\|failed" $N/ct3_$tag.txt $N/ct3_$tag.log 2>/dev/null | head -3 | cut -c1-300; }
run off X=0; run ct2 G2048_CARDTREE=2; run tt G2048_LEAFTT=22; run tth G2048_LEAFTT=22 G2048_LEAFTTHIST=1; run ct2tt G2048_CARDTREE=2 G2048_LEAFTT=22; run ct1 G2048_CARDTREE=1; run pool PLAYER_BIN=$N/luck_pool; run pool256 PLAYER_BIN=$N/luck_pool G2048_POOLK=256; run off2 X=0
