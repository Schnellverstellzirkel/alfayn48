# mkboards_w.py OUT: won games' matched turns for the networks agent, appended in the format of mkboards.py with won = 1.
# The turn of a won game = its window board (16384 to 31743, at most 1 empty cell) with the lowest best depth-6 survival (wturn.txt).
import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
out=open(sys.argv[1],'a'); n=0
for l in open('wturn.txt'):
    g,i0,sb=l.split(); i0=int(i0); s,gi=map(int,g.split('_')); B,Af,won=game(s,gi); assert won
    for k in range(0,11):
        i=i0-k
        if i<0: break
        out.write(f'{g} 1 {i} {tsum(int(B[i]))} {int(B[i]):016x} {int(Af[i]):016x} won_lows6 {k}\n'); n+=1
out.close(); print(n,'lines')
