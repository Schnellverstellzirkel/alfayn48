# bsplit.py: the 209 class-b first divergences (div1.txt), gained against lost, by the arm's move relative to the chain wall (the wall
# of the 16384 corner that holds the next chain tile), the control's move likewise, the empty cells after, and the tile sum.
import sys, re, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
def wall(b):
    c=cells(b); i=c.index(max(c)); r,cc=divmod(i,4)
    if (r,cc) not in ((0,0),(0,3),(3,0),(3,3)): return None
    dr=1 if r==0 else -1; dc=1 if cc==0 else -1
    rows = c[r*4+cc+dc]>=c[(r+dr)*4+cc]
    # toward the wall: for a row wall at the top (r=0) that is U; for a column wall at the left (cc=0) it is L
    if rows: return {'toward':'U' if r==0 else 'D','away':'D' if r==0 else 'U','along':'LR'}
    return {'toward':'L' if cc==0 else 'R','away':'R' if cc==0 else 'L','along':'UD'}
def rel(w,m): return 'toward' if m==w['toward'] else ('away' if m==w['away'] else 'along')
C=collections.Counter(); E=collections.defaultdict(list)
for l in open('div1.txt'):
    if not l.startswith('b '): continue
    g=l.split(); gained=g[3]=='gained'
    m=re.search(r'control (\w) arm (\w)',l); pc,pa=m[1],m[2]
    bd=l.split('| ')[-1].strip(); vals=[0 if x=='.' else int(x).bit_length()-1 for x in bd.replace('/',' ').split()]
    b=sum(v<<(4*i) for i,v in enumerate(vals)); w=wall(b)
    if w is None: C[('no corner',gained)]+=1; continue
    k=(rel(w,pc)+'->'+rel(w,pa)); C[(k,gained)]+=1
    m2=re.search(r'empty after control (\d+) arm (\d+)',l); E[gained].append(int(m2[2])-int(m2[1]))
    s=int(re.search(r'sum (\d+)',l)[1]); C[('sum<23700' if s<23700 else ('sum<24000' if s<24000 else 'sum>=24000'),gained)]+=1
keys=sorted(set(k for k,_ in C))
for k in keys: print(f'{k:22s} gained {C[(k,True)]:3d} lost {C[(k,False)]:3d}')
import statistics as S
print('empty cells after, arm minus control: gained %.2f lost %.2f'%(S.mean(E[True]),S.mean(E[False])))
