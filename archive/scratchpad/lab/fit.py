# fit.py: solve the rung of the 128 as "make the 128 somewhere" on every arrangement of our own play, write the move table,
# and save the real entry boards as a pool, so that the laboratory player can be watched with luck --umask ... --trace.
import sys; sys.argv=['x','7']
exec(open('realrung2.py').read().split("slides=[]")[0].replace('rr2_','fit_'))
A=load('uni8a'); ws=sum(1<<v for v in fam); pool=[]
for a in A:
    for i in range(16):
        if a[i]==0: bb=list(a); bb[i]=1; pool.append(pack(bb)); break
pf=f'{D}/fit_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf); qf=f'{D}/fit_entry.bin'; np.array(ent,dtype=np.uint64).tofile(qf); of=f'{D}/fit_vals.txt'
out='/mnt/steamlibrary/g2048math/blk/labfit128'
r=subprocess.run(['nice','taskset','-c','0-7',BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of,'--maskout',out],capture_output=True,text=True)
print([l for l in r.stdout.split('\n') if 'probe: mean' in l or 'mask table' in l], r.stderr[-300:])
print(len(ent),'entry boards saved')
