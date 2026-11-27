# screen.py P3 P4: offline screening of triggers for the 4-ply search: boards per game, points the 3-ply move gives up there (4-ply values), cost
import sys, numpy as np
def load(f):
    E=[];R=[];S=[]
    for l in open(f):
        a,b=l.split('|'); x=a.split(); E.append(int(x[1])); R.append([c=='1' for c in x[2]]); S.append([float(v) for v in b.split()])
    return np.array(E), np.array(R), np.array(S)
e,r,s3=load(sys.argv[1]); _,_,s4=load(sys.argv[2]); n=len(e); i=np.arange(n)
a3=np.nanargmax(s3,1); a4=np.nanargmax(s4,1); reg=s4[i,a4]-s4[i,a3]
srt=np.sort(np.where(np.isnan(s3),-np.inf,s3),1); gap=srt[:,-1]-srt[:,-2]
ms=np.where(e==0,0.18,np.where(e==1,0.52,np.where(e==2,0.81,2.26)))   # measured cost of a 4-ply search by empty cells (ms, from the three-seed arms)
MOVES=450
def line(name,m):
    if m.sum()==0: print(f"  {name:34s} never"); return
    print(f"  {name:34s} {MOVES*m.mean():6.1f} boards per game | flips {100*(a3[m]!=a4[m]).mean():5.1f}% | {reg[m].mean():6.1f} points per board | {MOVES*reg[m].sum()/n:6.0f} points per game | {MOVES*ms[m].sum()/n:6.1f} ms per game | {reg[m].sum()/ms[m].sum():5.0f} points per ms")
print(f"{n} boards of the network's games from 31744 (3-ply search costs {MOVES*0.107:.0f} ms per game)")
line("every board",e>=0)
for k in range(4): line(f"{k} empty cells" if k<3 else "3 or more empty cells", (e==k) if k<3 else (e>=3))
for j,nm in enumerate(("break","locked","blocked","carry","overdue")): line(nm, r[:,j])
for j,nm in enumerate(("break","locked","blocked","carry","overdue")): line(nm+" and not full", r[:,j]&(e>0))
for j,nm in enumerate(("break","locked","blocked","carry","overdue")): line("not "+nm+", one empty cell", (~r[:,j])&(e==1))
for x in (400,1600,6400):
    line(f"lead under {x}, full", (gap<x)&(e==0)); line(f"lead under {x}, one empty", (gap<x)&(e==1)); line(f"lead under {x}, two empty", (gap<x)&(e==2)); line(f"lead under {x}, three or more", (gap<x)&(e>=3))
print("unions")
brk,lck,blk,car,odu=[r[:,j] for j in range(5)]
line("E0: full", e==0)
line("E1: one or none", e<=1)
line("P: two or fewer", e<=2)
line("U1: full, blocked, break", (e==0)|blk|brk)
line("U2: one or none, blocked, break", (e<=1)|blk|brk)
line("U4: full, blocked, break, overdue", (e==0)|blk|brk|odu)
line("G1: lead under 6400, one or none", (gap<6400)&(e<=1))
line("G2: lead under 6400, two or fewer", (gap<6400)&(e<=2))
line("G3: lead under 1600, two or fewer", (gap<1600)&(e<=2))
line("U5: G1 or blocked or break", ((gap<6400)&(e<=1))|blk|brk)
line("U6: lead under 6400 and (<=1 or blocked or break or overdue)", (gap<6400)&((e<=1)|blk|brk|odu))
line("U7: full, or lead under 6400 and (one empty or blocked or overdue)", (e==0)|((gap<6400)&((e<=1)|blk|odu)))
