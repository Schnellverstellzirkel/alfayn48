# debt.py (tech A 2026-11-27): the hole arithmetic of the last squeeze. An afterstate at tile sum s holds at least popcount(s) tiles.
# Debt = tiles - popcount(s): material that is not merged yet. Holes = 16 - popcount(s) - debt. Ours (8,000 base games) against d8.
import numpy as np, glob, sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/sqx')
from holes import nibs, tsum, NB, merges
def stats(files):
    T=collections.defaultdict(lambda: collections.Counter())
    for f in files:
        w=np.memmap(f,dtype='<u8',mode='r'); z=np.flatnonzero(np.asarray(w)==0); s0=np.r_[0,z[:-1]+1]
        for a,e in zip(s0,z):
            lo=max(a,e-700); lo+=(lo-a)%2; g=np.asarray(w[lo:e]).tolist()
            for x in g[1::2]:
                c=nibs(x); s=tsum(c)
                if s<32640 or s>=32768 or 14 not in c: continue
                n=sum(1 for v in c if v); pc=bin(s).count('1'); t=T[(s-32640)//32]
                t['n']+=1; t['pop']+=pc; t['debt']+=n-pc; t['holes']+=16-n; t[f'debt{min(n-pc,3)}']+=1
                if 16-n==1:
                    t['one hole']+=1; t['one hole at debt 0']+= (n-pc==0)
    return T
M='/mnt/steamlibrary/g2048math'
for nm,files in (('d8',sorted(glob.glob(f'{M}/macroxue/run/mx_d8_n*.bin'))),('ours',[f'{M}/traces/base/c_a81d905e0877_empty_4000_{i}.tr' for i in (1,2)])):
    T=stats(files); print('==',nm)
    for b in sorted(T):
        t=T[b]; n=t['n']; print(f'   {32640+32*b}-{32671+32*b}: popcount {t["pop"]/n:.2f} | debt {t["debt"]/n:.2f} (0: {t["debt0"]/n:.2f}, 1: {t["debt1"]/n:.2f}, 2: {t["debt2"]/n:.2f}, 3+: {t["debt3"]/n:.2f}) | holes {t["holes"]/n:.2f} | one-hole share {t["one hole"]/n:.3f}, of them at debt 0 {t["one hole at debt 0"]/max(t["one hole"],1):.3f}')
