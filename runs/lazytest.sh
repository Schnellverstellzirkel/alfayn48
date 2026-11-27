#!/bin/bash
# Check of luck --lazy: the same games with all the tables loaded and with only the reachable ones. The two game files
# must be equal byte for byte. Prints the peak memory of each run.
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
POOL=${1:-$M/pools/combo_w64b_16384.bin}; G=${2:-512}; PLY=${3:-2}
/usr/bin/time -f "full: %M KiB peak, %e s" target/release/luck $M/nets/j11_ema_f94.bin 8x6 $G 7 $PLY --pool $POOL --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lazy_a.txt 2>&1 | grep -v progress
/usr/bin/time -f "lazy: %M KiB peak, %e s" target/release/luck $M/nets/j11_ema_f94.bin 8x6 $G 7 $PLY --pool $POOL --lazy --out /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lazy_b.txt 2>&1 | grep -v progress
cmp /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lazy_a.txt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lazy_b.txt && echo "the two game files are equal ($(wc -l < /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lazy_a.txt) games)"
rm -f /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lazy_a.txt /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lazy_b.txt
