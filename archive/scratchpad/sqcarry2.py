import numpy as np, sys, collections, random
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile('sq13_games.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1])
def moved_big(c,a): return [v for v in (14,12,11,10) if c.count(v)==1 and a.count(v)==1 and c.index(v)!=a.index(v)]
cat=collections.defaultdict(lambda:[0,0.0,set()]); games=0; ex=collections.defaultdict(list)
for g,(s,e) in enumerate(zip(starts,z)):
    if e-s<2: continue
    games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); c=turn(c0,sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        r=v-m[played]
        if r<0.1: continue
        S=sum(1<<x for x in c0 if x); best=int(np.argmax(m)); ap=move(c,played); ab=move(c,best)
        big=moved_big(c,ap); bigb=moved_big(c,ab)
        where='before 24476' if S<24476 else ('24476 to 24574' if S<24576 else 'at the boundary and after')
        kind=('the network moves a large tile, the table does not' if big and not bigb else ('the table moves a large tile, the network does not' if bigb and not big else ('both move large tiles' if big else 'small tiles only')))
        key=(where,kind); cat[key][0]+=1; cat[key][1]+=r; cat[key][2].add(g)
        fr=frame(c0)
        if fr is not None:
            inv=[q for q in range(8) if turn(c,q)==c0][0]; ex[key].append((r,S,turn(c0,fr),turn(turn(ab,inv),fr),turn(turn(ap,inv),fr),m[best],m[played]))
print(games,'games; moves of the network that cost 0.10 or more against the exact table of the squeeze:')
for key,(n,rg,gs) in sorted(cat.items(),key=lambda x:-x[1][1]): print(f"   {key[0]:26s} | {key[1]:52s} {n:4d} moves in {len(gs):3d} games, {100*rg/games:.2f} games per 100")
random.seed(3)
for key in [k for k in sorted(cat,key=lambda k:-cat[k][1])][:3]:
    print('==',key)
    for r,S,cc,ab,ap,mb,mp in random.sample(ex[key],min(3,len(ex[key]))):
        print(f"  sum {S}: best {mb:.3f}, played {mp:.3f}"); print('      board ',fmt(cc)); print('      best  ',fmt(ab)); print('      played',fmt(ap))
