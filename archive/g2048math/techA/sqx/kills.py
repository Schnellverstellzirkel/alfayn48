# kills.py (tech A 2026-11-27, task 2): every death of the control (ring0b: stack5 from the 50,948 entries at 32640+, seed 1127), by
# the state of the last build at the death board. Small material = tiles under 256 (the 8 large tiles 16384 ... 256 are on the board).
# Classes by the largest small tiles: which of the last carries (64, 128, the second 256) is made, and whether the two top small tiles
# are an equal pair that is not merged (apart) when the game dies. Also the feed spawns of the last 20 moves.
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import cells, pack, syms, mv
L='/mnt/steamlibrary/g2048math/lean_sq'
def games(f):
    t=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(t==0); st=np.r_[0,z[:-1]+1]; return [t[a:b] for a,b in zip(st,z)]
def tsum(b): return sum(1<<v for v in cells(b) if v)
def grid(b): c=cells(b); return ' / '.join(' '.join(f"{1<<v if v else '.'}" for v in c[4*r:4*r+4]) for r in range(4))
w0=[l.startswith('1') for l in open(f'{L}/ring0b.out')]; g0=games(f'{L}/ring0b.tr')
def adj(i,j): r1,c1=divmod(i,4); r2,c2=divmod(j,4); return abs(r1-r2)+abs(c1-c2)==1
def klass(b):
    c=cells(b); s=tsum(b); big=sorted([v for v in c if v>=8],reverse=True); small=sorted([v for v in c if 0<v<8],reverse=True)
    ssum=sum(1<<v for v in small); top=small[0] if small else 0
    # equal pairs among tiles of 64 and more (small or large), with their cells
    pairs=[]
    for e in range(6,15):
        idx=[i for i in range(16) if c[i]==e]
        if len(idx)>=2: pairs.append((e,any(adj(i,j) for i in idx for j in idx if i<j)))
    if len(big)!=8 or big!=[14,13,12,11,10,9,8,8][:8] and big!=[14,13,12,11,10,9,8]+[big[-1]]:
        pass
    lab='material short (small tiles sum under 128)' if s<32768 else 'material complete'
    if pairs:
        e,a=max(pairs); lab+=f', pair of {1<<e} on the board, '+('adjacent' if a else 'apart')
    else:
        lab+=f', no pair of 64+ (top small tile {1<<top if top else 0})'
    return lab
K=collections.Counter(); S=collections.Counter(); ex=collections.defaultdict(list)
dead=[i for i in range(len(g0)) if not w0[i]]
for i in dead:
    g=g0[i]; b=int(g[-1]) if len(g)%2==1 else int(g[-2]); k=klass(b); K[k]+=1; S[(min(max(tsum(b),32640),32820)//16)*16]+=1
    if len(ex[k])<3: ex[k].append(f'game {i} sum {tsum(b)} | {grid(b)}')
print(f'control: {len(g0)} games, {len(dead)} lost ({100*len(dead)/len(g0):.2f}%)')
print('death tile sum (bands of 16):',' '.join(f'{k}:{v}' for k,v in sorted(S.items())))
for k,v in sorted(K.items(),key=lambda x:-x[1]):
    print(f'   {k:75s} {v:5d} ({100*v/len(dead):.1f}%)')
    for e in ex[k]: print('        ',e)
import pickle; pickle.dump(dead,open('dead.pkl','wb'))
