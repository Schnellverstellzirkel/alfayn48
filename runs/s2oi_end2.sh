#!/bin/bash
# End phase 2 of s2oi by hand (the steps of s2oi_auto2.sh without the start of phase 3): stop the trainer just after a
# save, keep the end file, average the last 8 saves, queue the evaluations of the average.
# Phase 3 starts later from weights/s2oi.bin (the average), when the GPU has room for a W64 trainer.
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_16384.bin; PID=$1; SW=$2; CO=$3
until [ $(( $(date +%s) - $(stat -c %Y weights/s2oi.bin) )) -lt 30 ]; do sleep 5; done
sleep 12
ps -o args= -p $PID | grep -q "train_gpu s2oi " && kill $PID
tail --pid=$PID -f /dev/null
ps -o args= -p $SW | grep -q "snapwatch.sh s2oi s2oi_p2" && kill $SW
ps -o args= -p $CO | grep -q "collect.sh s2oi" && tail --pid=$CO -f /dev/null
cp weights/s2oi.bin $N/nets/s2oi_p2_end.bin
for f in weights/s2oi_t*.bin; do mv $f ${f/s2oi_t/s2oi_p2_t}; done
python3 runs/avgnets.py $N/nets/s2oi_p2_avg8.bin $N/nets/s2oi_tail_{0,1,2,3,4,5,6,7}.bin
cp $N/nets/s2oi_p2_avg8.bin weights/s2oi.bin
mv runs/collect_s2oi.log runs/collect_s2oi_p2.log
echo "phase 2 ended $(date +%H:%M:%S), the average of its last 8 saves is nets/s2oi_p2_avg8.bin"
( runs/geq.sh pool1_s2oi_p2_end $N/nets/s2oi_p2_end.bin 1 13969 --pool $P --stopwin
  runs/geq.sh pool1_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 1 13969 --pool $P --stopwin
  runs/geq.sh scratch1_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 1 16384
  runs/geq.sh pool2_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 2 13969 --pool $P --stopwin
  runs/geq.sh pool3_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 3 4096 --pool $P --stopwin ) > runs/s2oi_end2_evals.log 2>&1 &
