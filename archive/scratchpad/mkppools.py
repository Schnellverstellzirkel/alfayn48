# mkppools.py: pools of the PLAYER's own boards from its traced games ($M/pools/trace_player_20261117.bin)
import numpy as np
M='/mnt/steamlibrary/g2048math'; S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
b=np.fromfile(M+'/pools/trace_player_20261117.bin',dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1])
e=np.zeros((len(b),16),dtype=np.uint8)
for i in range(16): e[:,i]=(b>>np.uint64(4*i))&np.uint64(15)
ts=np.where(e>0,1<<e.astype(np.int64),0).sum(1); n={v:(e==v).sum(1) for v in (11,12,13,14)}
sel={'pp_25600':(n[14]==1)&(n[13]==1)&(n[12]==0)&(n[11]==0)&(ts>=25600),'pp_21504':(n[14]==1)&(n[13]==0)&(n[12]==1)&(n[11]==0)&(ts>=21504)}
for lv in (22784,26880,28928,30720,31744,32640): sel[f'pp_first_{lv}']=(ts>=lv)
for name,ok in sel.items():
    pool=[]
    for s,en in zip(st,z):
        if en<=s: continue
        w=np.where(ok[s:en])[0]
        if len(w): pool.append(b[s+w[0]])
    np.array(pool,dtype=np.uint64).tofile(f'{S}/{name}.bin'); print(name,len(pool),'boards')
