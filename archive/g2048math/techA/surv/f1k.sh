#!/bin/bash
# techA/surv/f1k.sh SEED GAMES (the free-1024 arms, Lean 9.91; same frame as dsq.sh)
# dsq.sh header kept for the checks: techA/surv/dsq.sh SEED GAMES (techniques agent A, 2026-11-24, STRATEGY round 3 idea 4, Sokoban dead squares): in 31744 to 32255,
# with a 16384 and a 1024 on the board, a move whose afterstate holds a pocket (a tile of 64 or less walled by tiles of 1024+ or the
# wall) is replaced by the search's best clean move. dsq0: pockets only; dsq1: also walled empty cells. Read with --follow LO 31744
# against the from-empty base of luck_surv2 (the survival arm's base), through runs/seqarm.py (4 looks, O'Brien-Fleming).
# Pocket counts: --free1024 0:0 changes no move and counts; the base count is that run over all GAMES, which must equal the base bytes.
cd /home/amipo/workspace/Glass-of-water/g2048
S=$1; G=$2; O=/mnt/steamlibrary/g2048math/techA/surv/s$1; mkdir -p $O; unset PLAYER_DROP
P=/mnt/steamlibrary/g2048math/pools/own/split28672.bin   # 2026-11-24 00:55 (coordinator): live-key bases of the catalog, same arrivals as the pin study
read -r BO BT < <(python3 runs/sched/bases.py find $P $S $G) || { echo "no base"; exit 3; }
export PLAYER_BIN=/mnt/steamlibrary/g2048math/techA/luck_f1k; F="--follow $BT:$BO:31744"
if ! [ -e $O/f1k_off.ok ]; then bash runs/player.sh 500 $S $O/f1k_off.out $P --free1024 0:0 $F > /dev/null 2>&1
  cmp -s $O/f1k_off.out <(head -500 $BO) && touch $O/f1k_off.ok || { echo "CHECK 1 FAILED: --free1024 0:0 does not give the base bytes"; exit 3; }
  echo "check 1 passed $(date +%H:%M): flags-off bytes equal"; fi
for arm in f1k0:31744:32768:0 f1k2k:31744:32768:2000; do n=${arm%%:*}; v=${arm#*:}
  if ! [ -e $O/$n.chk.ok ]; then bash runs/player.sh 16 $S $O/$n.chk.out $P --free1024 $v > /dev/null 2>&1
    bash runs/player.sh 16 $S $O/$n.chkf.out $P --free1024 $v $F > /dev/null 2>&1
    [ -s $O/$n.chk.out ] && cmp -s $O/$n.chk.out $O/$n.chkf.out && touch $O/$n.chk.ok || { echo "$n: CHECK 2 FAILED (full against follow)"; continue; }; fi
  python3 runs/seqarm.py --base $BO --games $G --seed $S --pool $P --out $O/$n -- --free1024 $v $F | tail -1
  for k in 0 1 2 3; do [ -f $O/$n.$k.log ] && grep -o 'free1024.*' $O/$n.$k.log; done
done
