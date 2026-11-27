#!/bin/bash
# same-bytes check of luck_v20 against luck_v10 on the whole player (32 games, arrival boards, flight); re-pin player.conf on success
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; M=/mnt/steamlibrary/g2048math; P=$M/pools/f94_3ply_31744.bin
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env PLAYER_BIN=$M/bin/luck_v10 bash runs/player.sh 32 5 $S/rp_v10.out $P > $S/rp_v10_q.txt 2>&1
runs/qrun.sh net 2 10 --gpu 6800 --shared f94:6 -- env PLAYER_BIN=$M/bin/luck_v20 bash runs/player.sh 32 5 $S/rp_v20.out $P > $S/rp_v20_q.txt 2>&1
if [ -s $S/rp_v10.out ] && cmp -s $S/rp_v10.out $S/rp_v20.out; then
  python3 - <<'PY'
import os
p = "runs/player.conf"; s = open(p).read()
assert "BIN=$M/bin/luck_v10" in s
s = s.replace("BIN=$M/bin/luck_v10", "# 2026-11-20: re-pinned from luck_v10 to luck_v20 (flight v20) after a 32-game same-bytes check of the whole player\nBIN=$M/bin/luck_v20")
open(p + ".tmp", "w").write(s); os.replace(p + ".tmp", p)
PY
  echo "- Networks agent $(date +%H:%M): player.conf re-pinned to bin/luck_v20 (flight v20): the whole player gives the same bytes as luck_v10 on 32 games from the 31744 boards (seed 5, flight)." >> JOURNAL.md
else
  echo "- Networks agent $(date +%H:%M): luck_v20 is NOT the same bytes as luck_v10 on 32 whole-player games; player.conf stays on luck_v10." >> JOURNAL.md
fi
