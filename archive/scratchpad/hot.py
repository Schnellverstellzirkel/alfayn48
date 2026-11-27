# hot.py VALS: on which kind of board does the network lose its value? by number of empty cells and of legal moves
import numpy as np, sys, collections
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
src=open(S+'/techfit.py').read()
exec(src.split("X={9:[],8:[],7:[]}")[0].replace("step=int(sys.argv[2]) if len(sys.argv)>2 else 5","step=1"))
V={}
for l in open(sys.argv[1]):
    p=l.split(); V[int(p[0],16)]=(float(p[1]),[float(x) for x in p[2:6]],int(p[6]))
b=np.fromfile(S+'/trace31744.bin',dtype=np.uint64); z=np.where(b==0)[0]; starts=np.concatenate([[0],z[:-1]+1]); ends=z
E=collections.defaultdict(lambda:[0,0.0]); L=collections.defaultdict(lambda:[0,0.0]); G=collections.defaultdict(lambda:[0,0.0]); tot=0.0; n=0
for g,(s,e) in enumerate(zip(starts,ends)):
    s=int(s); e=int(e)
    for i in range(s,e-1,2):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c=turn(cells(k),sy); nx=turn(cells(int(b[i+1])),sy)
        leg=[d for d in range(4) if m[d]>=0]; played=None
        for d in leg:
            a=move(c,d); diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        r=v-m[played]; tot+=r; n+=1
        ms=sorted([m[d] for d in leg],reverse=True); gap=ms[0]-ms[1] if len(ms)>1 else 1.0
        for D,key in ((E,min(c.count(0),4)),(L,len(leg)),(G,'best move ahead by more than 0.10' if gap>0.10 else 'by 0.03 to 0.10' if gap>0.03 else 'by 0.01 to 0.03' if gap>0.01 else 'by less than 0.01')):
            D[key][0]+=1; D[key][1]+=r
print(n,'moves; total exact loss',round(tot,1),'wins')
for nm,D in (('empty cells on the board (4 = four or more)',E),('legal moves',L),('how far the best move is ahead of the second',G)):
    print(nm)
    for k in sorted(D,key=str): print(f"   {k}: {100*D[k][0]/n:5.1f}% of the boards, {100*D[k][1]/tot:5.1f}% of the loss, loss per 1000 boards {1000*D[k][1]/D[k][0]:.2f}")
