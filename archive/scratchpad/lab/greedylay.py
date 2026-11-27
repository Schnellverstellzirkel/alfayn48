# greedylay.py G K STEPS: which layouts of the K anonymous large tiles are worth allowing, on the 3 by 4 board (minifree).
# Start: the tiles frozen in the top row from the left. Each step adds the one layout that raises the exact value from
# the home layout the most. Prints the set and the value after each step.
import sys, subprocess, itertools, os
from multiprocessing import Pool
G,K,STEPS=int(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]); MF='/home/amipo/workspace/Glass-of-water/g2048/target/release/minifree'
def lay(cells): return '/'.join(''.join('X' if 4*r+c in cells else '.' for c in range(4)) for r in range(3))
ALL=[lay(set(c)) for c in itertools.combinations(range(12),K)]; HOME=lay(set(range(K)))
def val(layouts):
    r=subprocess.run([MF,'3',str(G),str(K),'--only',','.join(layouts)],capture_output=True,text=True,env=dict(os.environ,RAYON_NUM_THREADS='1'))
    for l in r.stdout.split('\n'):
        p=l.split()
        if len(p)==2 and p[1]==HOME: return float(p[0])
    return -1.0
if __name__=='__main__':
    cur=[HOME]; v=val(cur); print(f'frozen {HOME}: {v:.5f}',flush=True)
    with Pool(7) as pool:
        for step in range(STEPS):
            cand=[x for x in ALL if x not in cur]; vs=pool.map(val,[cur+[x] for x in cand]); i=max(range(len(cand)),key=lambda j:vs[j])
            if vs[i]<=v+1e-6: print('no layout adds anything'); break
            cur.append(cand[i]); v=vs[i]; print(f'+ {cand[i]}: {v:.5f}',flush=True)
