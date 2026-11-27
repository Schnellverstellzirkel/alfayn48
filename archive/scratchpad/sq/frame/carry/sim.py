# exact row frame at G=7 (3 rows, E D C B on the bottom row, build a 128 on cell 7 above B): simulate the exact policy and study the last carry
import numpy as np, sys, random
F="/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/frame/carry"
G=7; FIX={8:10,9:9,10:8,11:7}
d=np.fromfile(F+"/row7.bin",dtype=[("x","<u4"),("v","<f4"),("p","u1")])
V=np.zeros(G**8,dtype=np.float32); P=np.full(G**8,255,dtype=np.uint8); V[d["x"]]=d["v"]; P[d["x"]]=d["p"]
LINES={0:[[4*r+c for c in range(4)] for r in range(3)],1:[[4*r+c for c in range(3,-1,-1)] for r in range(3)],
       2:[[4*r+c for r in range(3)] for c in range(4)],3:[[4*r+c for r in range(2,-1,-1)] for c in range(4)]}
def mv(b,dd):
    o=[0]*12
    for l in LINES[dd]:
        out=[];lm=True
        for c in l:
            e=b[c]
            if e==0: continue
            if not lm and out[-1]==e: out[-1]=e+1; lm=True
            else: out.append(e); lm=False
        for i,c in enumerate(l): o[c]=out[i] if i<len(out) else 0
    return o
def code(b): return sum(b[c]*G**c for c in range(8))
def fixed_ok(b): return all(b[c]==e for c,e in FIX.items())
def won(a): return fixed_ok(a) and a[7]==7 and sum(1 for c in range(8) if a[c]>=7)==1
def fsum(b): return sum(2**e for e in b[:8] if e)
rng=random.Random(int(sys.argv[2]) if len(sys.argv)>2 else 1)
def game():
    b=[0]*8+[10,9,8,7]; c=rng.randrange(8); b[c]=1 if rng.random()<0.9 else 2
    traj=[]
    while True:
        x=code(b); traj.append((fsum(b),float(V[x]),tuple(b[:8])))
        dd=P[x]
        if dd==255: return traj,0
        a=mv(b,int(dd))
        if won(a): return traj,1
        emp=[c for c in range(8) if a[c]==0]; c=rng.choice(emp); a[c]=1 if rng.random()<0.9 else 2; b=a
N=int(sys.argv[1]); res=[game() for _ in range(N)]
import pickle; pickle.dump(res,open(F+"/games.pkl","wb"))
print(N,"games, win", sum(r[1] for r in res)/N)
