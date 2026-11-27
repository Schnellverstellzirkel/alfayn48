# tail.py: how the table player and the network hold the low end of the chain just before the boundary of the 8192 squeeze
import numpy as np, collections
def cells(x): x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def turn(c,s):
    o=[0]*16
    for r in range(4):
        for q in range(4):
            r2,c2=(q,r) if s&4 else (r,q)
            if s&1: c2=3-c2
            if s&2: r2=3-r2
            o[4*r2+c2]=c[4*r+q]
    return o
def fmt(c): return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in c[4*r:4*r+4]) for r in range(4))
NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==12: return t
    return None
def links(c):
    out=[]
    for v in range(12,1,-1):
        if c.count(v)!=1 or c.count(v-1)!=1: break
        out.append((v-1, c.index(v-1) in NB[c.index(v)]))
    return out
for name,f in (('with the table','x13t_s11_trace.bin'),('network alone','x13b_s11_trace.bin')):
    b=np.fromfile(f,dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1])
    brk=collections.Counter(); lay=collections.Counter(); n=0; rowturn=collections.Counter(); pos5=collections.Counter(); pos4=collections.Counter(); tailfree=0
    for s,e in zip(st,z):
        for i in range(s,e):
            c=cells(b[i])
            if c.count(13) or c.count(14)!=1: continue
            S=sum(1<<v for v in c if v)
            if not (24544<=S<24576): continue
            t=frame(c)
            if t is None: continue
            n+=1; L=links(t); brk[sum(1 for w,tt in L if w<=8 and not tt)]+=1
            if t[4:8]==[9,8,7,6] and t.count(5)==1:
                pos5[t.index(5)]+=1
                if t.count(4)==1: pos4[(t.index(5),t.index(4))]+=1
            # the tail: the smallest chain tile, and whether a free cell touches it
            if L:
                tail=L[-1][0]; p=t.index(tail); tailfree+= any(t[j]==0 for j in NB[p])
    print(f"{name}: {n} boards in the last 16 moves before the boundary")
    print('   broken chain pairs under the 512: '+', '.join(f"{k}: {100*v/n:.1f}%" for k,v in sorted(brk.items())))
    print(f"   a free cell touches the smallest chain tile on {100*tailfree/n:.1f}% of the boards")
    tot=sum(pos5.values()); print('   second row 512 256 128 64: the 32 stands on (row, column): '+', '.join(f"({k//4},{k%4}) {100*v/tot:.0f}%" for k,v in pos5.most_common(5)))
    tot=sum(pos4.values()); print('   the 32 and the 16: '+', '.join(f"({a//4},{a%4})+({d//4},{d%4}) {100*v/tot:.0f}%" for (a,d),v in pos4.most_common(5)))
