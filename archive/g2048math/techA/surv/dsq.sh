#!/bin/bash
# techA/surv/dsq.sh SEED GAMES (techniques agent A, 2026-11-24, STRATEGY round 3 idea 4, Sokoban dead squares): in 31744 to 32255,
# with a 16384 and a 1024 on the board, a move whose afterstate holds a pocket (a tile of 64 or less walled by tiles of 1024+ or the
# wall) is replaced by the search's best clean move. dsq0: pockets only; dsq1: also walled empty cells. Read with --follow LO 31744
# against the from-empty base of luck_surv2 (the survival arm's base), through runs/seqarm.py (4 looks, O'Brien-Fleming).
# Pocket counts: --deadsq 0:0 changes no move and counts; the base count is that run over all GAMES, which must equal the base bytes.
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; G=$2; O=/mnt/steamlibrary/g2048math/techA/surv/s$1; mkdir -p $O; unset PLAYER_DROP
P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin   # 2026-11-24 00:55 (coordinator): live-key bases of the catalog, same arrivals as the pin study
read -r BO BT < <(python3 runs/sched/bases.py find $P $S $G) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_dsq; F="--follow $BT:$BO:31744"
if ! [ -e $O/dsq_off.ok ]; then bash runs/player.sh $G $S $O/dsq_off.out $P --deadsq 0:0 $F > /dev/null 2>&1
  cmp -s $O/dsq_off.out <(head -$G $BO) && touch $O/dsq_off.ok || { echo "CHECK 1 FAILED: --deadsq 0:0 does not give the base bytes"; exit 3; }
  echo "check 1 passed $(date +%H:%M): base pockets: $(grep -o 'boards in 31744.*' $O/dsq_off.log)"; fi
for arm in dsq0:31744:32256 dsq1:31744:32256:1; do n=${arm%%:*}; v=${arm#*:}
  if ! [ -e $O/$n.chk.ok ]; then bash runs/player.sh 16 $S $O/$n.chk.out $P --deadsq $v > /dev/null 2>&1
    bash runs/player.sh 16 $S $O/$n.chkf.out $P --deadsq $v $F > /dev/null 2>&1
    [ -s $O/$n.chk.out ] && cmp -s $O/$n.chk.out $O/$n.chkf.out && touch $O/$n.chk.ok || { echo "$n: CHECK 2 FAILED (full against follow)"; continue; }; fi
  python3 runs/seqarm.py --base $BO --games $G --seed $S --pool $P --out $O/$n -- --deadsq $v $F | tail -1
  for k in 0 1 2 3; do [ -f $O/$n.$k.log ] && grep -o 'boards in 31744.*' $O/$n.$k.log; done
done
