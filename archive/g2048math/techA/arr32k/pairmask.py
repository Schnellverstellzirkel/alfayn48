# pairmask.py: the open-pair test with the tables' own exact masks along the whole 400 paths (30720 to the arrival, umadv output).
# A table's mask holds every move within eps (2e-4) of the best in its frame. On each full or near-full board (0 or 1 empty cell):
#   tie case: a move in the mask, other than the played one, keeps more merging pairs open on its afterstate (same exact frame value
#             to eps); out case: a legal move outside the mask keeps more pairs (its frame value is lower than the best by more than eps).
import sys
from collections import Counter, defaultdict
from g import *
from pairana_lib import pairs, spawn_min_pairs
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
for f in ('path_low.adv','path_top.adv'):
    tie=defaultdict(list); out=Counter(); nb=Counter(); g_tie=set(); per=Counter()
    for l in open(f):
        p=l.split()
        if len(p)<8 or p[5]!='|': continue
        hx,gid,dk,s,played,_,first,mask=p[:8]; s=int(s); b=int(hx,16)
        if s>=32512 or played=='?' or cells(b).count(0)>1: continue
        band='30720-31743' if s<31744 else '31744-32511'; t=TAB[first]; nb[(band,t)]+=1
        d=NAMES.index(played); pp=pairs(mv(b,d))
        for j in legal(b):
            if j==d: continue
            pj=pairs(mv(b,j))
            if pj<=pp: continue
            if t!='none' and NAMES[j] in mask:
                tie[(band,t)].append((gid,int(dk),s,played,pp,NAMES[j],pj,mask,b)); g_tie.add(gid); per[gid]+=1
            else: out[(band,t)]+=1
    print('==',f)
    for k in sorted(nb): print(f"   {k[0]} {k[1]:6s}: {nb[k]} full or near-full boards, tie cases {len(tie[k])}, more pairs only outside the mask {out[k]}")
    print('   games with a tie case:',len(g_tie))
    for k in sorted(tie):
        for c in tie[k][:6]: print(f"     {c[0]} {c[1]} at {c[2]}: played {c[3]} pairs {c[4]}, {c[5]} in the mask {c[7]} pairs {c[6]} | {grid(c[8])}")
