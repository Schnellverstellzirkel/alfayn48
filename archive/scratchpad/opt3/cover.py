# data agent 2026-11-24: coverage of uni8q's arrangement list (G = 8) on our32512 and on the r3 traces (tile sum 32512+)
import numpy as np, glob, sys, collections
M='/mnt/steamlibrary/g2048math'
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def pack(c): return sum(int(v)<<(4*i) for i,v in enumerate(c))
perms=[]
for t in range(8):
    p=[]
    for i in range(16):
        r,c=divmod(i,4)
        if t&1: c=3-c
        if t&2: r=3-r
        if t&4: r,c=c,r
        p.append(4*r+c)
    perms.append(p)
def canon(b):
    c=cells(b); m=[v if v>=8 else 0 for v in c]
    return min(pack([m[p[i]] for i in range(16)]) for p in perms)
def tsum(b): return sum(1<<v for v in cells(b) if v)
arr=set(canon(int(x)) for x in np.fromfile(M+'/blk/uni8q/arr.bin',dtype='<u8'))
print('uni8q list', len(arr))
pool=[int(x) for x in np.fromfile(M+'/pools/our32512.bin',dtype='<u8') if x]
won=np.fromfile(M+'/pools/our32512.won',dtype='u1')
inl=[canon(b) in arr for b in pool]
print('our32512: %d boards, %d in uni8q list (%.2f%%); won %.2f%% in list, %.2f%% outside' % (len(pool),sum(inl),100*sum(inl)/len(pool),
  100*won[np.array(inl)].mean(), 100*won[~np.array(inl)].mean() if (~np.array(inl)).any() else float('nan')))
cnt=collections.Counter(); tot=0
for f in sorted(glob.glob(M+'/traces/r3_s*.bin')):
    a=np.fromfile(f,dtype='<u8'); a=a[a!=0]
    for b in a:
        b=int(b)
        if tsum(b)<32512 or any(v==15 for v in cells(b)): continue
        cnt[canon(b)]+=1; tot+=1
inn=sum(n for k,n in cnt.items() if k in arr)
print('traces: %d boards, %d arrangements, %.3f%% of boards in uni8q list, %d of the arrangements in it' % (tot,len(cnt),100*inn/tot,sum(1 for k in cnt if k in arr)))
top=cnt.most_common(); acc=0
for i,(k,n) in enumerate(top[:80]):
    acc+=n
    if i<12 or k not in arr: print(i, n, '%.3f'%(100*acc/tot), 'IN' if k in arr else 'OUT', ' / '.join(' '.join('%2d'%v if v else ' .' for v in cells(k)[4*r:4*r+4]) for r in range(4)))
