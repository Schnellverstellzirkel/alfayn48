# pathana.py: the deciding table along the 400 paths (umadv output), by tile-sum band; single-move masks; played outside the mask.
from collections import Counter, defaultdict
import sys
from g import *
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
def rows(f):
    for l in open(f):
        p=l.split()
        if len(p)<8 or p[5]!='|': continue
        yield p
for f in ('path_low.adv','path_top.adv'):
    C=Counter(); one=Counter(); out=Counter(); games=set(); slotdrop=Counter(); slotgames=set()
    for p in rows(f):
        hx,gid,dk,s,played,_,first,mask=p[:8]; s=int(s); b=int(hx,16)
        band='30720-31743' if s<31744 else '31744-32255' if s<32256 else '32256-32511' if s<32512 else 'arrival'
        if band=='arrival': continue
        t=TAB[first]; C[(band,t)]+=1
        if t!='none' and len(mask)==1: one[(band,t)]+=1
        if t!='none' and played not in mask: out[(band,t)]+=1
        L=wall(b)
        if L and cells(b)[L[3]]==11 and played!='?':
            a=mv(b,NAMES.index(played)); La=wall(a)
            if La is None or cells(a)[La[3]]!=11: slotdrop[(band,t,len(mask) if t!='none' else 0)]+=1; slotgames.add(gid)
    print('==',f)
    for k in sorted(C): print(f"   {k[0]:12s} {k[1]:6s} {C[k]:7d} boards, one allowed move {one[k]:6d}, played outside the mask {out[k]}")
    print('   moves that take the 2048 out of the wall slot (band, table, mask size):',dict(slotdrop),'games',len(slotgames))
