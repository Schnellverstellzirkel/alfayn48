#!/bin/bash
# Follow phase 1 of s3oi (rate 1.5625e-3 per weight) to saturation, then run phase 2 at RATE2 from the average of the
# 4 newest saves of phase 1. History of the same recipe on the second stage (JOURNAL, s2oi): the live rate of phase 1
# sat on the noise floor of its rate, and a rate 10 times lower raised it from 12.5% to 28.6% in 2 minutes.
# Saturation: at least MIN seconds of phase 1, and the live rate of the last 30 minutes is less than 0.10 point above
# the rate of the 30 minutes before. Usage: s3oi_auto.sh TRAINER_PID COLLECT_PID MIN_SECONDS RATE2
cd /home/amipo/workspace/Glass-of-water/g2048
N=/mnt/steamlibrary/g2048math; P=$N/pools/combo_w64b_stage3.bin; PID=$1; CO=$2; MIN=$3; RATE2=$4
while :; do
  kill -0 $PID 2>/dev/null || { echo "the trainer is gone"; exit 1; }
  python3 - "$MIN" <<'PY' && break
import sys
mn = float(sys.argv[1]); rows = []
for l in open('runs/s3oi.log'):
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
  sleep 300
done
# stop just after a save, so the saved file is the end of phase 1
until [ $(( $(date +%s) - $(stat -c %Y weights/s3oi.bin) )) -lt 30 ]; do sleep 5; done
sleep 12
ps -o args= -p $PID | grep -q "train_gpu s3oi " && kill $PID
tail --pid=$PID -f /dev/null
# the collector copies the last save and ends when the trainer is gone
ps -o args= -p $CO | grep -q "collect.sh s3oi" && tail --pid=$CO -f /dev/null
python3 runs/avgnets.py $N/nets/s3oi_p1_avg4.bin $N/nets/s3oi_tail_{0,1,2,3}.bin > /dev/null
cp $N/nets/s3oi_p1_avg4.bin weights/s3oi.bin
mv runs/s3oi.log runs/s3oi_p1.log; mv runs/collect_s3oi.log runs/collect_s3oi_p1.log
echo "phase 1 ended, phase 2 starts from the average of its last 4 saves $(date +%H:%M)"
runs/geq3.sh s3p1_end_avg4 $N/nets/s3oi_p1_avg4.bin 1 14696 --pool $P --stopwin | cut -c1-40,150-330
runs/s3.sh s3oi none none $RATE2 1000000 43200,86400 &
sleep 90
T=$(for p in $(pgrep -x train_gpu); do ps -o args= -p $p | grep -q "train_gpu s3oi " && echo $p; done | head -n 1)
echo "phase 2 trainer $T"
if [ -n "$T" ]; then
  nohup runs/collect.sh s3oi 4 $T > /dev/null 2>&1 &
  ( runs/tailavg2.sh s3oi s3p2a 3 $P 14696 4 4; runs/tailavg2.sh s3oi s3p2b 3 $P 14696 12 4; runs/tailavg2.sh s3oi s3p2c 3 $P 14696 30 4 ) > runs/tailavg_s3p2.log 2>&1 &
fi
wait
