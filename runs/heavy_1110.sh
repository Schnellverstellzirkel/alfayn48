#!/bin/bash
# heavy jobs, one at a time (30 GB machine): 5-ply with table leaves, then the G = 9 safe solve, then the rung 6 score table
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock nice -n 5 target/release/sqsearch $M/combo_w64b.bin 8x6 $M/sq_top14.bin 14 500 2000000 5 ac --gpu > eval/sqsearch_top14_5ply.txt 2> eval/sqsearch_top14_5ply.err
echo "5ply done $(date)" >> eval/heavy_1110.log
nice -n 10 target/release/sq3l_vals 9 prob safe probe eval/sqentry_top14_1ply.hex probeout eval/sq3l_probe_safe9.txt policy $M/sq3_safe9.pol values $M/sq3_safe9.val 2>> eval/sq3l_vals.err >> eval/sq3l_safe.txt
echo "safe9 done $(date)" >> eval/heavy_1110.log
nice -n 10 target/release/sq3s 8 edcb 10 8 $M/combo_w64b.bin 8x6 policy $M/sq3s_edcb_10_8.pol > eval/sq3s_edcb_10_8.txt 2> eval/sq3s_edcb_10_8.err
echo "sq3s done $(date)" >> eval/heavy_1110.log
