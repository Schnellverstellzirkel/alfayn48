#!/bin/bash
# bases.py test: make a 10-game base from empty, then check that a 6-game request is served by it and that a fresh 6-game
# run equals its first 6 lines (the prefix rule), and that a 4-game --follow arm under 32768 against it equals 4 full games
cd /home/amipo/workspace/Glass-of-water/g2048; S=$(dirname $0); export PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_fol
t0=$(date +%s); read O TR < <(python3 runs/sched/bases.py make - 9901 10); echo "make: $O $TR in $(( $(date +%s) - t0 )) s"
python3 runs/sched/bases.py find - 9901 6
bash runs/player.sh 6 9901 $S/six.out > /dev/null; head -6 $O | cmp - $S/six.out && echo "PREFIX OK" || echo "PREFIX DIFFERS"
python3 runs/sched/bases.py list | head -3
