#!/bin/bash
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
T=/home/amipo/workspace/Glass-of-water/g2048/target_opt
while pgrep -f "$S/q7.sh" >/dev/null; do sleep 2; done
EV=cycles:u,instructions:u,cache-misses:u,branch-misses:u,ls_l1_d_tlb_miss.all:u,dTLB-load-misses:u
echo "### one thread: huge pages requested (hp) against not (nh), V0 and thin+1 unit (v2a), alternating"; date; free -g | head -2
for r in 1 2 3; do $S/one.sh $T/v0/release o$r.hp.v0 $EV; G2048_HUGE=0 $S/one.sh $T/v0/release o$r.nh.v0 $EV; G2048_HUGE=0 $S/one.sh $T/v2a/release o$r.nh.v2a $EV; $S/one.sh $T/v2a/release o$r.hp.v2a $EV; done
echo "### one thread: cache counters, V0"; date
$S/one.sh $T/v0/release ox1.v0 cycles:u,instructions:u,L1-dcache-loads:u,L1-dcache-load-misses:u,cache-misses:u,dTLB-load-misses:u
$S/one.sh $T/v0/release ox2.v0 ls_dmnd_fills_from_sys.local_l2:u,ls_dmnd_fills_from_sys.local_ccx:u,ls_dmnd_fills_from_sys.dram_io_near:u,ls_sw_pf_dc_fills.local_l2:u,ls_sw_pf_dc_fills.local_ccx:u,ls_sw_pf_dc_fills.dram_io_near:u
echo "### one thread: perf record, V0 with debug info"; date
cd /home/amipo/workspace/Glass-of-water/g2048
export RAYON_NUM_THREADS=1 G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
taskset -c 2 perf record -o $S/res/v0g1.perf.data -e cycles:u -F 9999 -- $T/v0g/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin > /dev/null 2> $S/res/v0g1.rec.err; tail -1 $S/res/v0g1.rec.err | cut -c1-120
taskset -c 2 perf record -o $S/res/v2ag1.perf.data -e cycles:u -F 9999 -- $T/v2ag/release/luck /mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin 8x6 64 7 3 --pool /mnt/steamlibrary/g2048math/pools/scr30720_row.bin > /dev/null 2> $S/res/v2ag1.rec.err; tail -1 $S/res/v2ag1.rec.err | cut -c1-120
date; echo "### q9 done"
