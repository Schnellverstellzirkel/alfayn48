#!/bin/bash
# architecture agent 2026-11-25: f12pair.sh STORE POOL SEED: the free12 paired play test (the coordinator's order). luck_v35c under the live
# conf on every board of POOL (data's 562 free12 roots, 4 times: 2,248 games), one seed, three arms on the same games: base (no store),
# F1 (G2048_F12=STORE: free12 decides wherever the store holds the board), F2 (STORE:31744: free12 only under 31744, uni8q keeps its
# band). First a byte check: luck_v35c with the flag off gives luck_v26's out on 64 games from empty, seed 81.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; B=$A/luck_v35c
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_DROP G2048_U6LOG G2048_F12 G2048_MSTORE; ST=$1; P=$2; SD=$3; N=$(( $(stat -c %s $P) / 8 ))
if [ -z "${ARMS:-}" ]; then PLAYER_BIN=$B bash runs/player.sh 64 81 $A/k35_off.out "" | tail -1
  cmp $A/k_live_v26.out $A/k35_off.out && echo "f12pair: luck_v35c flag off, same out as luck_v26" || { echo "f12pair: BYTE CHECK FAILED"; exit 4; }; fi
for arm in ${ARMS:-base F1 F2}; do F=""; [ $arm = F1 ] && F=$ST; [ $arm = F2 ] && F=$ST:31744
  t0=$(date +%s); G2048_F12=$F PLAYER_BIN=$B bash runs/player.sh $N $SD $A/f12_$arm.out $P | tail -1
  echo "f12pair: arm $arm, $N games in $(( $(date +%s) - t0 )) s ($(date +%H:%M)); $(grep -h "G2048_F12" $A/f12_$arm.log | tail -1 | cut -c1-200)"; done
python3 runs/luckpair.py $A/f12_base.out $A/f12_F1.out $A/f12_F2.out
echo "f12pair end $(date +%H:%M)"
