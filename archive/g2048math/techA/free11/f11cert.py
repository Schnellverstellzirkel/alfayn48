# f11cert.py (tech A 2026-11-26): the free11 misalignment boards (rep_boards.txt) and the tailguard fire boards (tg_own2 logs) against
# data's late free11 policy iteration (f11pi, iteration I). Each board's masked key (cells of 2048 and up set to 15, the least of the 8
# turns, as devmap.py) is looked up in the gain dumps SB (exact leaf, strict stops) and, when present, A (layout leaf). Per board: in the
# closure with reach, the live move (mask p), the best other move (mask a), and the gap qa - ql under each leaf. A deviation = the same
# alternative beats the live move by more than 0.01 under both leaves (devmap's rule). Read-only on data's files, chunked memmap.
import numpy as np, sys, glob, os, collections
F='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f11pi'; I=sys.argv[1] if len(sys.argv)>1 else '4'
W='/mnt/steamlibrary/g2048math/techA/free11'
sys.path.insert(0,W); sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from snake import feeder
dt=np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4'),('w','<f4')])
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def line(v):
    t=[x for x in v if x]; out=[]; j=0
    while j<len(t):
        if j+1<len(t) and t[j]==t[j+1]: out.append(t[j]+1); j+=2
        else: out.append(t[j]); j+=1
    return out+[0]*(4-len(out))
def mv(b,d):
    c=cells(b); n=[0]*16
    for r in range(4):
        idxs=[4*r+j for j in range(4)] if d in 'LR' else [4*j+r for j in range(4)]
        if d in 'RD': idxs=idxs[::-1]
        for p,v in zip(idxs,line([c[p] for p in idxs])): n[p]=v
    return pack(n)
def syms(c):
    g=[[c[4*r+q] for q in range(4)] for r in range(4)]; out=[]
    for _ in range(4):
        g=[list(x) for x in zip(*g[::-1])]; out.append(g); out.append([row[::-1] for row in g])
    return [pack([v for row in h for v in row]) for h in out]
def key(b): return min(syms([15 if v>=11 else v for v in cells(b)]))
def dirs(b,m):
    lg=[d for d in 'LRUD' if mv(b,d)!=b]; dk=sorted(set(key(mv(b,d)) for d in lg))
    return ''.join(d for d in lg if (m>>dk.index(key(mv(b,d))))&1)
def tsum(b): return sum(1<<v for v in cells(b) if v)
# boards: (board, group, played move or '', the move sets that matter)
B=[]
for l in open(f'{W}/rep_boards.txt'):
    p=l.split(); B.append((int(p[0],16),'misaligned, '+('lost' if p[5]=='L' else 'won'),p[4],p[6] if p[6]!='-' else ''))
N='LRUD'
for lg in sorted(glob.glob(f'{W}/tg_own2/s2_*.log')):
    for l in open(lg):
        if l.startswith('tailguard '): p=l.split(); B.append((int(p[3],16),'tailguard fire','',N[int(p[4])]))
keys=np.array(sorted({key(b) for b,_,_,_ in B}),dtype=np.uint64)
def scan(name):
    path=f'{F}/it{I}{name}_gain.bin'
    if not os.path.exists(path) or os.path.getsize(path)!=os.path.getsize(f'{F}/it{I}SB_gain.bin'): return None   # absent or still being written
    m=np.memmap(path,dtype=dt,mode='r'); found={}; ch=4_000_000
    for s in range(0,len(m),ch):
        x=np.array(m[s:s+ch]); h=np.isin(x['k'],keys)
        for r in x[h]: found[int(r['k'])]=r
    return found
SB=scan('SB'); A=scan('A'); print(f'iteration {I}: {len(B)} boards, {len(keys)} distinct keys; found in SB {len(SB)}, in A {"(not yet)" if A is None else len(A)}')
T=collections.defaultdict(collections.Counter); ex=collections.defaultdict(list); QL=collections.defaultdict(list); RG=collections.defaultdict(dict)
for b,grp,pl,ms in B:
    t=T[grp]; t['boards']+=1; k=key(b); r=SB.get(k)
    if tsum(b)>=30208: t['sum 30208 and up']+=1
    if r is None or r['w']<=0: continue
    t['in the closure with reach']+=1
    if (r['f']&1)!=1: continue
    t['live-move state']+=1; live=dirs(b,int(r['p'])); alt=dirs(b,int(r['a'])) if r['a'] else ''
    gE=float(r['qa']-r['ql']); ra=A.get(k) if A is not None else None
    gA=float(ra['qa']-ra['ql']) if ra is not None else None; sameA=ra is not None and ra['a']==r['a']
    dev=r['a']!=0 and gE>0.01 and (A is None or (sameA and gA>0.01))
    if pl and pl in live: t['played move = PI live move']+=1
    QL[grp].append(float(r['ql']))
    if dev:
        t['deviation']+=1; RG[grp][k]=float(r['w'])*min(gE,gA if gA is not None else gE)
        if ms and any(d in ms for d in alt): t['deviation: better move in the set (repair / guard)']+=1
        if ms and any(d in ms for d in live): t['deviation: live move in the set (repair / guard)']+=1
        if len(ex[grp])<6: ex[grp].append(f'{b:016x} sum {tsum(b)} live {live} better {alt} gapE {gE:.4f} gapA {gA if gA is None else round(gA,4)} reach {float(r["w"]):.2e} set {ms or "-"}')
    elif ms and r['a']!=0 and gE>0.0 and any(d in ms for d in alt): t['set move is best other, gap 0 to 0.01']+=1
for g in sorted(T):
    print('==',g); [print(f'   {k}: {v}') for k,v in T[g].items()]
    print(f'   mean live-move value ql {np.mean(QL[g]):.4f} over {len(QL[g])} boards; deviations on {len(RG[g])} distinct keys, reach x gap {100*sum(RG[g].values()):.4f} points')
    for e in ex[g]: print('     ',e)
