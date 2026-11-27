# envana.py: the envelope table's moves (srclog code 6, 8 base chunks from 30720) against the masked tables' exact masks.
import collections
from g import *
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
won={}
for s in (1,2,3):
    for i,l in enumerate(open(f'/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_{s}.out')): won[f'{s}_{i}']=l.startswith('1')
C=collections.Counter(); dis=collections.defaultdict(int); envg=set(); rows=[]
for l in open('env_boards.adv'):
    p=l.split(); b=int(p[0],16); gid=p[1]; s=int(p[3]); pl=p[4]; first=p[6]; mask=p[7]
    envg.add(gid); band=f'{s//512*512}'
    if first=='none': C[(band,'no table')]+=1; continue
    t=TAB[first]
    if pl in mask: C[(band,t,'inside the mask')]+=1
    else: C[(band,t,'OUTSIDE the mask')]+=1; dis[gid]+=1; rows.append((gid,int(p[2]),s,pl,t,mask,b))
for k,v in sorted(C.items()): print('  ',k,v)
dg=set(dis); print(len(envg),'games with envelope moves;',len(dg),'with a move outside an exact mask,',sum(dis.values()),'such moves')
print('win rate: games with a disagreement %.3f (%d), envelope games without %.3f (%d)'%(sum(won[g] for g in dg)/len(dg),len(dg),sum(won[g] for g in envg-dg)/max(1,len(envg-dg)),len(envg-dg)))
open('env_dis.txt','w').write(''.join(f'{g} {m} {s} {pl} {t} {mk} {b:016x}\n' for g,m,s,pl,t,mk,b in rows))
for r in rows[:12]: print('   ',r[:6],grid(r[6]).replace('\n',' / '))
