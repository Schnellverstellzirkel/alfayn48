#!/bin/bash
# armx.sh TAG RAILS N SEED "STOPS" "POOL OPTIONS" "NAME=RAILS OPTIONS" ..: the reading in stages of named arms (any options), same seed and start boards;
# an arm is done when its total.cpu exists and is not a mark of postponement
cd /home/amipo/workspace/Glass-of-water/g2048; TAG=$1; R=$2; N=$3; SD=$4; STOPS=$5; PO=$6; shift 6
B="$(cat /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE22.txt) --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e22_r3_f.bin $PO"
for arm in "$@"; do NAME=${arm%%=*}; OPT=${arm#*=}; O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/${TAG}_$NAME; [ -s $O/total.cpu ] && ! grep -q postponed $O/total.cpu && continue; mkdir -p $O
  bash runs/speed_split_rails.sh $R $O $N $SD "$STOPS" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../dump_v30_a4_min13.bin "$B $OPT" > $O.log 2>&1; tail -3 $O.log > $O/done
  echo "$TAG $NAME ($OPT) | $(cat $O/total.cpu) CPU s | $(grep -o 'share of the start boards[^(]*' $O.log) | $(grep -h '^sched' $O/stage*.err | awk '{m += $3; n += $(NF-8)} END {if (m + n) printf "%.0f%% of the moves in the middle", 100 * m / (m + n)}')" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/$TAG.log
done
