#!/bin/bash
# architecture agent 2026-11-25 22:30: free12 arms on the 2,248 games of f12pair (562 roots x 4, seed 61125, luck_v35c, live conf), the
# base arm already played (f12_base.out). First the reference rows of data's two 2^-25 stores. Arms: F1 F2 (f12pol_r0, everywhere / under
# 31744), L1 B1 (FLIGHT 256: a forced store move skips the root search, so each game's T1 is not emptied and memory grows with the
# games in flight; FLIGHT never changes a byte, ct6a), (b25 L and B everywhere), L2 B2 (under 31744). Reads: each against the base, and B against L (only the move changes).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; B=$A/luck_v35c; M=/mnt/steamlibrary/g2048math; P=$A/f12_roots562x4.bin; N=2248
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_U6LOG G2048_F12 G2048_MSTORE
for v in L B; do bash $A/f12ref.sh $M/mstore/f12_b25${v}_best.cs $S/opt3/f12pol/b25_${v}_r0_ref.txt | grep "^f12ref:"; done
for arm in ${ARMS:-F1 F2 L1 B1 L2 B2}; do case $arm in F*) st=$M/mstore/f12_r0_best.cs;; L*) st=$M/mstore/f12_b25L_best.cs;; B*) st=$M/mstore/f12_b25B_best.cs;; esac
  F=$st; [ "${arm:1}" = 2 ] && F=$st:31744; [ -s $A/f12_$arm.out ] && [ "$(grep -c . $A/f12_$arm.out)" = $N ] && continue
  t0=$(date +%s); PLAYER_CONF=$A/player_f256.conf G2048_F12=$F PLAYER_BIN=$B bash runs/player.sh $N 61125 $A/f12_$arm.out $P | tail -1
  echo "f12run2: arm $arm, $N games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)); $(grep -h "G2048_F12:" $A/f12_$arm.log | tail -1 | cut -c1-200)"; done
python3 runs/luckpair.py $A/f12_base.out $A/f12_F1.out $A/f12_F2.out $A/f12_L1.out $A/f12_B1.out $A/f12_L2.out $A/f12_B2.out
python3 runs/luckpair.py $A/f12_L1.out $A/f12_B1.out; python3 runs/luckpair.py $A/f12_L2.out $A/f12_B2.out
echo "f12run2 end $(date +%H:%M)"
