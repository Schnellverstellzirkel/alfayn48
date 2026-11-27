import numpy as np, sys
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/'
P='/mnt/steamlibrary/g2048math/pools/'
def nib(b): return np.array([(int(b)>>(4*i))&15 for i in range(16)])
def tsum(b): 
    n=nib(b); return int(sum(1<<e for e in n if e>0))
def show(b):
    n=nib(b); return ' / '.join(' '.join('%2d'%x for x in n[4*r:4*r+4]) for r in range(4))
c=np.fromfile(S+'c9_16.bin',dtype='<u8')
pool=np.fromfile(P+'f94_chain9.bin',dtype='<u8')
print(len(c),'boards;', len(pool),'pool boards, distinct', len(set(pool.tolist())))
pl=pool.tolist()
for b in c:
    n=nib(b); print(show(b),'| sum',tsum(b),'| empty',int((n==0).sum()),'| small sum',tsum(b)-32256,'| pool index', pl.index(int(b)) if int(b) in pl else -1)
ts=np.array([tsum(b) for b in pool]); print('pool tile sum: min',ts.min(),'median',np.median(ts),'max',ts.max())
print('pool small-tile sum quantiles', np.percentile(ts-32256,[5,25,50,75,95]))
print('16 boards small sum mean', np.mean([tsum(b)-32256 for b in c]), 'pool mean', (ts-32256).mean())
