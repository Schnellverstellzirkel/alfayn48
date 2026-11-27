#!/bin/bash
# data agent 2026-11-25: E1: real-play coverage against cut size. Closure A (the 57) at floor 2^-33 dumps every decision board; keys split into
# disjoint weight bands [2^-29,inf), [2^-30,2^-29), ... [2^-33,2^-32); trace coverage per band on the r4 games without the 57.
cd /home/amipo/workspace/Glass-of-water/g2048
env CLOS_FIRST=/mnt/steamlibrary/g2048math/blkz/sq8y,/mnt/steamlibrary/g2048math/blkz/uni8q,/mnt/steamlibrary/g2048math/blkz/st11k CLOS_SAMPLE=100 CLOS_OFFSET=0 CLOS_FLOOR=33 RAYON_NUM_THREADS=2 CLOS_MASKDUMP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33.bin:33 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem /mnt/steamlibrary/g2048math/blkz/uni6x /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6_entry.bin 100000 | grep -v "^  earlier"
python3 -c "
import numpy as np
d=np.memmap('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33.bin',dtype=np.dtype([('b','<u8'),('w','<f8'),('m','u1')]),mode='r'); th=[2.0**-x for x in (29,30,31,32,33)]; parts=[[] for _ in th]
for i in range(0,len(d),20000000):
    c=np.array(d[i:i+20000000]); w=c['w']
    for j,t in enumerate(th):
        hi=np.inf if j==0 else th[j-1]; parts[j].append(c['b'][(w>=t)&(w<hi)])
for j in range(len(th)):
    k=np.sort(np.concatenate(parts[j])); parts[j]=None; k.tofile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33_band%d.u64'%j); print('band',j,len(k),'keys')"
env G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin CLOS_FIRST=/mnt/steamlibrary/g2048math/blkz/sq8y,/mnt/steamlibrary/g2048math/blkz/uni8q,/mnt/steamlibrary/g2048math/blkz/st11k CLOS_SKIP=100:30720 target/release/repr_tracecov /mnt/steamlibrary/g2048math/blkz/uni6x /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33_band0.u64,/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33_band1.u64,/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33_band2.u64,/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33_band3.u64,/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u6m_A33_band4.u64 /mnt/steamlibrary/g2048math/traces/r4_s300*.bin | grep -E "games|key file"
