#!/bin/bash
# whystudy.sh UNTIL_EPOCH (architecture agent, 2026-11-21): why K=2 wins on masked-table boards. (1) a dump run of the base player
# (luck_umf5, UMFORCED, frozen conf of 16:13, G2048_UMDIFF=2: no change of play) from empty, 500 games, seed 31001, its bytes against
# upe_base_31001.out; (2) 200 differing boards spread over the tile sum; (3) paired rollouts of the base player from the afterstate of
# the full-depth move and of the K=2 move, 20 each (--pafter, the same game index and seed in both pools)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; END=$1
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_frozen.conf PLAYER_BIN=$N/luck_umf5 G2048_UMFORCED=1
left() { echo $(( END - $(date +%s) )); }
if [ ! -s $N/why_dump.out ]; then G2048_UMDIFF=2 timeout $(( $(left) - 5 )) bash runs/player.sh 500 31001 $N/why_dump.out $P/pool_start.bin > /dev/null 2>&1 || { echo "dump stopped"; rm -f $N/why_dump.out; exit 0; }
  cmp -s $N/why_dump.out $N/upe_base_31001.out && echo "dump: same bytes as upe_base_31001" || echo "dump: DIFFERENT from upe_base_31001"; fi
[ -s $N/why_pool_full.bin ] || python3 -I $N/whypick.py $N 20
for A in full k2; do [ -s $N/why_r_$A.out ] && continue; [ $(left) -lt 600 ] && { echo "rollouts $A skipped: $(left) s left"; continue; }
  timeout $(( $(left) - 5 )) /usr/bin/time -f "rollouts $A: %e s wall" bash runs/player.sh 4000 777 $N/why_r_$A.part $N/why_pool_$A.bin --pafter 2>&1 | grep -E "wall|failed|panicked" && [ $(wc -l < $N/why_r_$A.part) -eq 4000 ] && mv $N/why_r_$A.part $N/why_r_$A.out; done
[ -s $N/why_r_k2.out ] && python3 -I $N/whyfeat.py $N
