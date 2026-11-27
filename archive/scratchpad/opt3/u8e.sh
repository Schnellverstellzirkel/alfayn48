#!/bin/bash
# data agent 2026-11-25: uni8q from 31744 (after sq8y): 1 real-play coverage of cut A (56 arrivals) on the r4 traced games without them;
# 2 closure C from 1 in 10 arrivals (557) at floor 2^-33.3 with a mask dump; 3 its decision keys in disjoint weight bands; 4 trace coverage per band
# on the games not in C. The band sums give coverage against cut size.
cd /home/amipo/workspace/Glass-of-water/g2048
NE="G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin CLOS_FIRST=/mnt/steamlibrary/g2048math/blkz/sq8y"
echo "== 1 cut A on traces"; env $NE CLOS_SKIP=100:31744 target/release/repr_tracecov /mnt/steamlibrary/g2048math/blkz/uni8q /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8m_A9999.u64,/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8m_A999.u64 /mnt/steamlibrary/g2048math/traces/r4_s300*.bin
echo "== 2 closure C"; env CLOS_FIRST=/mnt/steamlibrary/g2048math/blkz/sq8y CLOS_SAMPLE=10 CLOS_OFFSET=0 CLOS_FLOOR=33.3 RAYON_NUM_THREADS=2 CLOS_MASKDUMP=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8m_C.bin:33.3 /usr/bin/time -f "%e s %M KB" target/release/repr_closurem /mnt/steamlibrary/g2048math/blkz/uni8q /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8_entry.bin 100000 | grep -v "^  earlier"
echo "== 3 bands"; python3 -c "
import numpy as np
d=np.memmap('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8m_C.bin',dtype=np.dtype([('b','<u8'),('w','<f8'),('m','u1')]),mode='r'); xs=(26,27,28,29,30,31,32,33.3); th=[2.0**-x for x in xs]; parts=[[] for _ in th]; mass=[0.0]*len(th)
for i in range(0,len(d),20000000):
    c=np.array(d[i:i+20000000]); w=c['w']
    for j,t in enumerate(th):
        hi=np.inf if j==0 else th[j-1]; s=(w>=t)&(w<hi); parts[j].append(c['b'][s]); mass[j]+=float(w[s].sum())
tot=sum(mass); acc=0; n=0
for j in range(len(th)):
    k=np.sort(np.concatenate(parts[j])); parts[j]=None; k.tofile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8m_C_band%d.u64'%j); acc+=mass[j]; n+=len(k); print('band',j,'visit >= 2^-%s:'%xs[j],len(k),'keys; cumulative',n,'keys,',round(100*acc/tot,5),'% of the closure decision mass')"
echo "== 4 bands on traces"; env $NE CLOS_SKIP=10:31744 target/release/repr_tracecov /mnt/steamlibrary/g2048math/blkz/uni8q $(ls /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/u8m_C_band*.u64 | sort -V | paste -sd,) /mnt/steamlibrary/g2048math/traces/r4_s300*.bin | grep -E "games|key file|inside"
