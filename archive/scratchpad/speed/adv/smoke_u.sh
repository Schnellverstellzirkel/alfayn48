#!/bin/bash
# architecture agent 2026-11-24: the union advisor's smoke. A chain store with hash values on Lean's keepv7 cut (six scales, d = 1,
# bags of scales 3 to 5 from the union, hash bags elsewhere), its read checked against repr_store2ply's read (child values and the
# play read moves2), then luck from our32512: flag off against luck_v26, check mode against flag off, play mode runs.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; A=$S/adv; M=/mnt/steamlibrary/g2048math
SQ=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq
cd /home/amipo/workspace/Glass-of-water/g2048; P=$M/pools/our32512.bin; TB=${1:-0,1}; N=${2:-64}; SEED=${3:-71}
$A/chainstore build $A/u7.cs "$SQ/keepv7_L{L}.bin" "$SQ/bag_L{L}.bin" --code u12 --d 1 --synth | tail -7
$A/chainstore check $A/u7.cs "$SQ/keepv7_L{L}.bin" "$SQ/bag_L{L}.bin" --code u12 --d 1 --synth --roots 20000 | grep -E "^level|^check|^moves2|differs"
PLAYER_BIN=$M/bin/luck_v26 runs/player.sh $N $SEED $A/su_v26.txt $P | tail -1
PLAYER_BIN=$A/luck_cs3 runs/player.sh $N $SEED $A/su_off.txt $P | tail -1
G2048_CHAINSTORE=$A/u7.cs:$TB G2048_CSCHECK=1 PLAYER_BIN=$A/luck_cs3 runs/player.sh $N $SEED $A/su_chk.txt $P | tail -1
G2048_CHAINSTORE=$A/u7.cs:$TB PLAYER_BIN=$A/luck_cs3 runs/player.sh $N $SEED $A/su_play.txt $P | tail -1
cmp $A/su_v26.txt $A/su_off.txt && echo "flag off: same bytes as luck_v26"
cmp $A/su_off.txt $A/su_chk.txt && echo "check mode: same bytes as flag off"
grep -h "CHAINSTORE" $A/su_chk.log $A/su_play.log | cut -c1-420
rm -f "${A:?}/u7.cs"
