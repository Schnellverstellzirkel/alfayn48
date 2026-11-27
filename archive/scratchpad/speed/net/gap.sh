#!/bin/bash
# gap.sh UNTIL_EPOCH GROUP (architecture agent, 2026-11-23, strategy idea 4, critical extensions): --plygap 1000:8:3, a board with at most
# 3 empty cells whose best move leads the second by under 1,000 points is searched 8 plies deep. Same pools, seeds and pairing as deep.sh.
# (deep.sh header follows) plain depth late in the game in the full live player.
# Arm = --plysum LO:2^40:2 with G2048_PLYSUME=0:2: two plies more at 0 to 2 empty cells, so --plyempty 0:6,1:6,2:5 becomes 0:8,1:8,2:7
# from tile sum LO; boards with 3 or more empty cells keep 4-ply. Both arms on luck_v23x (nothing set = live bytes, v23xchk 07:30).
# GROUP a: LO 31744, the 3,686 arrival boards (f94_3ply_31744), seeds 201 202 (7,372 pairs). GROUP b: LO 28672, entry_28672
# (1,856 boards), seeds 211 to 214 (7,424 pairs). Each group reads once when its files are complete.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1; GR=$2
case $GR in a) P=$M/pools/f94_3ply_31744.bin; LO=31744; SEEDS="221 222"; G=3686;; b) P=$M/pools/entry_28672.bin; LO=28672; SEEDS="231 232 233 234"; G=1856;; *) exit 2;; esac
cd /home/amipo/workspace/Glass-of-water/g2048; unset G2048_MAXLAMD G2048_PLYSUME; export PLAYER_CONF=$N/player_live7.conf PLAYER_BIN=$N/luck_v23x
exec 9> $N/gap_$GR.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
left() { echo $(( END - $(date +%s) )); }
run() { local out=$1 seed=$2 arm=$3; [ -s $out ] && return 0; [ $(left) -lt 1800 ] && return 1; local t0=$(date +%s) ex=()
  [ $arm = d ] && ex=(--plygap 1000:8:3)
  ( timeout $(( $(left) - 5 )) bash runs/player.sh $G $seed $out.part $P "${ex[@]}" > /dev/null 2>&1 ) && [ $(wc -l < $out.part) -eq $G ] \
    && { mv $out.part $out; mv ${out%.out}.part.log ${out%.out}.log 2>/dev/null; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M)) $(grep -ho 'plygap[^|]*\|deeper search[^|]*' ${out%.out}.log | head -1)"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
for s in $SEEDS; do for arm in base d; do run $N/gp${GR}_${arm}_$s.out $s $arm || { echo "slot exit $(date +%H:%M)"; exit 0; }; done; done
a=""; b=""; for s in $SEEDS; do a="$a $N/gp${GR}_base_$s.out"; b="$b $N/gp${GR}_d_$s.out"; done
if mkdir $N/gap_$GR.r.d 2>/dev/null; then echo "== gap $GR (from $LO): base against --plygap 1000:8:3, read at $(date +%H:%M)"
  python3 runs/luckfit.py $a --pair $b 2>&1 | tail -3; fi
echo "slot exit $(date +%H:%M)"
