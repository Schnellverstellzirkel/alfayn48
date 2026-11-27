#!/bin/bash
B=/mnt/steamlibrary/g2048math/solver/target/release/depth
export OUT=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad SEGS=5,6
DUMP=8 $B 3 3 9 2 8 1 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/arm0.txt 2>&1
ARM=a $B 3 3 9 2 4,8 1 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/arm_a.txt 2>&1
ARM=b $B 3 3 9 2 4,8 1 > /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/arm_b.txt 2>&1
