#!/bin/bash
# data agent 2026-11-25: does a uni6x mask cut built from one set of arrivals cover other arrivals? A = arrivals 0, 100, 200, ... (57, the pilot set),
# B = arrivals 50, 150, 250, ... (57, disjoint). A dumps its decision boards with visit >= 2^-29 (its 99.99% cut) with masks; B reports the share of
# its decision visit mass whose boards A's 99.99% and 99.9% cuts hold.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; M=/mnt/steamlibrary/g2048math; cd /home/amipo/workspace/Glass-of-water/g2048
export CLOS_FIRST=$M/blkz/sq8y,$M/blkz/uni8q,$M/blkz/st11k CLOS_SAMPLE=100 CLOS_FLOOR=30 RAYON_NUM_THREADS=2
echo "== A: offset 0, mask dump at 2^-29"; CLOS_OFFSET=0 CLOS_MASKDUMP=$S/u6m_A.bin:29.0 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem $M/blkz/uni6x $S/u6_entry.bin 100000 | grep -v "^  earlier"
python3 -c "
import numpy as np
d=np.fromfile('$S/u6m_A.bin',dtype=np.dtype([('b','<u8'),('w','<f8'),('m','u1')])); print(len(d),'dumped decision boards, visit mass', d['w'].sum())
k=np.sort(d['b']); assert (np.diff(k)>0).all(); k.tofile('$S/u6m_A9999.u64')
k2=np.sort(d['b'][d['w']>=2**-26.06]); k2.tofile('$S/u6m_A999.u64'); print('cuts: 99.99%', len(k), 'keys, 99.9%', len(k2), 'keys; masks with 1, 2, 3 moves:', [int((np.unpackbits(d['m'][:,None],axis=1).sum(axis=1)==j).sum()) for j in (1,2,3)])"
echo "== B: offset 50, coverage by A's cuts"; CLOS_OFFSET=50 CLOS_HOLD=$S/u6m_A9999.u64,$S/u6m_A999.u64 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem $M/blkz/uni6x $S/u6_entry.bin 100000 | grep -v "^  earlier"
