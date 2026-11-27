import numpy as np, sys, collections
exec(open('sqmiss.py').read().split("V={}")[0])
V={}
for l in open('sq13_vals.txt'):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile('sq13_games.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); out=[]; seen=set()
for s,e in zip(starts,z):
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V or k in seen: continue
        v,m,sy=V[k]; c0=cells(k); S=sum(1<<x for x in c0 if x)
        if S<24476: continue
        c=turn(c0,sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None or v-m[played]<0.05: continue
        seen.add(k); inv=[q for q in range(8) if turn(c,q)==c0][0]
        # exact value of each move on the board as it is
        mv=[-1.0]*4
        for d in range(4):
            a=move(c0,d)
            if a==c0: continue
            for d2 in range(4):
                if m[d2]>=0 and turn(move(c,d2),inv)==a: mv[d]=m[d2]
        out.append((k,S,mv))
with open('carryset.txt','w') as f:
    for k,S,mv in out: f.write('%016x %d %s\n'%(k,S,' '.join('%.4f'%x for x in mv)))
print(len(out),'boards')
