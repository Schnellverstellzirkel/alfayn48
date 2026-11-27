#!/bin/bash
# Follow phase 2 of s2oi to saturation, then run phase 3 (rate 1.5625e-5 per weight).
# Saturation: at least MIN seconds of phase 2, and the live rate of the last 30 minutes is less than 0.10 point above
# the rate of the 30 minutes before. Usage: s2oi_auto.sh TRAINER_PID SNAPWATCH_PID MIN_SECONDS
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_16384.bin; PID=$1; SW=$2; MIN=$3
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
cp weights/s2oi.bin $N/nets/s2oi_p2_end.bin
for f in weights/s2oi_t*.bin; do mv $f ${f/s2oi_t/s2oi_p2_t}; done
echo "phase 2 ended, phase 3 starts $(date +%H:%M)"
( for ply in 1 2; do runs/geq.sh pool${ply}_s2oi_p2_end $N/nets/s2oi_p2_end.bin $ply 13969 --pool $P --stopwin; done
  runs/geq.sh pool3_s2oi_p2_end $N/nets/s2oi_p2_end.bin 3 4096 --pool $P --stopwin ) > /dev/null 2>&1 &
nohup runs/snapwatch.sh s2oi s2oi_p3 3600 7200 14400 21600 28800 43200 57600 > /dev/null 2>&1 &
exec runs/s2oi.sh 3 0.000015625
