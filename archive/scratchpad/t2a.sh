#!/bin/bash
# t2a.sh: the table for two parked tiles (st2a) on the player's own boards: directly (16384 8192 parked) and through the relabelling (16384 4096 parked).
cd /home/amipo/workspace/Glass-of-water/g2048
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mkppools.py
n1=$(( $(stat -c %s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pp_25600.bin) / 8 )); n2=$(( $(stat -c %s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pp_21504.bin) / 8 ))
for s in 31 32; do
  bash runs/player.sh $n1 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t2a_A_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pp_25600.bin | tail -1
  PLAYER_CONF=runs/player_2a.conf bash runs/player.sh $n1 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t2a_B_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pp_25600.bin | tail -1
  bash runs/player.sh $n2 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t2r_A_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pp_21504.bin | tail -1
  PLAYER_CONF=runs/player_2r.conf bash runs/player.sh $n2 $s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/t2r_B_$s.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/pp_21504.bin | grep -E "umaskrel2|games" | tail -2
done
