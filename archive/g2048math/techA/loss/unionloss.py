# unionloss.py KEEP BOARDS IDX: exact value lost per move from the union's kept values (tech A, 2026-11-24, for 01:20).
# KEEP: 16-byte records (u64 canonical board to move, cell i at nibble i, min over the 8 turns; f32 exact value, NaN outside the design;
# f32 reach mass). BOARDS/IDX: loss/probe32512.bin and .idx (boards to move from 32512 of lost and won base games, game << 40 |
# moves before the end << 8 | won, played afterstate). A move's value = mean over its spawn boards (2 at 0.9, 4 at 0.1 per empty cell)
# of their kept value; a 32768 on the afterstate is worth 1. A move with any spawn board missing or NaN is flagged as a fallback.
import sys, numpy as np
exec(open('/mnt/steamlibrary/g2048math/techA/loss/lfmake.py').read().split("K=int(sys.argv[2])")[0].split("import sys, struct")[1])
r=np.fromfile(sys.argv[1],dtype=np.dtype([('b','<u8'),('v','<f4'),('m','<f4')])); V=dict(zip(r['b'].tolist(),r['v'].tolist()))
print("keep records",len(r))
def syms(x):
    c=cells(x); g=[c[4*i:4*i+4] for i in range(4)]; out=[]
    for t in range(8):
        h=g
        if t&1: h=[row_[::-1] for row_ in h]
        if t&2: h=h[::-1]
        if t&4: h=[list(q) for q in zip(*h)]
        out.append(pack([v for row_ in h for v in row_]))
    return out
def canon(x): return min(syms(x))
import os
MAXMISS=float(os.environ.get('MAXMISS','0'))   # 2026-11-25: a move counts when its missing spawn mass is at most MAXMISS (the mean is over the read ones)
def val_after(z):
    c=cells(z)
    if max(c)>=15: return 1.0, True
    emp=[i for i in range(16) if c[i]==0]; tot=0.0; w=0.0; miss=0.0
    for i in emp:
        for e,p in ((1,0.9),(2,0.1)):
            v=V.get(canon(z|(e<<(4*i))))
            if v is None or v!=v: miss+=p; continue
            tot+=p*v; w+=p
    if miss/len(emp)>MAXMISS or w==0: return None, False
    return tot/w, True
B=np.fromfile(sys.argv[2],dtype='<u8'); I=np.fromfile(sys.argv[3],dtype='<u8').reshape(-1,2)
per={}; rows=[]; nfb=0; nok=0
for b,(key,x) in zip(B.tolist(),I.tolist()):
    g=key>>40; k=(key>>8)&0xFFFFFFFF; W=key&1; vals={}; fb=False
    for d in 'LRUD':
        z=mv(b,d)
        if z==b: continue
        v,ok=val_after(z)
        if not ok: fb=True; break
        vals[z]=v
    if fb or x not in vals: nfb+=1; per.setdefault((g,W),[0.0,0,0])[2]+=1; continue
    nok+=1; best=max(vals.values()); L=best-vals[x]; s=per.setdefault((g,W),[0.0,0,0]); s[0]+=L; s[1]+=1
    if L>0.005: rows.append((L,g,W,k,b,vals[x],best))   # losses under 0.005 enter only the totals
print(f"moves with every spawn board kept: {nok}; fallbacks (a spawn board missing or NaN): {nfb}")
# check by the performance difference lemma (coordinator 23:10, Kakade and Langford 2002): over all games, the summed exact losses along
# a game average to V*(arrival) minus the win rate. The probe holds all 525 lost games but only 530 of the 3,049 won games that reach
# 32512, so each class is weighted by its true count (NW_ALL, NL_ALL below) to undo the selection by outcome.
NW_ALL, NL_ALL = 3049, 530
arr={}
for b,(key,x) in zip(B.tolist(),I.tolist()):
    g=key>>40; k=(key>>8)&0xFFFFFFFF
    if g not in arr or k>arr[g][0]: arr[g]=(k,b,key&1)
num=den=0.0; nmiss=0; cls={1:[0,0],0:[0,0]}
for g,(k,b,W) in arr.items():
    v=V.get(canon(b))
    if v is None or v!=v: nmiss+=1; continue
    cls[W][0]+=1
gw={1:NW_ALL/max(cls[1][0],1), 0:NL_ALL/max(cls[0][0],1)}
sv=sw=sl=0.0; wsum=0.0
for g,(k,b,W) in arr.items():
    v=V.get(canon(b))
    if v is None or v!=v: continue
    w=gw[W]; led=per.get((g,W),[0.0,0,0])[0]; sv+=w*v; sw+=w*W; sl+=w*led; wsum+=w
print(f"lemma check over {len(arr)-nmiss} games with a kept arrival ({nmiss} arrivals not kept), weighted to the true won/lost counts: V*(arrival) {sv/wsum:.4f}, win rate {sw/wsum:.4f}, V* minus win rate {(sv-sw)/wsum:.4f}, ledger a game {sl/wsum:.4f} (equal up to fallbacks and moves past 32848)")
for W,lab in ((1,'won'),(0,'lost')):
    a=[v for (g,w),v in per.items() if w==W]; n=sum(x[1] for x in a); L=sum(x[0] for x in a)
    print(f"{lab}: {len(a)} games; exact moves {n} ({n/max(len(a),1):.1f} a game), fallbacks {sum(x[2] for x in a)/max(len(a),1):.1f} a game; value lost a game {L/max(len(a),1):.4f}, a move {L/max(n,1):.5f}")
allL=np.array([r_[0] for r_ in rows]); n_all=nok
tot=sum(v[0] for v in per.values()); ng=len(per)
print(f"pooled: {ng} games, {n_all} exact moves, value lost {tot:.3f} in all, {tot/max(ng,1):.4f} a game, {tot/max(n_all,1):.6f} a move")
for lo,hi in ((0.005,0.01),(0.01,0.03),(0.03,0.1),(0.1,1.01)):
    m=(allL>=lo)&(allL<hi); print(f"  moves losing {lo} to {hi}: {m.sum()} ({m.sum()/max(n_all,1):.5f} of moves, {m.sum()/max(ng,1):.3f} a game), their value {allL[m].sum():.3f} ({allL[m].sum()/max(tot,1e-9):.3f} of all value lost)")
rows.sort(reverse=True); print("largest exact losses:")
for L,g,W,k,b,vp,vb in rows[:40]: print(f"  game {g} {'won ' if W else 'lost'} k {k} loss {L:.4f} played {vp:.4f} best {vb:.4f} board {b:016x}")
