#!/bin/bash
# data agent 2026-11-25: uni8q from 31744 (its whole stage), asked after sq8y as in runs/player.conf. Real arrivals at 31744 from the r4 traces;
# A = arrivals 0, 100, 200, ... dumps its decision boards (uni8q advises, sq8y does not) with visit >= the floor, with masks; cuts at 99.99% and 99.9%
# of A's decision visit mass; B = arrivals 50, 150, ... reports the share of its decision mass those cuts hold. Need-mass cuts (value store) are printed too.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; M=/mnt/steamlibrary/g2048math; T=$M/traces; cd /home/amipo/workspace/Glass-of-water/g2048
[ -s $S/u8_entry.bin ] || python3 $S/entry.py 31744 $S/u8_entry.bin $T/r4_s300*.bin || exit 1
export CLOS_FIRST=$M/blkz/sq8y CLOS_SAMPLE=100 CLOS_FLOOR=30 RAYON_NUM_THREADS=2
echo "== A: offset 0, mask dump at the floor"; CLOS_OFFSET=0 CLOS_MASKDUMP=$S/u8m_A.bin:30 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem $M/blkz/uni8q $S/u8_entry.bin 100000
python3 -c "
import numpy as np
d=np.fromfile('$S/u8m_A.bin',dtype=np.dtype([('b','<u8'),('w','<f8'),('m','u1')])); w=d['w']; o=np.argsort(-w,kind='stable'); cs=np.cumsum(w[o]); print(len(d),'dumped decision boards, visit mass', cs[-1])
for f,tag in [(0.9999,'9999'),(0.999,'999')]:
    n=int(np.searchsorted(cs,f*cs[-1]))+1; k=np.sort(d['b'][o[:n]]); assert (np.diff(k)>0).all(); k.tofile('$S/u8m_A%s.u64'%tag); print('cut', f, ':', n, 'decision boards, lightest visit', w[o[n-1]])"
echo "== B: offset 50, coverage by A's cuts"; CLOS_OFFSET=50 CLOS_HOLD=$S/u8m_A9999.u64,$S/u8m_A999.u64 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem $M/blkz/uni8q $S/u8_entry.bin 100000
