# gap.py P3 P4 [P5]: where does a deeper search change the move, by empty cells and by the lead of the 3-ply best move
import sys, numpy as np
def load(f):
    K=[];S=[]
    for l in open(f):
        a,b=l.split('|'); K.append(int(a.split()[0])); S.append([float(v) for v in b.split()])
    return np.array(K), np.array(S)
k,s3=load(sys.argv[1]); _,s4=load(sys.argv[2]); i=np.arange(len(k))
a3=np.nanargmax(s3,1); a4=np.nanargmax(s4,1); srt=np.sort(np.where(np.isnan(s3),-np.inf,s3),1); gap=srt[:,-1]-srt[:,-2]; nl=(~np.isnan(s3)).sum(1)
reg=s4[i,a4]-s4[i,a3]   # what the 3-ply move gives up, in the numbers of the deeper search
print("empty  boards  one legal move  deeper move differs  points given up per board (deep values)")
for e in sorted(set(k)):
    m=k==e; print(f"  {e}    {m.sum():5d}   {100*(nl[m]==1).mean():5.1f}%          {100*(a3[m]!=a4[m]).mean():5.1f}%             {reg[m].mean():7.1f}")
for e in sorted(set(k)):
    m=(k==e)&(nl>1); g=gap[m]; r=reg[m]; tot=r.sum(); print(f"empty {e}: lead of the 3-ply best move, share of boards under it, share of the points given up that these boards hold, flip rate under it")
    for x in (50,100,200,400,800,1600,3200):
        u=g<x; print(f"    under {x:5d}: {100*u.mean():5.1f}% of boards, {100*r[u].sum()/tot:5.1f}% of the points, flips {100*(a3[m][u]!=a4[m][u]).mean():4.1f}% (above: {100*(a3[m][~u]!=a4[m][~u]).mean():4.1f}%)")
if len(sys.argv)>3:
    _,s5=load(sys.argv[3]); a5=np.nanargmax(s5,1)
    print("5-ply as the referee: points given up under 5-ply values by the 3-ply move and by the 4-ply move, per board")
    for e in sorted(set(k)):
        m=k==e; print(f"  empty {e}: 3-ply move {(s5[i,a5]-s5[i,a3])[m].mean():7.1f}, 4-ply move {(s5[i,a5]-s5[i,a4])[m].mean():7.1f}")
