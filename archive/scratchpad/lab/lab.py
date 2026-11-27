# lab.py: the confined build laboratory. Walls (large tiles that never move) leave a region of free cells; the task is to
# build the tile 2^G in the region from the random new tiles. Everything under 2^G is free: the value is the true optimum.
# Usage as a module: solve(walls, G, probes, ot=64, cores='0', tag) -> dict board -> (value, [L,R,U,D]) on the board as given
import numpy as np, subprocess, os, sys
D=os.path.dirname(os.path.abspath(__file__)); BLKU='/home/amipo/workspace/Glass-of-water/g2048/target/release/blku'
def pack(c): return sum(int(v)<<(4*i) for i,v in enumerate(c))
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else ('#' if v>=13 else v)) for v in c[4*r:4*r+4]) for r in range(4))
def parse(s):
    # '# # # # / # # . . / ...' with numbers as exponents, '.' empty, '#' wall (walls get 14, 13, ... in reading order)
    t=s.replace('/',' ').split(); assert len(t)==16; c=[]
    for i,x in enumerate(t):
        if x=='#': c.append(14 if (i//4+i%4)%2==0 else 13)
        elif x=='.': c.append(0)
        else: c.append(int(x))
    return c
def line(l):
    t=[v for v in l if v]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(len(l)-len(o))
def move(c,d):
    o=[0]*16
    for k in range(4):
        idx=[4*k+j for j in range(4)] if d<2 else [4*j+k for j in range(4)]
        if d in (1,3): idx=idx[::-1]
        for i,v in zip(idx,line([c[i] for i in idx])): o[i]=v
    return o
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def solve(walls,G,probes,ot=64,cores='0',tag='x',extra=(),env=None,maskout=None):
    """walls: 16 cells, wall cells hold their exponent (above G), others 0. probes: list of 16-cell boards."""
    ws=sum(1<<v for v in walls if v); free=[i for i in range(16) if walls[i]==0]
    pool=[]
    for i in free:
        b=list(walls); b[i]=1; pool.append(pack(b))
    pf=f'{D}/{tag}_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf)
    qf=f'{D}/{tag}_probe.bin'; np.array([pack(p) for p in probes],dtype=np.uint64).tofile(qf); of=f'{D}/{tag}_vals.txt'
    if os.path.exists(of): os.remove(of)
    cmd=['nice','-n','10','taskset','-c',cores,BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of]+list(extra)
    if maskout: cmd+=['--maskout',maskout]
    e=dict(os.environ); e['RAYON_NUM_THREADS']=str(len(cores.split(','))) if ',' in cores else ('1' if '-' not in cores else str(int(cores.split('-')[1])-int(cores.split('-')[0])+1))
    if env: e.update(env)
    r=subprocess.run(cmd,capture_output=True,text=True,env=e)
    out={}
    if not os.path.exists(of): print(r.stdout[-800:],r.stderr[-800:]); return out
    for l in open(of):
        p=l.split(); k=int(p[0],16); v=float(p[1]); m=[float(x) for x in p[2:6]]; sy=int(p[6]); c=cells(k); ct=turn(c,sy)
        # move values are given on the turned board: map them back to the directions of the board as given
        mv=[-1.0]*4
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            for d2 in range(4):
                if m[d2]>=0 and turn(a,sy)==move(ct,d2): mv[d]=m[d2]
        out[k]=(v,mv)
    st=[l for l in r.stdout.split('\n') if l.startswith('G =') or 'solved' in l]
    out['_info']=' | '.join(st)
    return out
def starts(walls):
    free=[i for i in range(16) if walls[i]==0]; P=[]
    for i in free:
        for t in (1,2):
            b=list(walls); b[i]=t; P.append((b,0.9 if t==1 else 0.1))
    return P
def start_value(walls,G,**kw):
    P=starts(walls); r=solve(walls,G,[p for p,_ in P],**kw)
    v=sum(w*r[pack(p)][0] for p,w in P if pack(p) in r)/sum(w for p,w in P if pack(p) in r)
    return v,r
if __name__=='__main__':
    # spare cell law: walls fill in reading order
    for G in (6,7):
        for n in range(G,G+5):
            w=16-n; walls=[(14 if (i//4+i%4)%2==0 else 13) if i<w else 0 for i in range(16)]
            v,r=start_value(walls,G,tag=f'law{G}_{n}')
            print(f"build the {1<<G} in {n} cells ({n-G} spare): optimal success {v:.5f}   failure {1-v:.2e}   [{r['_info'][:90]}]",flush=True)
