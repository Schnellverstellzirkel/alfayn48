#!/bin/bash
# ct6chk.sh (architecture agent, 2026-11-24 01:15): the size of the games in flight for the plain player (no card walk), N/luck_ct5.
# 1,500 games of own/split28672 seed 51 per client, live conf with FLIGHT changed, bytes against the first 1,500 lines of ca_cut/base.out.
# Part A, one client: FLIGHT 2048 and 4096 (GPUCHUNK 32768), 1024 at the default chunk, the leaf cache BITS 24 at 1024 and BITS 22 at 256,
# both without the histogram. Part B, coordinator 01:10: three clients at the same time at 256, 1024 and 2048 (total games per hour per GB).
# Memory: peak anonymous memory (Pss_Anon) summed over the luck processes of a part, sampled every 5 s.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_BIN=$N/luck_ct5; P=$M/pools/own/split28672.bin; R=$N/ct5_ref.out
anon() { local s=0; for p in $(pgrep -f "luck_ct5 .*ct6_"); do a=$(awk '/^Pss_Anon/{print $2}' /proc/$p/smaps_rollup 2>/dev/null); s=$((s + ${a:-0})); done; echo $s; }
watch() { local pk=0; while [ ! -e $N/ct6_stop ]; do a=$(anon); [ $a -gt $pk ] && pk=$a && echo $pk > $N/ct6_anon; sleep 5; done; }
one() { local tag=$1 conf=$2; shift 2; ( export PLAYER_CONF=$conf "$@"; bash runs/player.sh 1500 51 $N/ct6_$tag.out $P > $N/ct6_$tag.txt 2>&1 ); }
rep() { local tag=$1; local same=DIFFERENT; cmp -s $N/ct6_$tag.out $R && same=same; echo " $tag: $(wc -l < $N/ct6_$tag.out 2>/dev/null) lines, $same bytes"
  grep -h "requests to the GPU" $N/ct6_$tag.log 2>/dev/null | head -1 | sed 's/.*--gpuflight: //' | cut -c1-160
  grep -ho "leaf cache:.*" $N/ct6_$tag.log 2>/dev/null | head -1 | cut -c1-200
  grep -h "panicked\|error\|failed" $N/ct6_$tag.txt $N/ct6_$tag.log 2>/dev/null | head -3 | cut -c1-300; }
part() { local name=$1; shift; rm -f $N/ct6_stop $N/ct6_anon; watch & local w=$!; t0=$(date +%s.%N); "$@"; touch $N/ct6_stop; wait $w
  echo "$name: $(echo "$(date +%s.%N) - $t0" | bc | cut -c1-6) s wall, peak anonymous $(( $(cat $N/ct6_anon 2>/dev/null || echo 0) / 1024 )) MB, $(date +%H:%M)"; }
F=$N/player_live7; C=$F.conf; X=G2048_GPUCHUNK=32768
for t in "f2048 $F""_f2048.conf $X" "f4096 $F""_f4096.conf $X" "f1024d $F""_f1024.conf X=0" "tt24_1024 $F""_f1024.conf $X G2048_LEAFTT=24" "tt22_256 $C $X G2048_LEAFTT=22"; do
  set -- $t; tag=$1; part "A $tag" one "$@"; rep $tag; done
for fl in 256 1024 2048; do cf=$C; [ $fl != 256 ] && cf=${F}_f$fl.conf
  three() { one t3_${fl}_a $cf $X & local p1=$!; sleep 45; one t3_${fl}_b $cf $X & local p2=$!; sleep 45; one t3_${fl}_c $cf $X & local p3=$!; wait $p1 $p2 $p3; }
  part "B three clients FLIGHT $fl" three; for k in a b c; do rep t3_${fl}_$k; done
  free -g | sed -n 2p; done
echo "slot exit $(date +%H:%M)"
