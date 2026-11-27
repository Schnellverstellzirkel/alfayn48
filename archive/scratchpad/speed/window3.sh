#!/bin/bash
# benchmark window 3: where the cycles go on 2 MiB pages and on 4 KiB pages (search and leaf evaluation alone)
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 RAYON_NUM_THREADS=8
EV=cycles:u,cycles:k,instructions:u,page-faults,ls_l1_d_tlb_miss.all_l2_miss:u,ls_dmnd_fills_from_sys.dram_io_near:u,ls_sw_pf_dc_fills.dram_io_near:u,ls_hw_pf_dc_fills.dram_io_near:u,l2_pf_miss_l2_l3.all:u,ls_inef_sw_pref.all:u,ls_alloc_mab_count:u,ls_pref_instr_disp.all:u
T="taskset -c 0,2,4,6,8,10,12,14"
hb() { if [ $1 = small ]; then export G2048_HUGE=0; else unset G2048_HUGE; fi
  $T perf stat -e $EV -x, -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/w3_hb_$1.txt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/hugebench $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin 1200 150 $1 | sed 's/tables.*collapse 0.0 s (0 blocks built, 0 refused), //' | cut -c1-200
  grep -v "^#" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/w3_hb_$1.txt | cut -d, -f1,3 | tr '\n' ' '; echo; }
lb() { if [ $1 = small ]; then export G2048_HUGE=0; else unset G2048_HUGE; fi
  $T /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/leafbench $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin 3686 2 | cut -c1-170; }
awk '{printf "%s o9:%d o10:%d | ", $4, $14, $15}' /proc/buddyinfo; echo
hb default; lb default; hb small; lb small; hb default
awk '{printf "%s o9:%d o10:%d | ", $4, $14, $15}' /proc/buddyinfo; echo
