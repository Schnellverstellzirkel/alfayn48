#!/bin/bash
# networks agent 2026-11-25: build minitail_net with MINI_STOPSTORED, pin it, then the G=4 stop-at-stored test
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
runs/qrun.sh net 2 3 --est 300 -- env CARGO_BUILD_JOBS=2 cargo build --release --bin minitail_net --target-dir /mnt/steamlibrary/g2048math/tgt_net > $S/pd/build_mtn5.txt 2>&1
n=$(strings /mnt/steamlibrary/g2048math/tgt_net/release/minitail_net | grep -c MINI_STOPSTORED)
[ "$n" -ge 1 ] || { echo "stopchain: the build has no MINI_STOPSTORED" > $S/pd/ls_g4_stop.txt; exit 1; }
cp /mnt/steamlibrary/g2048math/tgt_net/release/minitail_net $S/pd/minitail_net5
sed -i 's#pd/minitail_net4 #pd/minitail_net5 #' $S/pd/lsstop.sh
$S/pd/lsstop.sh
