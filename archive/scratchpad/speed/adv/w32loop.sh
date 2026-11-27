#!/bin/bash
# architecture agent 2026-11-27 (data's frontier loop): for I = 1, 2, ...: wait for w32pi/poolF{I}.ready (F1 is ready already), run w32b.sh F{I}
# (blpi5.sh on the CPU path, value 62, blistF{I}_NNN.txt and .miss, then blistF{I}.done). w32pi/STOP ends the loop; so do 6 hours without a new
# .ready file, a batch that fails (no done marker), or 80 passes.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv; D=$S/opt3/w32pi
for I in $(seq 1 80); do
  w=0; until [ -f $D/poolF$I.ready ] || { [ $I = 1 ] && [ -s $D/poolF1_000.bin ]; }; do
    [ -f $D/STOP ] && { echo "w32loop: STOP before F$I ($(date +%H:%M))"; exit 0; }
    sleep 10; w=$((w + 1)); [ $w -gt 2160 ] && { echo "w32loop: no poolF$I.ready after 6 h, end ($(date +%H:%M))"; exit 1; }; done
  [ -f $D/STOP ] && { echo "w32loop: STOP before F$I ($(date +%H:%M))"; exit 0; }
  bash $A/w32b.sh F$I; [ -f $D/blistF$I.done ] || { echo "w32loop: F$I has no done marker, end ($(date +%H:%M))"; exit 3; }
done; echo "w32loop: 80 passes, end ($(date +%H:%M))"
