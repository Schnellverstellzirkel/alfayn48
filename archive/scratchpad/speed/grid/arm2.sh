#!/bin/bash
# arm2.sh TAG N SEED "STOPS" "POOL OPTIONS" ARM..: as arm.sh, and an arm is marked as taken when it starts (another driver skips it)
cd /home/amipo/workspace/Glass-of-water/g2048; TAG=$1; N=$2; SD=$3; STOPS=$4; PO=$5; shift 5
B="$(cat /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/BE22.txt) --ltab /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../td/e22_r3_f.bin $PO"
for arm in "$@"; do K=${arm%%:*}; P=${arm##*:}; O=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/${TAG}_${K}_${P}; [ -s $O/done ] && continue; mkdir -p $O; echo taken > $O/done
  bash runs/speed_split_rails.sh /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/rails_v23 $O $N $SD "$STOPS" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/../dump_v30_a4_min13.bin "$B --ahead $K --pcut $P" > $O.log 2>&1; tail -3 $O.log > $O/done
  echo "$TAG ahead $K pcut $P | $(cat $O/total.cpu) CPU s | $(grep -o 'share of the start boards[^(]*' $O.log)" >> /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/grid/$TAG.log
done
