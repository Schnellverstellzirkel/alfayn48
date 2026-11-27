#!/bin/bash
# Follow phase 2 of s2oi to saturation, then run phase 3 (rate 1.5625e-5 per weight) from the average of the last 8
# saves of phase 2 (MATH.md Measurement 78: the average of 4 saves is 2.9 points above a single save at 1-ply).
# Saturation: at least MIN seconds of phase 2, and the live rate of the last 30 minutes is less than 0.10 point above
# the rate of the 30 minutes before. Usage: s2oi_auto2.sh TRAINER_PID SNAPWATCH_PID COLLECT_PID MIN_SECONDS
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_16384.bin; PID=$1; SW=$2; CO=$3; MIN=$4
while :; do
  sleep 300
  kill -0 $PID 2>/dev/null || { echo "the trainer is gone"; exit 1; }
  python3 - "$MIN" <<'PY' && break
import sys
mn = float(sys.argv[1]); rows = []
for l in open('runs/s2oi_p2.log'):
    p = l.strip().split(',')
    if len(p) >= 15 and p[0].replace('.', '').isdigit(): rows.append((float(p[0]), int(p[12]), int(p[13])))
t = rows[-1][0]
def rate(a, b):
    m = sum(r[1] for r in rows if a <= r[0] < b); d = sum(r[2] for r in rows if a <= r[0] < b)
    return 100.0 * m / max(m + d, 1)
new, old = rate(t - 1800, t), rate(t - 3600, t - 1800)
print(f"{t:.0f} s: last 30 min {new:.2f}%, the 30 min before {old:.2f}%", flush=True)
sys.exit(0 if t >= mn and new - old < 0.10 else 1)
PY
done
# stop just after a save, so the saved file is the end of phase 2
until [ $(( $(date +%s) - $(stat -c %Y weights/s2oi.bin) )) -lt 30 ]; do sleep 5; done
sleep 12
ps -o args= -p $PID | grep -q "train_gpu s2oi " && kill $PID
tail --pid=$PID -f /dev/null
ps -o args= -p $SW | grep -q "snapwatch.sh s2oi s2oi_p2" && kill $SW
# the collector copies the last save and ends when the trainer is gone
ps -o args= -p $CO | grep -q "collect.sh s2oi" && tail --pid=$CO -f /dev/null
cp weights/s2oi.bin $N/nets/s2oi_p2_end.bin
for f in weights/s2oi_t*.bin; do mv $f ${f/s2oi_t/s2oi_p2_t}; done
python3 runs/avgnets.py $N/nets/s2oi_p2_avg8.bin $N/nets/s2oi_tail_{0,1,2,3,4,5,6,7}.bin
cp $N/nets/s2oi_p2_avg8.bin weights/s2oi.bin
mv runs/collect_s2oi.log runs/collect_s2oi_p2.log
echo "phase 2 ended, phase 3 starts from the average of its last 8 saves $(date +%H:%M)"
( runs/geq.sh pool1_s2oi_p2_end $N/nets/s2oi_p2_end.bin 1 13969 --pool $P --stopwin
  runs/geq.sh pool1_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 1 13969 --pool $P --stopwin
  runs/geq.sh scratch1_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 1 16384
  runs/geq.sh pool2_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 2 13969 --pool $P --stopwin
  runs/geq.sh pool3_s2oi_p2_avg8 $N/nets/s2oi_p2_avg8.bin 3 4096 --pool $P --stopwin ) > /dev/null 2>&1 &
nohup runs/snapwatch.sh s2oi s2oi_p3 3600 7200 14400 21600 28800 43200 57600 > /dev/null 2>&1 &
runs/s2oi.sh 3 0.000015625 &
sleep 90
T=$(for p in $(pgrep -x train_gpu); do ps -o args= -p $p | grep -q "train_gpu s2oi " && echo $p; done | head -n 1)
echo "phase 3 trainer $T"
if [ -n "$T" ]; then
  nohup runs/collect.sh s2oi 8 $T > /dev/null 2>&1 &
  ( runs/tailavg2.sh s2oi s2p3a 2 $P 13969 4 4; runs/tailavg2.sh s2oi s2p3b 2 $P 13969 12 8 ) > runs/tailavg_s2p3.log 2>&1 &
fi
wait
