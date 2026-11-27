# oracle.py: read a ministrip solution and answer questions about boards. Board = list of R*C exponents (0 empty).
import numpy as np, itertools, random
class Oracle:
    def __init__(s,prefix,R,C,G,moves='LRU',p4=0.1):
        s.R,s.C,s.G,s.n,s.p4=R,C,G,R*C,p4; s.v=np.memmap(prefix+'.v',dtype=np.float32,mode='r'); s.m=np.memmap(prefix+'.m',dtype=np.uint8,mode='r')
        s.pw=[G**i for i in range(s.n)]; s.allowed=[ch in moves for ch in 'LRUD']
        s.lines=[]
        for d in range(4):
            ls=[]
            if d<2:
                for y in range(R):
                    l=[y*C+x for x in range(C)]; ls.append(l[::-1] if d==1 else l)
            else:
                for x in range(C):
                    l=[y*C+x for y in range(R)]; ls.append(l[::-1] if d==3 else l)
            s.lines.append(ls)
    def idx(s,t): return sum(int(v)*p for v,p in zip(t,s.pw))
    def val(s,t): return float(s.v[s.idx(t)])
    def move(s,t,d):
        o=[0]*s.n; won=False; merged=[]
        for l in s.lines[d]:
            k=0; last=0; can=False
            for i in l:
                v=t[i]
                if v==0: continue
                if can and last==v:
                    o[l[k-1]]=v+1; merged.append(v+1); can=False; last=0
                    if v+1==s.G: won=True
                else: o[l[k]]=v; k+=1; last=v; can=True
        return o,won,merged
    def after(s,a):
        e=[j for j in range(s.n) if a[j]==0]
        if not e: return 0.0
        tot=0.0
        for j in e:
            b=list(a); b[j]=1; tot+=(1-s.p4)*s.val(b); b[j]=2; tot+=s.p4*s.val(b)
        return tot/len(e)
    def moves(s,t):
        out={}
        for d in range(4):
            if not s.allowed[d]: continue
            a,won,mg=s.move(t,d)
            if a==list(t): continue
            out['LRUD'[d]]=(1.0 if won else s.after(a),a,won,mg)
        return out
    def fmt(s,t): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in t[r*s.C:(r+1)*s.C]) for r in range(s.R))
    def play(s,rng,pref='LURD',maxmoves=100000,start=None):
        """one game with best play (ties broken by the order pref); returns (won, list of (board, move))"""
        t=[0]*s.n if start is None else list(start)
        if start is None: t[rng.randrange(s.n)]=1 if rng.random()>s.p4 else 2
        hist=[]
        for _ in range(maxmoves):
            mv=s.moves(t)
            if not mv: return False,hist,t
            best=max(x[0] for x in mv.values()); d=[c for c in pref if c in mv and mv[c][0]>=best-1e-6][0]
            hist.append((list(t),d)); val,a,won,mg=mv[d]
            if won: return True,hist,a
            e=[j for j in range(s.n) if a[j]==0]; j=rng.choice(e); a[j]=1 if rng.random()>s.p4 else 2; t=a
        return False,hist,t
