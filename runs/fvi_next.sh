#!/bin/bash
# fvi1 broke 30 s after learning began. Keep its 600 s snapshot for a look at the values, stop it, and run the same
# distillation with a 100 times lower rate and 4 times fewer parallel games (fvi2).
# Usage: fvi_next.sh PID_OF_THE_FVI1_TRAINER
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; PID=$1
until [ -f weights/fvi1_t600.bin ]; do sleep 10; done
sleep 5
ps -o args= -p $PID | grep -q "train_gpu fvi1 " && kill $PID
tail --pid=$PID -f /dev/null
target/release/vstat $N/pools/combo_w64b_16384.bin $N/combo_w64b.bin weights/fvi1_t600.bin > eval/vstat_fvi1.txt 2>&1
runs/fvi.sh fvi2 $N/combo_w64b.bin 0.000015625 2700 600,1500,2690 4096
