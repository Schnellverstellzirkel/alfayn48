# techniques agent A, 2026-11-21: the last 200 moves of every lost game of r4_s30009-17. Writes the boards to score (each board to
# move, then every board that can come from its afterstate) and an index: game, move number, board, afterstate, number of spawns.
import numpy as np
M='/mnt/steamlibrary/g2048math/traces'; D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_fall'
LAST=200
sc=open(f'{D}/score.txt','w'); ix=open(f'{D}/index.txt','w'); ng=0; nl=0; nb=0
for s in range(30009,30018):
    d=np.fromfile(f'{M}/r4_s{s}.bin','<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
    for gi,(a,e) in enumerate(zip(st,z)):
        ng+=1; last=int(d[e-1])
        if max((last>>(4*i))&15 for i in range(16))>=15: continue
        nl+=1; g=d[a:e]; T=(len(g)-1)//2
        for t in range(max(0,T-LAST),T):
            b=int(g[2*t]); x=int(g[2*t+1]); emp=[i for i in range(16) if (x>>(4*i))&15==0]
            sc.write(f"{b:016x}\n")
            for i in emp:
                sc.write(f"{x|(1<<(4*i)):016x}\n{x|(2<<(4*i)):016x}\n")
            ix.write(f"{s} {gi} {t} {T} {b:016x} {x:016x} {len(emp)}\n"); nb+=1+2*len(emp)
print(ng,'games',nl,'lost',nb,'boards to score')
