# mkpools.py: for each side-A split game of the cross-play (record and ours end differently), every legal move at the first board
# where the two lines part; one pool file per move = the spawn children of its afterstate (9 copies of each 2-spawn, 1 of each
# 4-spawn, so equal root weights give the spawn odds) for repr_freesolve2. Writes boards.txt: j srcwon recwon divstep sum board
# then per move: dir afterstate tag (ours / rec / other) pool file.
import numpy as np
def line(l):
    t=[x for x in l if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def moves(b):
    c=[(b>>(4*i))&15 for i in range(16)]; res=[]
    for name in 'LRUD':
        n=[0]*16
        for k in range(4):
            idx=[4*k+j for j in range(4)] if name in 'LR' else [4*j+k for j in range(4)]
            if name in 'RD': idx=idx[::-1]
            for i,x in zip(idx,line([c[i] for i in idx])): n[i]=x
        a=sum(x<<(4*i) for i,x in enumerate(n))
        if a!=b: res.append((name,a))
    return res
R=[l.split() for w in (0,1) for l in open(f'../cross_w{w}.out')]
S=[x for x in R if x[1]=='A' and x[3]!=x[4]]
out=open('boards.txt','w')
for x in S:
    j=x[0]; b=int(x[11],16); sa=int(x[12],16); ra=int(x[13],16)
    row=[j,x[3],x[4],x[9],x[10],x[11]]
    for name,a in moves(b):
        tag='ours' if a==sa else 'rec' if a==ra else 'other'
        kids=[]
        for c in range(16):
            if (a>>(4*c))&15==0: kids+= [a|(1<<(4*c))]*9+[a|(2<<(4*c))]
        f=f'p{j}_{name}.bin'; np.array(kids,dtype='<u8').tofile(f)
        row+=[name,f'{a:016x}',tag,f]
    assert sa in [a for _,a in moves(b)] and ra in [a for _,a in moves(b)], j
    out.write(' '.join(row)+'\n')
