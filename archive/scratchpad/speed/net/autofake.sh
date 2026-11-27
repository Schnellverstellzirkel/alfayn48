#!/bin/bash
# autofake.sh: G2048_PIPEAUTO on the CPU stand-in, 32 games of entry_28672 seed 11, against mf_base.out (same bytes required)
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live2.conf PLAYER_BIN=$N/luck_auto G2048_FAKEGPU=1
for spec in "a_pipe2:" "a_auto28:G2048_PIPEAUTO=28672:0.5" "a_auto31:G2048_PIPEAUTO=31000:0.5"; do T=${spec%%:*}; E=${spec#*:}
  env $E /usr/bin/time -f "$T ($E): %e s wall" bash runs/player.sh 32 11 $N/$T.out $M/pools/entry_28672.bin 2>&1 | grep -E "wall|panicked|failed"
  grep -h "server busy" $N/$T.log | sed 's/.*requests to the GPU/requests/' | cut -c1-300
  cmp -s $N/mf_base.out $N/$T.out && echo "$T: same bytes as mf_base" || echo "$T: DIFFERENT"; done
