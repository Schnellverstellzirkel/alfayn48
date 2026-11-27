# look.py TRACE OUT NG: Lean's 9.93 classification on the base traces (b x b x ... 0 per game): at the first board after the 31744
# arrival (1024..16384 all present) whose tiles below 1024 sum to 1024 or more, the spawn-free collapse distance (<= 16 ordered).
# Prints counts and the first 12 ordered and 12 disordered boards, and saves per game: game won d k1024 (index of that board) karr.
import sys, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/collapse.py').read().split("for name, pat in")[0])
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
d=np.fromfile(sys.argv[1],'<u8'); won=[l.startswith('1') for l in open(sys.argv[2])]
z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]; NG=int(sys.argv[3])
def s(v): return '.' if v==0 else str(1<<int(v))
def show(b): c=[(b>>(4*i))&15 for i in range(16)]; return ' / '.join(' '.join(s(c[4*r+k]) for k in range(4)) for r in range(4))
out=open(sys.argv[4],'w'); n={'o':[0,0],'d':[0,0],'pre':[0,0]}; shown={'o':0,'d':0}
for gi,(a0,e0) in enumerate(zip(st,z)):
    if gi>=NG: break
    g=d[a0:e0]; G=g[0::2]
    c=((G[:,None]>>sh)&np.uint64(15)).astype(np.int8)
    ok=np.all([(c==k).any(1) for k in range(10,15)],axis=0)&(c.max(1)<15); i0=np.flatnonzero(ok)
    if len(i0)==0: continue
    W=won[gi]; S=c[i0[0]:]
    small=np.where((S>0)&(S<10),1<<np.clip(S,0,9).astype(np.int64),0).sum(1); k=np.flatnonzero(small>=1024)
    if len(k)==0: n['pre'][W]+=1; continue
    j=int(i0[0]+k[0]); b=int(G[j]); dd=dist(b); cl='o' if dd<=16 else 'd'; n[cl][W]+=1
    out.write(f"{gi} {int(W)} {dd} {j} {int(i0[0])} {b:016x}\n")
    if shown[cl]<12: shown[cl]+=1; print(cl, 'won' if W else 'lost', dd, '|', show(b))
print({k:(v[1]+v[0], v[1]) for k,v in n.items()}, "(games, won)")
