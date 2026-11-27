# wonfull.py: full or near-full boards (0 or 1 empty cell) of the window (first 16384 to tile sum 31743) in the picked games, both groups
import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import game, which, tsum, cells
for tag in 'LW':
    out=open(f'full_{tag}.txt','w'); n=0
    for l in open('pick200.txt'):
        t,s,gi,fs=l.split()
        if t!=tag: continue
        B,Af,won=game(int(s),int(gi)); k16=None
        for k in range(len(B)):
            b=int(B[k]); c=cells(b)
            if k16 is None:
                if max(c)>=14: k16=k
                else: continue
            if tsum(b)>=31744: break
            if c.count(0)<=1 and k<len(Af): out.write(f'{b:016x} {s}_{gi} {k} {tsum(b)} {which(b,int(Af[k]))}\n'); n+=1
    out.close(); print(tag,n,'full or near-full window boards')
