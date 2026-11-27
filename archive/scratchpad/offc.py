import sys, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
tot=dict(games=0, won=0, ev=0, evg=0, evwon=0, late=0)
for f in sys.argv[1:]:
    d=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    SH=np.arange(16,dtype=np.uint64)*np.uint64(4)
    for a,b in zip(st,z):
        g=d[a:b]; c=((g[:,None]>>SH)&np.uint64(15)).astype(np.int64); ts=(np.where(c>0,2**c,0)).sum(1)
        won=c[-1].max()>=15 or c.max()>=15; tot['games']+=1; tot['won']+=won
        idx=np.flatnonzero((ts[0::2][:len(g)//2]>=28672))*2
        hit=False
        for i in idx:
            if i+1>=len(g): break
            cs=list(c[i]); s=norm(cs)
            if s is None or s[:4]!=[14,13,12,11]: continue
            tot['late']+=1
            if norm(list(c[i+1])) is None: tot['ev']+=1; hit=True
        if hit: tot['evg']+=1; tot['evwon']+=won
print(tot, 'win rate of games with such a move %.3f, others %.3f'%(tot['evwon']/max(1,tot['evg']), (tot['won']-tot['evwon'])/max(1,tot['games']-tot['evg'])))
