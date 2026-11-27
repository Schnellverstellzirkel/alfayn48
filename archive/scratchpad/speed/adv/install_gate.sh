#!/bin/bash
# install_gate.sh (architecture agent 2026-11-27 10:10): installs the newcomer card gate, for the user to run (the permission system
# refused this agent's mv over runs/player.sh at 05:28). It checks that runs/player.sh is still the base the gate was written on
# (md5 7931462c), checks both new files, then moves runs/cardgate.sh.new and runs/player.sh.new into place (a running player.sh keeps
# its old file; the next chunk reads the new one). Undo: bash install_gate.sh undo (puts back the 05:30 copy of player.sh).
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; A=$S/speed/adv
cd /home/amipo/workspace/Glass-of-water/g2048 || exit 1
if [ "$1" = undo ]; then cp $A/player.sh.bak0530 runs/player.sh.old && mv runs/player.sh.old runs/player.sh && echo "gate removed: runs/player.sh is the 05:30 copy ($(md5sum < runs/player.sh | cut -c1-8))"; exit; fi
[ "$(md5sum < runs/player.sh | cut -c1-8)" = 7931462c ] || { echo "runs/player.sh changed since 05:30; the gate must be rewritten on the new file"; exit 3; }
[ -f runs/player.sh.new ] && [ -f runs/cardgate.sh.new ] || { echo "a new file is missing"; exit 3; }
bash -n runs/player.sh.new && bash -n runs/cardgate.sh.new || { echo "syntax error"; exit 3; }
[ "$(diff runs/player.sh runs/player.sh.new | grep -c '^[<>]')" = 6 ] || { echo "player.sh.new differs from player.sh by more than the gate"; exit 3; }
chmod +x runs/cardgate.sh.new runs/player.sh.new
mv runs/cardgate.sh.new runs/cardgate.sh && mv runs/player.sh.new runs/player.sh && echo "gate installed: runs/player.sh $(md5sum < runs/player.sh | cut -c1-8), runs/cardgate.sh $(md5sum < runs/cardgate.sh | cut -c1-8)"
