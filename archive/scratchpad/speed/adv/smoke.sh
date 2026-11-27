#!/bin/bash
# architecture agent 2026-11-24: the advisor's plumbing on a store with hash values. Flag off against luck_v25, check mode
# against flag off (both must be the same bytes), then the store's moves played (it must run; the values are not real).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; N=${1:-64}; SEED=${2:-71}
$A/chainstore build $A/syn.cs "$A/synkeep_L{L}.bin" "$A/none_{L}.bin" --code u12 --d 8 --synth | tail -3
PLAYER_BIN=$M/bin/luck_v25 runs/player.sh $N $SEED $A/sm_v25.txt $P | tail -2
PLAYER_BIN=$A/luck_cs runs/player.sh $N $SEED $A/sm_off.txt $P | tail -2
G2048_CHAINSTORE=$A/syn.cs:1 G2048_CSCHECK=1 PLAYER_BIN=$A/luck_cs runs/player.sh $N $SEED $A/sm_chk.txt $P | tail -2
G2048_CHAINSTORE=$A/syn.cs:1 PLAYER_BIN=$A/luck_cs runs/player.sh $N $SEED $A/sm_play.txt $P | tail -2
cmp $A/sm_v25.txt $A/sm_off.txt && echo "flag off: same bytes as luck_v25"
cmp $A/sm_off.txt $A/sm_chk.txt && echo "check mode: same bytes as flag off"
grep -h "CHAINSTORE" $A/sm_chk.log $A/sm_play.log | cut -c1-400
grep -h "umask 1:" $A/sm_off.log $A/sm_chk.log $A/sm_play.log
rm -f "${A:?}/syn.cs"
