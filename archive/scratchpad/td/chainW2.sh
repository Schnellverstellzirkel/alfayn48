#!/bin/bash
cd /home/amipo/workspace/Glass-of-water/g2048
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad
until [ -s $S/td/gte_e48.log ]; do sleep 20; done
python3 - <<PY
import numpy as np
a=np.memmap('$S/td/e40r2_avg.bin',dtype='<f4',mode='r'); f=open('$S/td/e40R_raw.bin','wb'); f.write(a.tobytes()); z=np.zeros(1<<24,dtype=np.float32)
for k in range(13): z.tofile(f)
f.close()
PY
runs/qrun.sh net 1 12 --gpu 6500 -- bash $S/td/gte.sh e40R $S/td/LE40R.txt 6000000 6 $S/td/e40R_raw.bin $S/td/pool_late32m.bin --freeze 18 > $S/td/gte_e40R.log 2>&1
