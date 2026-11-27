#!/bin/bash
cd /mnt/steamlibrary/g2048math/macroxue/run
B=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mxt/repr_mxtuple
$B bench /mnt/steamlibrary/g2048math/traces/r4_s30001.rt2 30720 31744 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mxt/bench.txt 2>&1
$B trace tuple_moves.11b tuple_moves.10a 30720 31744 /mnt/steamlibrary/g2048math/traces/r4_s30001.rt2 /mnt/steamlibrary/g2048math/traces/r4_s30002.rt2 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mxt/tr_r4.txt 2>&1
$B trace tuple_moves.11b tuple_moves.10a 30720 31744 $(ls mx_d8_n*.rt2) > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mxt/tr_d8.txt 2>&1
$B scan tuple_moves.10a 10 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mxt/scan10.txt 2>&1
$B scan tuple_moves.11b 11 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/mxt/scan11.txt 2>&1
