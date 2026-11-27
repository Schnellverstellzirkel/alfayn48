# sqdiv2.py (tech A 2026-11-27, task 3): after the first divergence, does either arm ever stand on an arrangement outside sq8y's list?
# Per differing game: the arm (sqX) visits a new arrangement (in sqX's list, not sq8y's) or an 'out' one (in neither), the control (sq8y)
# visits one outside its list; net 32768 by class. Also the same visits in the games that do not differ.
import numpy as np, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
from f11lib import cells, pack, syms, mv
L='/mnt/steamlibrary/g2048math/lean_sq'; M='/mnt/steamlibrary/g2048math'
a8=set(np.fromfile(f'{M}/blk/sq8y/arr.bin','<u8').tolist()); aX=set(np.fromfile(f'{L}/sqX/arr.bin','<u8').tolist())
cache={}
def cl(b):
    k=tuple(v if v>=8 else 0 for v in cells(b)); r=cache.get(k)
    if r is None:
        x=min(syms(list(k))); r=0 if x in a8 else 1 if x in aX else 2; cache[k]=r
    return r
def games(f):
    t=np.fromfile(f,dtype='<u8'); z=np.flatnonzero(t==0); st=np.r_[0,z[:-1]+1]; return [t[a:b] for a,b in zip(st,z)]
w0=[l.startswith('1') for l in open(f'{L}/ring0b.out')]; w1=[l.startswith('1') for l in open(f'{L}/ring1.out')]
g0,g1=games(f'{L}/ring0b.tr'),games(f'{L}/ring1.tr')
def visits(g,k0=0):
    v=[0,0,0]; first=[None,None,None]
    for j in range(k0,len(g)):
        cc=cells(int(g[j]))
        if any(x==15 for x in cc) or any(cc.count(e)>=2 for e in range(10,15)): break     # the tables' terminal (a doubled tile of 1024 or more, or the 32768): later boards do not count
        c=cl(int(g[j])); v[c]+=1
        if first[c] is None: first[c]=j
    return v,first
D={int(l.split()[0]):l.split() for l in open('sqdiv.txt')}
T=collections.defaultdict(lambda:[0,0,0,0]); lag=[]; rows=[]
for i,p in D.items():
    k=int(p[1])*2; va,fa=visits(g1[i],k); vc,fc=visits(g0[i],k)
    key=('arm on a new arrangement' if va[1] else 'arm never on a new arrangement')+' | '+('control leaves its list' if (vc[1] or vc[2]) else 'control stays in its list')
    t=T[key]; t[0]+=1; t[1]+=int(w1[i])-int(w0[i]); t[2]+=int(w1[i]); t[3]+=int(w0[i])
    if va[1]: lag.append((fa[1]-k)//2)
    rows.append((i,key,va,vc))
print(f'differing games {len(D)}')
for k,t in sorted(T.items(),key=lambda x:-x[1][0]): print(f'   {k:70s} games {t[0]:5d}  arm wins {t[2]:5d}  control wins {t[3]:5d}  net {t[1]:+d}')
lag=np.array(lag); print(f'moves from the first divergence to the arm\'s first new-arrangement board: quartiles {np.quantile(lag,[0.1,0.25,0.5,0.75,0.9]).tolist()}, 0 moves in {int((lag==0).sum())}')
# games that do not differ: do they stand on boards outside sq8y's list at all
nd=[i for i in range(len(g0)) if i not in D]; n1=n2=0
for i in nd[::10]:
    v,_=visits(g0[i]); n1+=v[1]>0; n2+=v[2]>0
print(f'games that do not differ (every 10th, {len(nd[::10])}): on a new arrangement {n1}, on an arrangement in neither list {n2}')
import pickle; pickle.dump(rows,open('sqdiv2.pkl','wb'))
