#!/bin/bash
# networks agent 2026-11-25: G=4 stop at kept no-gap states only, and at gap states only
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad; L=/mnt/steamlibrary/g2048math/netpd
runs/qrun.sh net 2 3 --value 64 --est 300 -- env CARGO_BUILD_JOBS=2 cargo build --release --bin minitail_net --target-dir /mnt/steamlibrary/g2048math/tgt_net > $S/pd/build_mtn6.txt 2>&1
[ /mnt/steamlibrary/g2048math/tgt_net/release/minitail_net -nt src/bin/minitail_net.rs ] || exit 1
cp /mnt/steamlibrary/g2048math/tgt_net/release/minitail_net $S/pd/minitail_net6
P4=""; for c in 7 6 5 4; do P4="$P4 0:8,1:7,2:6,3:5,$c:4"; done
for m in kept gap; do
runs/qrun.sh net 1 1 --value 64 --est 1500 -- env RAYON_NUM_THREADS=2 MINI_GOALCELL=7 MINI_SHIFTREF=$L/row1_g3p.bin MINI_PLAY=0 MINI_GAPFB=prune MINI_MASS=0.99 MINI_SPLIT=1 MINI_PLYS=1,2,3,4 MINI_SIMG=200 MINI_SELF=1 MINI_MASS4=0.99 MINI_STOPSTORED=$m $S/pd/minitail_net6 4 4 1 $P4 > $S/pd/ls_g4_stop_$m.txt 2>&1 &
sleep 2; done; wait
