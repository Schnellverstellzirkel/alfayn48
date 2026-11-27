#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
sz() { echo "[$1] $(nice -n 12 taskset -c 0 timeout 1500 target/release/blku $2 --size 2>&1 | grep -E "^G =|^--ring" | cut -c1-150 | tr '\n' ' ')"; }
B="6 /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/traces3.bin,/mnt/steamlibrary/g2048math/pools/trace_f94_3ply_16384.bin,/mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin --smin 30720 --min 10 --dup 10 --hcap 80 --u16"
sz "uni6 k7" "$B --ring 3000 8 --ringk 7"
sz "uni6 k10 two moves" "$B --ring 3000 8 --ringk 10 --ringd 2"
sz "uni6 k9 two moves" "$B --ring 3000 8 --ringk 9 --ringd 2"
sz "uni6 k10 three moves" "$B --ring 3000 8 --ringk 10 --ringd 3"
