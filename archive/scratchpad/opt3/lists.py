# data agent 2026-11-24: arrangement lists (G = 8) for blku from 32512: uni8q's list, the arrangements the r3 traces visit, their union.
# Writes padded boards (128s in empty cells up to tile sum 32512) so blku --min 1 lists exactly these arrangements.
import numpy as np, glob, collections
M='/mnt/steamlibrary/g2048math'; S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3'
perms=[]
for t in range(8):
    p=[]
    for i in range(16):
        r,c=divmod(i,4)
        if t&1: c=3-c
        if t&2: r=3-r
        if t&4: r,c=c,r
        p.append(4*r+c)
    perms.append(np.array(p))
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def nib(a): return ((a[:,None]>>sh)&np.uint64(15)).astype(np.int8)
def canon(a):
    c=nib(a); c[c<8]=0; best=None
    for p in perms:
        v=(c[:,p].astype(np.uint64)<<sh).sum(axis=1,dtype=np.uint64)
        best=v if best is None else np.minimum(best,v)
    return best
def tsum(c): return np.where(c>0,np.left_shift(1,c.astype(np.int64)),0).sum(axis=1)
arr=set(canon(np.fromfile(M+'/blk/uni8q/arr.bin',dtype='<u8')).tolist())
pool=np.fromfile(M+'/pools/our32512.bin',dtype='<u8'); pool=pool[pool!=0]
pin=np.array([x in arr for x in canon(pool).tolist()])
won=np.fromfile(M+'/pools/our32512.won',dtype='u1')
print('our32512: %d boards, %.2f%% in uni8q list, won %.2f%% (in), %d outside' % (len(pool),100*pin.mean(),100*won[pin].mean(),(~pin).sum()))
cnt=collections.Counter(); tot=0
for f in sorted(glob.glob(M+'/traces/r3_s*.bin')):
    A=np.fromfile(f,dtype='<u8'); A=A[A!=0]
    for j in range(0,len(A),1<<20):
        a=A[j:j+(1<<20)]; c=nib(a)
        k=(tsum(c)>=32512)&~(c==15).any(axis=1); a=a[k]
        cnt.update(canon(a).tolist()); tot+=len(a)
inn=sum(n for k,n in cnt.items() if k in arr)
print('r3 traces: %d boards of tile sum 32512+, %d arrangements, %.3f%% of the boards in uni8q list, %d of the arrangements in it' % (tot,len(cnt),100*inn/tot,sum(1 for k in cnt if k in arr)))
def show(k): return ' / '.join(' '.join('%2d'%((k>>(4*(4*r+j)))&15) if (k>>(4*(4*r+j)))&15 else ' .' for j in range(4)) for r in range(4))
acc=0
for i,(k,n) in enumerate(cnt.most_common()):
    acc+=n
    if k not in arr or i<10: print(i,n,'%.3f%%'%(100*acc/tot),'IN' if k in arr else 'OUT',show(k))
def pad(keys,fn):
    out=[]
    for k in keys:
        c=[(k>>(4*i))&15 for i in range(16)]; s=sum(1<<v for v in c if v)
        for i in range(16):
            if s>=32512: break
            if c[i]==0: c[i]=7; s+=128
        out.append(sum(v<<(4*i) for i,v in enumerate(c)))
    np.array(out,dtype='<u8').tofile(S+'/'+fn); print(fn,len(out))
obs=[k for k,n in cnt.items() if n>=200]
pad(sorted(arr),'listA_uni8q.bin'); pad(sorted(obs),'listB_obs200.bin'); pad(sorted(arr|set(obs)),'listC_union.bin')
pad(sorted(arr|set(k for k in cnt)),'listD_unionall.bin')
def homerow(k):
    c=[(k>>(4*i))&15 for i in range(16)]
    for p in perms:
        d=[c[p[i]] for i in range(16)]
        if d[0:4]==[14,13,12,11] and all(v<11 for v in d[4:]): return True
    return False
ap=[k for k in arr if homerow(k)]; pad(sorted(ap),'listAp_home.bin')
print('A prime: %d of %d uni8q arrangements have the top row at home; our32512 boards in A prime: %.2f%%' % (len(ap),len(arr),100*np.mean([x in set(ap) for x in canon(pool).tolist()])))
