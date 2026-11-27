#!/bin/bash
# gapchk.sh (architecture agent, 2026-11-24, coordinator's order): G2048_GAPSHIFT=1 (root gap shift into st11k, st12i, st13c), N/luck_gap
# = live luck.rs (2132af09ebec) + the gap site. Live conf (TSHRINK). Base: catalog own16384 seed 2 (a81d905e0877, 5,930 games).
# 1) off: 64 games at --first 0 against the base's first 64 rows (bytes). 2) on: 64 games, the GAPSHIFT line. 3) seqarm, one look
# of 2,000 pairs, luck-adjusted, arm = live conf + G2048_GAPSHIFT=1.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_GAPSHIFT; export PLAYER_BIN=$N/luck_gap; P=$M/pools/own/own16384.bin
read -r BO BT < <(python3 runs/sched/bases.py find $P 2 2000) || { echo "no base"; exit 3; }
bash runs/player.sh 64 2 $N/gap_off.out $P > /dev/null 2>&1
cmp -s $N/gap_off.out <(sed -n 1,64p $BO) && echo "off: same bytes as the base rows (64 games)" || { echo "OFF CHECK FAILED"; exit 3; }
G2048_GAPSHIFT=1 bash runs/player.sh 64 2 $N/gap_on.out $P > /dev/null 2>&1; echo "on (64 games): $(grep -o 'G2048_GAPSHIFT=1.*' $N/gap_on.log)"
cmp -s $N/gap_off.out $N/gap_on.out && echo "on: same rows as off (no move changed)" || echo "on: rows differ from off"
echo "seqarm: $(python3 runs/seqarm.py --base $BO --games 2000 --seed 2 --pool $P --out $N/gap2k --looks 1 --env G2048_GAPSHIFT=1 | tail -2)"
for f in $N/gap2k.*.log; do echo "$(basename $f): $(grep -o 'G2048_GAPSHIFT=1.*' $f)"; done
echo "slot exit $(date +%H:%M)"
