#!/bin/bash
# data agent 2026-11-23: play-time solve sizing (repr_solve): exact solve and BRTDP on near-win boards, then reach on arrival boards
cd /home/amipo/workspace/Glass-of-water/g2048
for f in btb_over32766 btb_sum32740 btb_sum32700; do echo "== $f"; stdbuf -oL target/release/repr_solve certify /mnt/steamlibrary/g2048math/pools/$f.bin 6 1000 3000000; done
echo "== reach f94_3ply_31744"; stdbuf -oL target/release/repr_solve reach /mnt/steamlibrary/g2048math/pools/f94_3ply_31744.bin 200 3000000
