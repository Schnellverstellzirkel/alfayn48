# techniques agent A: the 848 boards where the record player's d8 move keeps our chain but differs from ours: direction in the frame of the
# chain (16384 at cell 0, 8192 at cell 1), largest merge, empty cells, and 20 boards printed
import re, collections, random
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_mx'
def ex(b): return [(b>>(4*i))&15 for i in range(16)]
ours=[l.split() for l in open(D+'/boards.txt')]
mx=[re.findall(r'[0-9a-f]{16}', l) for l in open(D+'/mxout.txt') if re.search(r'[0-9a-f]{16} [0-9a-f]{16}', l)]
def perms():
    out=[]
    for o in range(8):
        p=[]
        for i in range(16):
            r,k=divmod(i,4)
            if o&4: r,k=k,r
            if o&1: k=3-k
            if o&2: r=3-r
            p.append(r*4+k)
        out.append(p)
    return out
PS=perms()
def frame(b):
    for p in PS:
        t=[b[p[i]] for i in range(16)]
        if t[0]==14 and t[1]==13: return p
    return None
def row(r):
    t=[v for v in r if v]; o=[]; i=0; mg=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); mg=max(mg,t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o)), mg
def mv(c,d):
    n=[0]*16; mg=0
    for r in range(4):
        idx=[r*4+k for k in range(4)] if d<2 else [k*4+r for k in range(4)]
        if d in (1,3): idx=idx[::-1]
        o,m=row([c[i] for i in idx]); mg=max(mg,m)
        for i,v in zip(idx,o): n[i]=v
    return n,mg
NAME=['left (toward the 16384 side)','right (away from it)','up (toward the chain row)','down (away from the chain row)']
def show(c): return " / ".join(" ".join(f"{(1<<v) if v else 0:5d}" for v in c[4*r:4*r+4]) for r in range(4))
C=collections.Counter(); ex20=[]
for o,m in zip(ours,mx):
    if o[4]==m[1]: continue
    b=ex(int(o[3],16)); xo=ex(int(o[4],16)); xt=ex(int(m[1],16))
    if xt.index(14)!=b.index(14) or any(xt[i]!=b[i] and b[i]>=11 for i in range(16)): continue
    p=frame(b)
    if p is None: C['no frame']+=1; continue
    fb=[b[p[i]] for i in range(16)]; fo=[xo[p[i]] for i in range(16)]; ft=[xt[p[i]] for i in range(16)]
    do=[d for d in range(4) if mv(fb,d)[0]==fo]; dt=[d for d in range(4) if mv(fb,d)[0]==ft]
    if not do or not dt: C['unmatched']+=1; continue
    do,dt=do[0],dt[0]; C[('pair',NAME[do].split()[0],NAME[dt].split()[0])]+=1
    mo=mv(fb,do)[1]; mt=mv(fb,dt)[1]; C['ours merges bigger']+=mo>mt; C['theirs merges bigger']+=mt>mo
    C['ours empty']+=fo.count(0); C['theirs empty']+=ft.count(0); C['n']+=1
    # second row: is row 1 (cells 4-7) monotone after the move
    mono=lambda f: all(f[4+i]>=f[5+i] for i in range(3)) or all(f[4+i]<=f[5+i] for i in range(3))
    C['ours row 1 monotone']+=mono(fo); C['theirs row 1 monotone']+=mono(ft)
    if len(ex20)<20 and random.Random(len(ex20)*7+int(o[0])).random()<0.05: ex20.append((o[0],show(fb),NAME[do],NAME[dt]))
n=C['n']; print(n,'chain-keeping differing boards in the chain frame')
for k,v in sorted(((k,v) for k,v in C.items() if isinstance(k,tuple)), key=lambda x:-x[1]): print(f"  ours {k[1]:5s} theirs {k[2]:5s}: {v} ({100*v/n:.0f}%)")
for k in ('ours merges bigger','theirs merges bigger','ours row 1 monotone','theirs row 1 monotone'): print(f"  {k}: {100*C[k]/n:.0f}%")
print(f"  empty after: ours {C['ours empty']/n:.2f}, theirs {C['theirs empty']/n:.2f}; no frame {C['no frame']}, unmatched {C['unmatched']}")
for e in ex20: print(f"  board {e[0]}: {e[1]}\n     ours {e[2]}, theirs {e[3]}")
