#!/bin/bash
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 G2048_HUGE=0
perf stat -e cycles:u,instructions:u,ls_l1_d_tlb_miss.all:u,ls_l1_d_tlb_miss.tlb_reload_4k_l2_miss:u,ls_l1_d_tlb_miss.all_l2_miss:u,cache-misses:u /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/hugebench $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin 400 150 small 2>&1 | grep -v "^$" | cut -c1-200
