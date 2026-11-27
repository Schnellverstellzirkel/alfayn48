#!/bin/bash
# exponent shift: the G=5 row-1 stage (row 512 256 128 64, stub 32), states with no free 2, coded one exponent lower, with exact reach
P=""; for c in 7 6 5 4; do P="$P 0:9,1:8,2:7,3:6,$c:5"; done
RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTONLY=1 MINI_DUMP=/mnt/steamlibrary/g2048math/lab_dump/row1_g5_shift.bin /usr/bin/time -v /mnt/steamlibrary/g2048math/tgt_lean/release/minitail 4 5 1 $P 2>&1 | grep -v "^\s*[A-Z].*: 0$"
python3 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/shiftcmp.py /mnt/steamlibrary/g2048math/lab_dump/row1_g4.bin /mnt/steamlibrary/g2048math/lab_dump/row1_g5_shift.bin
