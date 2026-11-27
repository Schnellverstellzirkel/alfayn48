# law.py: the price of a spare cell and of the 4, in strips under full rows of walls (down is forbidden: it would move the walls)
from lab import *
def walls_rows(k): return [(14 if (i//4+i%4)%2==0 else 13) if i<4*k else 0 for i in range(16)]
import sys
for k,Gs in ((3,(2,3,4,5)),(2,(4,5,6,7,8))):
    n=16-4*k
    for G in Gs:
        row=[]
        for p4 in ('0.1','0.0','0.5'):
            v,r=start_value(walls_rows(k),G,tag=f'law_{k}_{G}',env={'G2048_P4':p4}); row.append(v)
        need=G  # tiles on the board just before the last cascade with 2s only
        print(f"{4 if k==3 else 8} cells ({'1 by 4' if k==3 else '2 by 4'}), build the {1<<G}: spare cells {n-need:2d} | success {row[0]:.5f} (failure {1-row[0]:.2e}) | with no 4s {row[1]:.5f} | with half 4s {row[2]:.5f}",flush=True)
