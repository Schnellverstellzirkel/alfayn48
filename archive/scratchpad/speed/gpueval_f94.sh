#!/bin/bash
# gpu_eval on the f94 network, 3-ply, from the 31744 arrival boards (the networks agent's test boards)
cd /home/amipo/workspace/Glass-of-water/g2048
M=/mnt/steamlibrary/g2048math
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10
t0=$(date +%s.%N)
flock -s /home/amipo/workspace/evolutionSimulator/target/gpu.lock target/release/gpu_eval $M/nets/j11_ema_f94.bin 11 3 3686 --pool $M/pools/f94_3ply_31744.bin --stopwin --seed 3 --tag speedtest 2>&1 | tail -6 | cut -c1-400
echo "wall $(echo "$(date +%s.%N) - $t0" | bc) s"
