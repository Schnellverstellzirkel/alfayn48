# tail.py N: the last N boards (with the played move) of each picked game -> tail_L.txt / tail_W.txt lines "hex gid k-from-end sum played"
import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import game, which, tsum
N=int(sys.argv[1])
for tag in 'LW':
    out=open(f'tail_{tag}.txt','w')
    for l in open('pick200.txt'):
        t,s,gi,fs=l.split()
        if t!=tag: continue
        B,Af,won=game(int(s),int(gi))
        if tag=='L':
            for k in range(max(0,len(B)-N),len(B)):
                b=int(B[k]); out.write(f'{b:016x} {s}_{gi} {k-len(B)+1} {tsum(b)} {which(b,int(Af[k])) if k<len(Af) else "?"}\n')
    out.close()
