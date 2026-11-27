#!/bin/bash
# mlfill2.sh UNTIL_EPOCH GROUP (architecture agent, 2026-11-23): mlfill.sh split in two --gshared clients (the first two-job test on the card).
# GROUP a: seeds 160 161, GROUP b: seeds 162 163; each plays base (player_live7.conf = live on luck_v23), fa and fb (luck_v23x) per seed,
# 1,000 games from leaf_f94_16384. The read (once, 4,000 pairs per arm, stage tables) is made by whichever group ends last.
# Card use is sampled every 10 s into mlfill2_GROUP.smi; per-run times and the luck log's GPU line give games per second.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math; END=$1; GR=$2
P16=$M/pools/leaf_f94_16384.bin; case $GR in a) SEEDS="160 161";; b) SEEDS="162 163";; *) echo "GROUP a or b"; exit 2;; esac
cd /home/amipo/workspace/Glass-of-water/g2048; unset PLAYER_BIN G2048_MAXLAM G2048_MAXLAMLO G2048_PLYSUME G2048_MAXLAMD
exec 9> $N/mlfill2_$GR.lock; flock -n 9 || { echo "another slot holds the lock"; exit 0; }
grep -q "v23x fb against luck_fill: same bytes" $N/v23xchk.log || { echo "v23x stand-in check not passed yet"; exit 0; }
echo "G2048_GPUW=${G2048_GPUW:-unset} GPUCHUNK=${G2048_GPUCHUNK:-default}"
( while sleep 10; do echo "$(date +%s) $(nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader,nounits)"; done ) >> $N/mlfill2_$GR.smi & SP=$!; trap "kill $SP" EXIT
left() { echo $(( END - $(date +%s) )); }
if [ ! -e $N/x_fbc_$GR.ok ]; then
  PLAYER_CONF=$N/player_live6_fb.conf bash runs/player.sh 6 41 $N/x_fbc_$GR.out $P16 > /dev/null 2>&1
  cmp -s $N/x_fbc_$GR.out $N/f_fb.out && { touch $N/x_fbc_$GR.ok; echo "card check: fb on luck_v23x, shared weights, = stand-in bytes ($(date +%H:%M))"; } || { echo "card check: DIFFERENT, slot stops"; exit 0; }
fi
run() { local out=$1 seed=$2 arm=$3; [ -s $out ] && return 0; [ $(left) -lt 1500 ] && return 1
  case $arm in base) export PLAYER_CONF=$N/player_live7.conf;; *) export PLAYER_CONF=$N/player_live6_$arm.conf;; esac
  local t0=$(date +%s)
  timeout $(( $(left) - 5 )) bash runs/player.sh 1000 $seed $out.part $P16 > /dev/null 2>&1 && [ $(wc -l < $out.part) -eq 1000 ] \
    && { mv $out.part $out; mv ${out%.out}.part.log ${out%.out}.log 2>/dev/null; echo "$(basename $out): $(( $(date +%s) - t0 )) s ($(date +%H:%M), from $t0)"; return 0; }
  rm -f $out.part; echo "$(basename $out): stopped at $(date +%H:%M)"; return 1; }
for s in $SEEDS; do for arm in base fa fb; do run $N/mlf_${arm}_$s.out $s $arm || { echo "slot exit $(date +%H:%M)"; exit 0; }; done; done
n=$(ls $N/mlf_{base,fa,fb}_16[0-3].out 2>/dev/null | wc -l); echo "group $GR done at $(date +%H:%M); $n of 12 files"
if [ $n -ge 12 ] && mkdir $N/mlfill.r.d 2>/dev/null; then echo "read reached at $(date +%H:%M)"
  for arm in fa fb; do a=""; b=""; for s in 160 161 162 163; do a="$a $N/mlf_base_$s.out"; b="$b $N/mlf_${arm}_$s.out"; done
    echo "== mlf: base against $arm"; python3 runs/luckfit.py $a --pair $b 2>&1 | tail -2; python3 $N/stageout.py mlf $arm; done; fi
echo "slot exit $(date +%H:%M)"
