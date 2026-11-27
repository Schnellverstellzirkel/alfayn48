#!/bin/bash
# techniques agent A 2026-11-23: macroxue d4 from our 16384 boards in four layouts
R=/mnt/steamlibrary/g2048math/macroxue/run; export MX_NOSAVE=1
for P in A0 A B C; do ( cd $R && MX_START=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30/lay_$P.bin ../bin/2048b.v7 -d4 -R15 -i2000 -t /mnt/steamlibrary/g2048math/tech_lay2/mx_$P.tr 71001 > /mnt/steamlibrary/g2048math/tech_lay2/mx_$P.out 2> /mnt/steamlibrary/g2048math/tech_lay2/mx_$P.err ); echo "$P done $(date +%H:%M)"; done
python3 - <<'PY'
import numpy as np
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
TH=[16384+4096,24576,28672,30720,31744,32640]
for P in ('A0','A','B','C'):
    d=np.fromfile('/mnt/steamlibrary/g2048math/tech_lay2/mx_'+P+'.tr','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; R=[]
    for a,e in zip(st,z):
        g=d[a:e]; c=((g[:,None]>>sh)&np.uint64(15)).astype(np.int64); s=np.where(c>0,1<<c,0).sum(1); won=c.max()>=15
        R.append([won or s.max()>=t for t in TH]+[won])
    R=np.array(R); w=R[:,-1]
    print(P, len(R), f"won {100*w.mean():.2f} +- {100*w.std()/np.sqrt(len(w)):.2f}", "reach", ' '.join(f"{t}:{100*R[:,i].mean():.1f}" for i,t in enumerate(TH)))
PY
