#!/bin/bash
# data agent 2026-11-23: bounded RTDP alone (no exact solve), 120 s a board, on near-win and 31744 arrival boards
cd /home/amipo/workspace/Glass-of-water/g2048
export SOLVE_NOEXACT=1 SOLVE_SECS=120
for f in btb_over32766 btb_sum32740 btb_sum32700; do echo "== $f"; stdbuf -oL /usr/bin/time -f "%e s %M KB" target/release/repr_solve certify /mnt/steamlibrary/g2048math/pools/$f.bin 4 1500 100000000; done
echo "== f94_3ply_31744"; stdbuf -oL /usr/bin/time -f "%e s %M KB" target/release/repr_solve certify /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin 4 50 100000000
