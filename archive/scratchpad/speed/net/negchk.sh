#!/bin/bash
# negchk.sh (architecture agent, 2026-11-22): how often the shrink turns a live max node's value below the death value 0 (arXiv 2212.11087's
# trap), CPU path, 30 games of entry_28672 seed 41, live conf of 14:37; g1h (L 0.1 from 32512) and ungated L 0.1.
N=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/net; M=/mnt/steamlibrary/g2048math
cd /home/amipo/workspace/Glass-of-water/g2048; export PLAYER_CONF=$N/player_live5.conf PLAYER_BIN=$N/luck_negcount PLAYER_FLIGHT=0
for a in "g1h G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512" "l1 G2048_MAXLAM=0.1"; do set -- $a; T=$1; shift
  env "$@" bash runs/player.sh 30 41 $N/neg_$T.out $M/pools/entry_28672.bin 2>&1 | grep "negcount" | sed "s/^/$T: /"; done
