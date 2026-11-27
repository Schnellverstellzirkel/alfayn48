#!/bin/bash
# sp/play.sh (networks agent 2026-11-23, coordinator's order: on-policy data of the 4-ply player). Importance splitting at the squeeze
# (split28672_p*.bin: first board of each r4 game at tile sum 28672, held-out s30003 left out) and backplay from our own deaths
# (back_p*.bin: boards 10, 30 and 100 moves before each loss, with a 16384). Each part is played twice (seeds 36001 and 36002: fresh spawns),
# traced, by the live player (runs/player.conf, luck_v23) as a card client of the shared f94 server. Skips finished parts. play.sh [SEEDS]: one loop per seed runs two clients at once.
cd /home/amipo/workspace/Glass-of-water/g2048
D=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sp; T=/mnt/steamlibrary/g2048math/traces
for sd in ${1:-36001 36002}; do for p in $(ls $D/split28672_p*.bin $D/back_p*.bin | sort -V); do
  b=$(basename $p .bin); o=$T/sp_${b}_s$sd; n=$(( $(stat -c %s $p) / 8 ))
  [ -s $o.out ] && [ $(wc -l < $o.out) -eq $n ] && continue
  free=$(df --output=avail -BG /mnt/steamlibrary | tail -1 | tr -dc 0-9); [ "$free" -lt 55 ] && { echo "$(date +%H:%M) stop: $free GB free"; break 2; }
  runs/qrun.sh net 2 8 --gpu 600 --gshared f94:5800 --shared f94:6 --value 55 -- env G2048_HUGE=0 bash runs/player.sh $n $sd $o.out $p --trace $o.bin --tracex > /dev/null 2>&1
  echo "$(date +%H:%M) $b s$sd: $(wc -l < $o.out 2>/dev/null) games, $(awk '{s+=$1} END {print s}' $o.out 2>/dev/null) won"
done; done
echo "sp done $(date +%H:%M)"
