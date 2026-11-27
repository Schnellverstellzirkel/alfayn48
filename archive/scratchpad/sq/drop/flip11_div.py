#!/usr/bin/env python3
# flip11_div.py [MASK...] (Lean 2026-11-26): first divergence of each flipped game of stack4st11nd2_own26880_1 between the
# arm replay (aG.src) and the stack4n base replay (bG.src), srclog lines "game move board after code table". At that board:
# the st11k sets of live and nd2 (and of every extra MASK) from dropstat probe, the kind of each move (W 2048 at home,
# w away, X exit, I inside), narrowed or disjoint, the moves dropped and added, the sum; then where each side made
# its next 2048 (home or away) and whether it made one.
import sys, subprocess, collections
D='/mnt/steamlibrary/g2048math/lean_flip11/'; P='/mnt/steamlibrary/g2048math/pairtest/stack4st11nd2_own26880_1/flips.txt'
T='/mnt/steamlibrary/g2048math/tgt_lean/release/dropstat'; M='/mnt/steamlibrary/g2048math/'
MASKS=[M+'blk/st11k', M+'lean_exits/st11k_nd2']+sys.argv[1:]
F={}
for l in open(P):
    w=l.split()
    if w and w[0] in ('gained','lost'): F.update({int(x): w[0] for x in w[1:]})
def src(p): return sorted((int(x[1]), int(x[2],16), int(x[3],16), int(x[4]), int(x[5])) for x in (r.split() for r in open(p)) if len(x)>=6)
def mvname(b, x):
    for d,n in enumerate('LRUD'):
        if mv(b,d)==x: return n
    return '?'
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import mv  # tech A's luck moves, NAMES = 'LRUD' as Tables
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def pat8(p):
    def rot(c): return [c[4*(3-(i%4))+i//4] for i in range(16)]
    def flip(c): return [c[4*(i//4)+3-(i%4)] for i in range(16)]
    c=cells(p); out=[]
    for k in range(8):
        q=c
        for _ in range(k%4): q=rot(q)
        if k>=4: q=flip(q)
        out.append((sum(15<<(4*i) for i in range(16) if q[i]), pack(q)))
    return out
HOME=pat8(0xbcde)
def home(b): return any(b&m==q for m,q in HOME)
def next2048(S, k):
    for m,b,x,c,u in S[k:]:
        if 11 in cells(x) and 11 not in cells(b): return 'home' if home(x) else 'away'
    return 'none'
R=[]
for g in sorted(F):
    try: A=src(f'{D}a{g}.src'); B=src(f'{D}b{g}.src')
    except FileNotFoundError: R.append((g,'missing')); continue
    k=next((i for i in range(min(len(A),len(B))) if A[i][2]!=B[i][2]), None)
    if k is None: R.append((g,'nodiv')); continue
    assert A[k][1]==B[k][1], g
    R.append((g, k, A[k][1], mvname(A[k][1],A[k][2]), mvname(B[k][1],B[k][2]), A[k][3], A[k][4], B[k][3], B[k][4], next2048(A,k), next2048(B,k)))
hexes=sorted({f'{r[2]:016x}' for r in R if len(r)>2})
out=subprocess.run([T,'probe']+MASKS+['--']+hexes, capture_output=True, text=True).stdout.splitlines()
PR={}
for l in out:
    p=l.split(' | '); h,_,s,_,*k=p[0].split(); PR[h]=(int(s), dict((x[0],x[1]) for x in k), [q.split(': ')[1] for q in p[1:]])
def mset(x, legal): return set(legal) if x=='all' else (set() if x=='-' else set(x))
C=collections.Counter(); L=[]
for r in R:
    if len(r)==2: C[('other',r[1])]+=1; L.append(f'game {r[0]} {r[1]}'); continue
    g,k,b,ma,mb,ca,ta,cb,tb,ha,hb=r; s,kind,sets=PR[f'{b:016x}']; legal=''.join(kind)
    sl,sn=mset(sets[0],legal),mset(sets[1],legal)
    rel='same' if sl==sn else ('narrowed' if sn<sl else ('disjoint' if not (sn&sl) else ('wider' if sn>sl else 'overlap')))
    drop=''.join(sorted(sl-sn)); add=''.join(sorted(sn-sl))
    dk=''.join(kind[d] for d in drop); ak=''.join(kind[d] for d in add)
    C[(rel,F[g])]+=1; C[('dropkind',dk,F[g])]+=1; C[('armnext',ha,F[g])]+=1; C[('basenext',hb,F[g])]+=1; C[('armkind',kind.get(ma,'?'),F[g])]+=1; C[('basekind',kind.get(mb,'?'),F[g])]+=1
    extra=' '.join(f'{MASKS[2+i].rsplit("/",1)[1]} {sets[2+i]}' for i in range(len(MASKS)-2))
    L.append(f'{F[g]:6} game {g} move {k} sum {s} | {rel} drop {drop or "-"}({dk}) add {add or "-"}({ak}) | arm {ma}{kind.get(ma,"?")} code {ca} t{ta} base {mb}{kind.get(mb,"?")} code {cb} t{tb} | live {sets[0]} nd2 {sets[1]} {extra} | next 2048 arm {ha} base {hb} | {b:016x}')
for kk in sorted(C, key=str): print(kk, C[kk])
print(); print('\n'.join(L))
