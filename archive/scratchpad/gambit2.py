# gambit.py VALS: boards of the network's games where the exact table's best move displaces a large tile (1024 or more)
# and beats every quiet move by 0.01 or more: what the board looks like and what the move does
import numpy as np, sys, collections
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
src=open(S+'/techfit.py').read()
exec(src.split("X={9:[],8:[],7:[]}")[0].replace("step=int(sys.argv[2]) if len(sys.argv)>2 else 5","step=1"))
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return s
    return None
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
seen=set(); found=[]; nstd=0
for l in open(sys.argv[1]):
    p=l.split(); k=int(p[0],16); v=float(p[1]); m=[float(x) for x in p[2:6]]; sy=int(p[6])
    c0=cells(k); fr=frame(c0)
    if fr is None: continue
    cc=turn(c0,fr)
    if cc[0:4]!=[14,13,12,11] or cc[4]!=10 or k in seen: continue
    seen.add(k); nstd+=1; ct=turn(c0,sy); rung=building(cc)
    quiet=[]; loud=[]
    for d in range(4):
        if m[d]<0: continue
        a=move(ct,d); disp=any(x>=10 and ct.count(x)==1 and a.count(x)==1 and a.index(x)!=ct.index(x) for x in range(10,15))
        (loud if disp else quiet).append((m[d],d))
    if not loud: continue
    bl=max(loud); bq=max(quiet) if quiet else (0.0,-1)
    if bl[0]-bq[0]<0.01: continue
    ts=sum(1<<x for x in cc if x)
    if ts>=32764 or rung<6: continue
    inv=[q for q in range(8) if turn(ct,q)==c0][0]; after=turn(turn(move(ct,bl[1]),inv),fr)
    nm=[d for d in range(4) if move(cc,d)==after]; moved=tuple(sorted(x for x in range(10,15) if cc.count(x)==1 and after.count(x)==1 and cc.index(x)!=after.index(x)))
    found.append((bl[0]-bq[0],v,rung,cc,after,'LRUD'[nm[0]] if nm else '?',len(quiet),bq[0],moved,ts))
print(nstd,'distinct boards in the standard arrangement;',len(found),'where a move that displaces a large tile beats every quiet move by 0.01 or more')
by=collections.Counter((1<<f[2],f[5],f[8]) for f in found); print('by tile being built and direction:',sorted(by.items()))
print('quiet moves available on those boards:',collections.Counter(f[6] for f in found))
print('empty cells on those boards:',collections.Counter(f[3].count(0) for f in found))
found.sort(key=lambda x:-x[0])
import random; random.seed(2)
import itertools
sel=[]
for kk,grp in itertools.groupby(sorted(found,key=lambda f:(f[2],f[5],f[8])),key=lambda f:(f[2],f[5],f[8])):
    grp=list(grp); sel+=random.sample(grp,min(4,len(grp)))
for g,v,rung,cc,after,d,nq,bqv,moved,ts in sel:
    print(f"gains {g:.3f} (value {v:.3f}, best quiet move {bqv:.3f}, {nq} quiet moves), building the {1<<rung}, direction {d}, moved {moved}, tile sum {ts}"); print('    ',fmt(cc)); print('  -> ',fmt(after))
