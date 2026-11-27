# disp.py OUT TRACE...: the record program's table dispatcher (engine_core/AIPlayer.py get_endgame_lvls, free_table_valid,
# check_table, native ReaderRuntime move_on_dic + Formation.h is_pattern) applied to every board of record traces
# (rec_empty.py format: b0 a0 b1 a1 ... b_last 0 per game, our cell order: cell 4r+c = the record's board[r][c]).
# Readers: the four tables of its README run. Without the table files the content is unknown, so a board is ELIGIBLE for a table
# when the dispatcher queries it and the lookup gets as far as a value read: some of the 8 symmetries puts the masked board in the
# pattern, some legal move keeps the pattern, and the layer is not below the free offset. The ANSWER is the first eligible table
# in the dispatcher's order (lvls1, lvls2, lvls3, each sorted as in the code). Cooldowns and the yield-to-search rules (they need
# the success rates) are not modelled, so ELIGIBLE and ANSWER are upper bounds.
import sys, numpy as np
from collections import Counter, defaultdict
LN=[[[4*r+c for c in range(4)] for r in range(4)],[[4*r+c for c in range(3,-1,-1)] for r in range(4)],
    [[4*r+c for r in range(4)] for c in range(4)],[[4*r+c for r in range(3,-1,-1)] for c in range(4)]]
def mv(c,d):
    o=[0]*16
    for l in LN[d]:
        out=[]; merged=True
        for i in l:
            e=c[i]
            if e==0: continue
            if not merged and out[-1]==e and e!=15: out[-1]=e+1; merged=True   # walls (0xF = 32768 in the record) never merge
            else: out.append(e); merged=False
        for j,i in enumerate(l): o[i]=out[j] if j<len(out) else 0
    return o
# the 8 symmetries as cell maps: image cell of cell i
def rot(i): r,c=divmod(i,4); return 4*c+(3-r)
def flip(i): r,c=divmod(i,4); return 4*r+(3-c)
SYM=[]
for f in (0,1):
    for k in range(4):
        m=list(range(16))
        if f: m=[flip(i) for i in m]
        for _ in range(k): m=[rot(i) for i in m]
        SYM.append(m)
def app(m,c): o=[0]*16; [o.__setitem__(m[i],c[i]) for i in range(16)]; return o
W=15  # a wall (32768) in the masked board
# readers: (lvl, n32k, free, pattern, target, table, fixed cells in the pattern frame (record nibbles 0,1 = our cells 15,14),
#           seed small sum -> layer offset). 4442f seed 0x00001000121f21ff: three walls, small sum 2+2+4+2+2+4+2 = 18? computed below
def seed_small(h):
    v=[(h>>(4*i))&15 for i in range(16)]; return sum(1<<x for x in v if x and x!=15)
R=[(14,3,1,'4442f',11,'4442f_2048',[15,14],seed_small(0x00001000121f21ff),0),
   (15,4,4,'free12',11,'free12_2048',[],seed_small(0x011111111111ffff),-11),
   (14,5,5,'free11',9,'free11_512',[],seed_small(0x01111111111fffff),-10),
   (16,5,5,'free11',11,'free11_2048',[],seed_small(0x01111111111fffff),-10)]
AD=defaultdict(list)
for r in R: AD[(r[0],r[1])].append(r)
for k in AD: AD[k].sort(key=lambda x:x[2],reverse=True)
def lvls(c):
    cnt=[0]*16
    for v in c: cnt[v]+=1
    L1,L2,L3=[],[],[]; large=0; cur_large=sum(cnt[9:]); ntl=1
    srt=sorted(c,reverse=True)
    def valid(r):
        if 'free' not in r[3]: return True
        return r[2]<=16 and srt[r[2]-1]==r[4]
    def route(r,lst): (lst if valid(r) else L3).append(r)
    def unfree(i):
        for j in range(i+1,14):
            if cnt[j]==0: return sum(cnt[j:])>=4
        return False
    for t in range(15,6,-1):
        if cnt[t]>1 and t!=15: break
        if cnt[t]==0: ntl=sum(cnt[t+1:])+1
        large+=cnt[t]; lvl=large+t
        if lvl<12 or (lvl==12 and t<8): continue
        if cnt[t]>0:
            if t<=12 and unfree(t):
                for r in AD.get((lvl,large),[]): route(r, L3 if ((r[2]>4 and cur_large>4) or ntl>4) else L1)
            else:
                for r in AD.get((lvl,large),[]): route(r,L1)
            if cnt[t-1]<2:
                curl=L2 if ntl<5 else L3
                for r in AD.get((lvl+1,large),[]): route(r,curl)
                if lvl>12:
                    for r in AD.get((lvl+2,large),[]):
                        if r[2]<=4: route(r,L3)
        else:
            for r in AD.get((lvl,large),[]): route(r,L3)
    L1.sort(key=lambda x:x[2],reverse=True); L2.sort(key=lambda x:16-x[1],reverse=True); L3.sort(key=lambda x:16-x[1],reverse=True)
    return [(r,1) for r in L1]+[(r,2) for r in L2]+[(r,3) for r in L3]
def masked(c,n):
    idx=sorted(range(16),key=lambda i:(-c[i],i))[:n]   # ties: lowest cell first (the record's argpartition order is unspecified)
    m=list(c); [m.__setitem__(i,W) for i in idx]; return m, sorted(idx)
def eligible(c,r):
    m,walls=masked(c,r[1])
    small=sum(1<<v for v in m if v and v!=W)
    layer=(small-r[7])//2     # (board sum + nums_adjust)/2, walls cancel
    if layer<r[8]: return None
    for si,s in enumerate(SYM):
        t=app(s,m)
        if any(t[f]!=W for f in r[6]): continue
        ok=False
        for d in range(4):
            a=mv(t,d)
            if a!=t and all(a[f]==W for f in r[6]): ok=True; break
        if ok:
            inv=[0]*16
            for i in range(16): inv[s[i]]=i
            return (si, sorted(inv[f] for f in r[6]), walls, layer)
    return None
out=open(sys.argv[1],'w'); first=open(sys.argv[1]+'.first','w')
nb=0; ans=Counter(); elig=Counter(); lvlhit=Counter()
fmt=lambda c:' / '.join(' '.join(str(1<<v if v else 0) for v in c[4*r:4*r+4]) for r in range(4))
gid=0
for tf in sys.argv[2:]:
    d=np.fromfile(tf,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for a0,e0 in zip(st,z):
        g=d[a0:e0]; G=g[0::2]; seenA=set(); seenE=set()
        cc=((G[:,None]>>(np.arange(16,dtype=np.uint64)*np.uint64(4)))&np.uint64(15)).astype(np.int64)
        big=(cc>=9).sum(1)
        for k in range(len(G)):
            nb+=1
            if big[k]<3: continue
            c=cc[k].tolist(); L=lvls(c); first_ans=None
            for r,lv in L:
                lvlhit[(r[5],lv)]+=1
                e=eligible(c,r)
                if e is None: continue
                elig[r[5]]+=1
                s=sum(1<<v for v in c if v)
                if r[5] not in seenE:
                    seenE.add(r[5]); first.write(f"eligible {gid} {r[5]} k {k} sum {s} level {lv} fixed {e[1]} walls {e[2]} layer {e[3]} | {fmt(c)}\n")
                if first_ans is None:
                    first_ans=r[5]; ans[r[5]]+=1
                    if r[5] not in seenA:
                        seenA.add(r[5]); first.write(f"answer {gid} {r[5]} k {k} sum {s} level {lv} fixed {e[1]} walls {e[2]} layer {e[3]} | {fmt(c)}\n")
            out.write(f"{gid} {k} {first_ans or '-'}\n") if first_ans else None
        gid+=1
print(gid,"games",nb,"boards")
print("first eligible table (the answer, upper bound), share of all boards:",{k:f"{v/nb:.3f}" for k,v in ans.most_common()})
print("eligible boards per table:",{k:f"{v/nb:.3f}" for k,v in elig.most_common()})
print("queried (routed) per table and level:",dict(lvlhit))
