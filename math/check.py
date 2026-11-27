import random
def line(r):
    t=[x for x in r if x]; out=[]; sc=0; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: out.append(2*t[i]); sc+=2*t[i]; i+=2
        else: out.append(t[i]); i+=1
    return out+[0]*(4-len(out)), sc
def move(b,d):
    g=[b[4*i:4*i+4] for i in range(4)]
    if d in (2,3): g=[list(c) for c in zip(*g)]
    if d in (1,3): g=[r[::-1] for r in g]
    sc=0; ng=[]
    for r in g: x,s=line(r); ng.append(x); sc+=s
    if d in (1,3): ng=[r[::-1] for r in ng]
    if d in (2,3): ng=[list(c) for c in zip(*ng)]
    return sum(ng,[]),sc
def spawn(b,rng):
    e=[i for i in range(16) if not b[i]]; v=4 if rng.random()<.1 else 2; b[rng.choice(e)]=v; return v
def g(v): k=v.bit_length()-1; return (k-1)*v
rng=random.Random(1); bad=0; popfail=0; n=3000
for game in range(n):
    b=[0]*16; n4=0; score=0
    for _ in range(2): n4+=spawn(b,rng)==4
    while True:
        h=sum(b)//2
        if sum(1 for x in b if x) < bin(h).count('1'): popfail+=1
        # greedy-ish: prefer moves keeping max in a corner, else random, to get longer games
        opts=[(d,)+move(b,d) for d in range(4)]; opts=[o for o in opts if o[1]!=b]
        if not opts: break
        d,nb,s=max(opts,key=lambda o:(o[2]+rng.random()*4, o[1].count(0)))
        b=nb; score+=s; n4+=spawn(b,rng)==4
    pred=sum(g(x) for x in b if x)-4*n4
    bad+= pred!=score
print(f"{n} games: score identity failures {bad}, popcount-bound failures {popfail}; last game score {score}, max tile {max(b)}")
