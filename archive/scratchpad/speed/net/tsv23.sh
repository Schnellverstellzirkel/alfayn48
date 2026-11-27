#!/bin/bash
# tsv23.sh (architecture agent, 2026-11-24): the live conf with G2048_TSHRINK=1 on the live binary luck_v23, 1,000 games of
# split28672 seed 51, against pp_live1.out (pipechk, live conf before TSHRINK). Wall and peak RSS.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN PLAYER_DROP
t0=$(date +%s); /usr/bin/time -f "%M" -o $N/tv.rss bash runs/player.sh 1000 51 $N/tv.out $M/pools/own/split28672.bin > /dev/null 2>&1; e=$?
s=DIFFERENT; cmp -s $N/tv.out $N/pp_live1.out && s=same; echo "v23 + TSHRINK: exit $e, wall $(( $(date +%s) - t0 )) s, $s bytes as pp_live1, peak RSS $(( $(tail -1 $N/tv.rss) / 1024 )) MB; $(grep -o 'game tables[^;]*' $N/tv.log)"
echo "slot exit $(date +%H:%M)"
