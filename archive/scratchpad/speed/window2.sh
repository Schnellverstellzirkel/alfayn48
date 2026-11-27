#!/bin/bash
# benchmark window 2: huge pages against small pages for the real luck, then the GPU batch bench
cd /home/amipo/workspace/Glass-of-water/g2048; M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
export RAYON_NUM_THREADS=8
L() { tag=$1; taskset -c 0,2,4,6,8,10,12,14 /usr/bin/time -f "luck $tag: %e s wall, %U s user, %S s sys" /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/luck_ref $M/nets/j11_ema_f94.bin 8x6 1200 3 3 --pool $M/pools/f94_3ply_31744.bin --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/w2_$tag.out --lazy 2>&1 >/dev/null | grep -E "^luck (small|huge)" ; }
G2048_HUGE=0 L small; L huge; G2048_HUGE=0 L small; L huge
cmp -s /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/w2_small.out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/w2_huge.out && echo "luck: same output file with small and huge pages"
for m in small default; do if [ $m = small ]; then export G2048_HUGE=0; else unset G2048_HUGE; fi
taskset -c 0,2,4,6,8,10,12,14 perf stat -e cycles:u,instructions:u,ls_l1_d_tlb_miss.all_l2_miss:u,cache-misses:u -x, -o /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/w2_perf_$m.txt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/hugebench $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin 1200 150 $m | cut -c1-330; cut -d, -f1,3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/w2_perf_$m.txt | tail -4 | tr '\n' ' '; echo; done
unset G2048_HUGE
taskset -c 0,2,4,6,8,10,12,14 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gpubatch_bench $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin 3686 30 --check 300 2>&1 | grep -v "warning\|\^\|^ *float\|^ *$" | cut -c1-400 | tail -6
taskset -c 0,2,4,6,8,10,12,14 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/gpubatch_bench $M/nets/j11_ema_f94.bin 8x6 $M/pools/f94_3ply_31744.bin 3686 30 --cpu 2>&1 | tail -1 | cut -c1-300
