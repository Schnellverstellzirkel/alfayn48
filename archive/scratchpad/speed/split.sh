#!/bin/bash
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
EV=cycles:u,instructions:u,ls_l1_d_tlb_miss.all_l2_miss:u,ls_dmnd_fills_from_sys.dram_io_near:u,ls_sw_pf_dc_fills.dram_io_near:u
awk '{printf "%s o9:%d o10:%d | ", $4, $14, $15}' /proc/buddyinfo; echo
for m in "$@"; do if [ $m = small ]; then export G2048_HUGE=0; else unset G2048_HUGE; fi
${PIN:-} perf stat -e $EV -x, -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/split_$m.txt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/hugebench $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin ${G:-400} 150 $m | sed 's/tables.*refused), //' | cut -c1-220
grep -v "^#" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/split_$m.txt | cut -d, -f1,3 | tr '\n' ' '; echo; done
