#!/bin/bash
# vb.sh MODE [REPS] [VAR=VALUE ...]: valorder_bench on the node dump with the player's table choice
export G2048_HUGE=0 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed; M=$1; R=${2:-5}; shift 2; for v in "$@"; do export "$v"; done
exec $S/crate_target/release/valorder_bench /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 $S/net/nodes.dump $R $M
