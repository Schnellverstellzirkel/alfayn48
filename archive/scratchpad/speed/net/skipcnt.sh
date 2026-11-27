#!/bin/bash
# skipcnt.sh (architecture agent, 2026-11-24, coordinator: does the player still search boards the mask already decides?):
# census binary N/luck_skipcnt = live luck.rs plus counters only (skc, per tile-sum band). Live conf with PLAYER_BIN.
# Run 1: 1,000 games of own/split28672 seed 51, bytes against pp_live1.out (pipechk, live binary). Run 2: 300 games of own16384 seed 52.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP; export PLAYER_BIN=$N/luck_skipcnt
t0=$(date +%s); bash runs/player.sh 1000 51 $N/sk_28672.out $M/pools/own/split28672.bin > $N/sk_28672.stdout 2>&1
s=DIFFERENT; cmp -s $N/sk_28672.out $N/pp_live1.out && s=same; echo "sk_28672: $(( $(date +%s) - t0 )) s, $s bytes as pp_live1"
t0=$(date +%s); bash runs/player.sh 300 52 $N/sk_16384.out $M/pools/own/own16384.bin > $N/sk_16384.stdout 2>&1; echo "sk_16384: $(( $(date +%s) - t0 )) s"
grep -h skipcnt $N/sk_28672.* | sed 's/^/28672 /'; grep -h skipcnt $N/sk_16384.* | sed 's/^/16384 /'
echo "slot exit $(date +%H:%M)"
