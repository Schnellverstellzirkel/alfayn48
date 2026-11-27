# mkfv2.py: live check of the free12 round-0 gaps (gaps.txt, gap > 0.001, our move and the best both fully held): our player from
# free12's best afterstate (alt) against ours (played), K 256 paired. fv.sh layout; cls = frame_rel(ours)_rel(best), freegain = gap.
import numpy as np
K=256; af={}
for l in open('probe_late.txt'):
    if l.startswith('#'): continue
    g,m,mv,a,b=l.split(); af[(g,m,mv.rstrip('*'))]=a
B=[]
for j,l in enumerate(open('gaps.txt')):
    gap,g,m,o,b_,vo,vb,fr,ro,rb,bd=l.split()
    e=sum(1 for c in range(16) if (int(bd,16)>>(4*c))&15==0); s=sum(1<<((int(bd,16)>>(4*c))&15) for c in range(16) if (int(bd,16)>>(4*c))&15)
    B.append([j,'f12gap',g,0,m,s,e,bd,af[(g,m,o)],af[(g,m,b_)],f"{fr}_{ro}_{rb}",gap])
with open('fv2/boards.txt','w') as f:
    for b in B: f.write(' '.join(map(str,b))+'\n')
np.repeat(np.array([int(b[9],16) for b in B],dtype='<u8'),K).tofile('fv2/pool_alt.bin')
np.repeat(np.array([int(b[8],16) for b in B],dtype='<u8'),K).tofile('fv2/pool_played.bin')
print(len(B),'boards, K',K)
