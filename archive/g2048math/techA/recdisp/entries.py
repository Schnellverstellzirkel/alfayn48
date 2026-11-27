# entries.py: first board of each game where each table ANSWERS (dispatcher emulation, disp.py), per wall set (the n largest
# tiles as values = the stage). Writes entries_rerd.txt / entries_reree.txt:
#   run game won table walls(values) k sum wallcells fixedcells | board (our cells 4r+c, row 0 on top)
import numpy as np
exec(open('disp.py').read().split('out=open(')[0])
fmt=lambda c:' / '.join(' '.join(str(1<<v if v else 0) for v in c[4*r:4*r+4]) for r in range(4))
RB={r[5]:r for r in R}
def run(name,traces,outs):
    A={}
    for l in open(f'{name}_disp.txt'):
        g,k,t=l.split(); A[(int(g),int(k))]=t
    won=[l.split()[1]=='1' for o in outs for l in open(o)]
    f=open(f'entries_{name}.txt','w'); gid=0; n=0
    for tf in traces:
        d=np.fromfile(tf,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            G=d[a0:e0][0::2]; seen=set()
            for k in range(len(G)):
                t=A.get((gid,k))
                if not t: continue
                c=[(int(G[k])>>(4*i))&15 for i in range(16)]; r=RB[t]
                wv=' '.join(str(1<<v) for v in sorted(c,reverse=True)[:r[1]])
                if (t,wv) in seen: continue
                seen.add((t,wv)); e=eligible(c,r)
                f.write(f"{name} {gid} {int(won[gid])} {t} {wv.replace(' ','_')} k {k} sum {sum(1<<v for v in c if v)} walls {e[2]} fixed {e[1]} | {fmt(c)}\n"); n+=1
            gid+=1
    print(name,gid,"games",n,"entries")
run('rerd',['rerd_0.trace','rerd_1.trace'],['rerd_0.out','rerd_1.out'])
run('reree',['reree_0.trace','reree_1.trace','reree_2.trace','reree_3.trace'],['reree_0.out','reree_1.out','reree_2.out','reree_3.out'])
