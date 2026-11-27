#!/bin/bash
# V of x19x_ema on the pooled exit afterstates, with f94's table rule env (networks' map recipe)
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/pb
env G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 /mnt/steamlibrary/g2048math/tgt_net/release/netv /mnt/steamlibrary/g2048math/nets/x19x_ema.bin 8x6 $S/pool_y.u64 $S/pool_v.f32
