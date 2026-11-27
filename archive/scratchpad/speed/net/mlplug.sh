#!/bin/bash
# mlplug.sh UNTIL_EPOCH GROUP (architecture agent, 2026-11-23, THEORY 9.79): the plug leaf term from 31744 at three sizes against live, as two --gshared clients.
# Live = player_live7.conf (luck_v23); arms p05, p1, p2 = G2048_LEAFPLUG=3800, 7600, 15200 points from 31744 (luck_plug; 1x = 11.5 points of P
# x 66,000 points per unit of P, the score gap between a win and a loss after 31744 on 3,872 live games). Pool p31u.bin: the 1,301 distinct
# 31744 arrival boards, 1,301 games per seed. GROUP a: seeds 180-182, b: 183-185. Fixed read once at 7,806 pairs per arm, stage tables.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; END=$1; GR=$2; P=$N/p31u.bin
case $GR in a) SEEDS="180 181 182";; b) SEEDS="183 184 185";; *) echo "GROUP a or b"; exit 2;; esac
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN G2048_MAXLAM G2048_MAXLAMLO G2048_LEAFPLUG
exec 9> $N/mlplug_$GR.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
grep -q "P 7600 stand-in against CPU path: same bytes" $N/plugchk.log || { echo "plugchk not passed yet"; exit 0; }
echo "G2048_GPUW=${G2048_GPUW:-unset}"
( while sleep 10; do echo "$(date +%s) $(nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader,nounits)"; done ) >> $N/mlplug_$GR.smi & SP=$!; trap "kill $SP" EXIT
left() { echo $(( END - $(date +%s) )); }
if [ ! -e $N/pg_card_$GR.ok ]; then
  PLAYER_CONF=$N/player_live7_p1.conf bash runs/player.sh 40 41 $N/pg_card_$GR.out $P > /dev/null 2>&1
  cmp -s $N/pg_card_$GR.out $N/pg_1x.out && { touch $N/pg_card_$GR.ok; echo "card check: P 7600 card = stand-in bytes ($(date +%H:%M))"; } || { echo "card check: DIFFERENT, slot stops"; exit 0; }
fi
run() { local out=$1 seed=$2 arm=$3; [ -s $out ] && return 0; [ $(left) -lt 900 ] && return 1
  case $arm in base) export PLAYER_CONF=$N/player_live7.conf;; *) export PLAYER_CONF=$N/player_live7_$arm.conf;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh 1301 $seed $out.part $P > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq 1301 ] \
    && { mv $out.part $out; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M))"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
for s in $SEEDS; do for arm in base p05 p1 p2; do run $N/mpl_${arm}_$s.out $s $arm || { echo "slot exit $(date +%H:%M)"; exit 0; }; done; done
n=$(ls $N/mpl_{base,p05,p1,p2}_18[0-5].out 2>/dev/null | wc -l); echo "group $GR done at $(date +%H:%M); $n of 24 files"
if [ $n -ge 24 ] && mkdir $N/mlplug.r.d 2>/dev/null; then echo "read reached at $(date +%H:%M)"
  for arm in p05 p1 p2; do a=""; b=""; for s in 180 181 182 183 184 185; do a="$a $N/mpl_base_$s.out"; b="$b $N/mpl_${arm}_$s.out"; done
    echo "== mpl: base against $arm"; python3 runs/luckfit.py $a --pair $b 2>&1 | tail -2; python3 $N/stageout.py mpl $arm; done; fi
echo "slot exit $(date +%H:%M)"
