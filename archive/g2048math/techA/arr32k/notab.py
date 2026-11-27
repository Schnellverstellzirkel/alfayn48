# notab.py: the no-table full or near-full boards (0 or 1 empty cell) on the 400 paths (30720 to the arrival): why no table, who played.
import numpy as np, collections
from g import *
from arr_sym import canon
def arrg(b,G): return sum(((b>>(4*i))&15)<<(4*i) for i in range(16) if ((b>>(4*i))&15)>=G)
def cn(x): return int(canon(np.array([x],dtype=np.uint64))[0])
def half(b,G): return sum(1<<v for v in cells(b) if 0<v<G)//2
A6=set(int(x) for x in canon(np.fromfile('/mnt/steamlibrary/g2048math/blk/uni6x/arr.bin','<u8')))
A8=set(int(x) for x in canon(np.fromfile('/mnt/steamlibrary/g2048math/blk/uni8q/arr.bin','<u8')))
AK=set(int(x) for x in canon(np.fromfile('/mnt/steamlibrary/g2048math/blk/st11k/arr.bin','<u8')))
# srclog codes of the base games (seed_game, move) -> code
code={}
import glob
for f in glob.glob('src/s*_*.src'):
    s=f.split('/')[-1].split('_')[0][1:]
    for l in open(f):
        p=l.split(); code[(f'{s}_{p[0]}',int(p[1]))]=p[4]
for fn in ('path_low.adv','path_top.adv'):
    C=collections.Counter(); boards=[]
    for l in open(fn):
        p=l.split()
        if len(p)<8 or p[5]!='|' or p[6]!='none': continue
        b=int(p[0],16); s=int(p[3])
        if s>=32512 or p[4]=='?' or cells(b).count(0)>1: continue
        band='30720-31743' if s<31744 else '31744-32511'
        why=[]
        why.append('8q-list' if cn(arrg(b,8)) in A8 else '8q-OFF')
        why.append('8q-cap ok' if half(b,8)<=160 else '8q-CAP')
        why.append('6x-list' if cn(arrg(b,6)) in A6 else '6x-OFF')
        why.append('6x-cap ok' if half(b,6)<=80 else '6x-CAP')
        C[(band,' '.join(why))]+=1
        gid=p[1]; s0,g0=gid.split('_')
        # move index: path line has k-k0 in p[2]; srclog by board instead
        boards.append((gid,b,s,p[4]))
    print('==',fn,len(boards),'no-table full boards')
    for k,v in sorted(C.items()): print('  ',k[0],k[1],v)
    open(fn.replace('.adv','_notab.txt'),'w').write(''.join(f'{g} {b:016x} {s} {m}\n' for g,b,s,m in boards))
