#!/bin/bash
# data agent: where the wall time of THE flight player goes outside the search: envelope start-up and frame probes.
# (a) perf of 200 games, rung 4 on the flight, pool_start.bin (block-form tables); (b) start-up: 2-game runs with and
# without the envelope table (PLAYER_DROP=env), twice each.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048
export PLAYER_CONF=runs/player_blkz.conf
/usr/bin/time -f "a user %U sys %S wall %e" perf record -F 499 -o $S/fl/perf.data -- bash runs/player.sh 200 30003 $S/fl/a.out $S/pool_start.bin 2>&1 | grep -v "^WARNING\|^$\|kallsyms\|kernel\|relocation\|vmlinux\|modules\|root" | tail -4
grep -E "gpuflight|frame tables" $S/fl/a.log | cut -c1-250
for r in 1 2; do
  /usr/bin/time -f "b env$r wall %e user %U sys %S" bash runs/player.sh 2 5 $S/fl/b_env$r.out $S/pool_start.bin 2>&1 | tail -1
  PLAYER_DROP=env /usr/bin/time -f "b noenv$r wall %e user %U sys %S" bash runs/player.sh 2 5 $S/fl/b_noenv$r.out $S/pool_start.bin 2>&1 | tail -1
done
