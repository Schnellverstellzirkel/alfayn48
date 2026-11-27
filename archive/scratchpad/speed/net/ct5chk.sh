#!/bin/bash
# ct5chk.sh (architecture agent, 2026-11-23 23:55): N/luck_ct5 (crate37) = the card walk with one count read per level (per-depth node and
# empty-cell counts kept at claim time), roots expanded one level on the client (G2048_CARDEXP, default on: the interior nodes land in T1/T2),
# and G2048_LEAFTT allowed on the flight. 1,500 games of own/split28672 seed 51, live conf, G2048_GPUCHUNK=32768 in every run (card memory
# at large flights). Bytes: the first 1,500 lines of ca_cut/base.out. Time per request against roots per request at FLIGHT 256, 1024, 4096.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$N/luck_ct5 G2048_GPUCHUNK=32768; P=$M/pools/own/split28672.bin; head -1500 $N/ca_cut/base.out > $N/ct5_ref.out
run() { local tag=$1 conf=$2; shift 2; t0=$(date +%s.%N); ( export PLAYER_CONF=$conf "$@"; /usr/bin/time -f "%M" -o $N/ct5_$tag.rss bash runs/player.sh 1500 51 $N/ct5_$tag.out $P > $N/ct5_$tag.txt 2>&1 )
  local same=DIFFERENT; cmp -s $N/ct5_$tag.out $N/ct5_ref.out && same=same
  echo "$tag ($(basename $conf) $*): $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s wall, $(wc -l < $N/ct5_$tag.out 2>/dev/null) lines, $same bytes, peak RSS $(( $(tail -1 $N/ct5_$tag.rss) / 1024 )) MB"
  grep -h "requests to the GPU" $N/ct5_$tag.log 2>/dev/null | head -1 | sed 's/.*--gpuflight: //' | cut -c1-150
  grep -ho "leaf cache:.*\|card walk:.*" $N/ct5_$tag.log 2>/dev/null | head -2 | cut -c1-260
  grep -h "panicked\|error\|failed" $N/ct5_$tag.txt $N/ct5_$tag.log 2>/dev/null | head -3 | cut -c1-300; }
C=$N/player_live7.conf
run off256 $C X=0; run ct2_256 $C G2048_CARDTREE=2; run ct2_1024 $N/player_live7_f1024.conf G2048_CARDTREE=2; run ct2_4096 $N/player_live7_f4096.conf G2048_CARDTREE=2
run off1024 $N/player_live7_f1024.conf X=0; run tth256 $C G2048_LEAFTT=22 G2048_LEAFTTHIST=1; run ct2tt1024 $N/player_live7_f1024.conf G2048_CARDTREE=2 G2048_LEAFTT=22
echo "slot exit $(date +%H:%M)"
