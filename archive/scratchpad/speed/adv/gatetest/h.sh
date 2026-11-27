#!/bin/bash
cd /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/gatetest; RARGS="--plyempty 0:6 --gpuflight 256"
if [[ " $RARGS " == *" --gpuflight "* ]] && [ "${PLAYER_CARDGATE:-1}" != 0 ] && [ -x ./cardgate.sh ]; then
  exec 9>>/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/gatetest/lock; flock -w 7200 9; ./cardgate.sh room; ./cardgate.sh hold $$ > /dev/null 2>&1 & exec 9>&-; fi
echo "$1 luck start $(date +%S)"; ls -l /proc/self/fd 2>/dev/null | grep -c lock; sleep $2; echo "$1 luck end $(date +%S)"
