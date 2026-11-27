#!/bin/bash
# dropin1.sh UNTIL_EPOCH (architecture agent, 2026-11-22): byte and memory check of the drop-in (luck_dropin1 = live tree of 01:12 +
# G2048_PIPEAUTO, G2048_TSHRINK/G2048_TMEM, G2048_NETDROP, a memory line), live player (copy of runs/player.conf of 01:14), 500 games
# from empty, seed 30001, against p4s_30001.out: the drop-in with no setting, with NETDROP + PIPEAUTO, and with those + TMEM=64 (TSHRINK always on)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; END=$1
P=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live3.conf PLAYER_BIN=$N/luck_dropin1
left() { echo $(( END - $(date +%s) )); }
for spec in "d_none:" "d_np:G2048_NETDROP=1 G2048_PIPEAUTO=28672:0.5" "d_npt:G2048_NETDROP=1 G2048_PIPEAUTO=28672:0.5 G2048_TMEM=64"; do T=${spec%%:*}; E=${spec#*:}
  [ $(left) -lt 720 ] && { echo "$T skipped: $(left) s left"; continue; }
  env $E timeout $(( $(left) - 5 )) /usr/bin/time -f "$T ($E): %e s wall, %U s user, %M kB max resident" bash runs/player.sh 500 30001 $N/$T.out $P/pool_start.bin 2>&1 | grep -E "wall|panicked|failed"
  grep -h "luck | memory\|server busy" $N/$T.log | sed 's/.*the server busy/server busy/' | cut -c1-330
  [ -s $N/$T.out ] || { echo "$T: no output"; continue; }; cmp -s $P/p4s_30001.out $N/$T.out && echo "$T: same bytes as p4s_30001" || echo "$T: DIFFERENT from p4s_30001"; done
