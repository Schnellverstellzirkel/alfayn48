# rungfree.py: one unit of technique as an exact table: "build the 128 IN ITS PLACE" (top row whole, second row
# 1024 512 256 128), every smaller tile free, the large tiles allowed to stand as in ARRS. Values on the real entry boards.
import sys; sys.argv=['x','7']
exec(open('realrung2.py').read().split("slides=[]")[0].replace('rr2_','rf_'))
A=load('uni8a'); HOME='789abcde'
def run(name,arrs,maskout=None):
    ws=sum(1<<v for v in fam); pool=[]
    for a in arrs:
        for i in range(16):
            if a[i]==0: bb=list(a); bb[i]=1; pool.append(pack(bb)); break
    pf=f'{D}/rf_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf); qf=f'{D}/rf_probe.bin'; np.array(ent,dtype=np.uint64).tofile(qf); of=f'{D}/rf_vals.txt'
    if os.path.exists(of): os.remove(of)
    cmd=['nice','taskset','-c','0',BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--homew',HOME,'--away','0','--u16','--probe',qf,of]
    if maskout: cmd+=['--maskout',maskout]
    r=subprocess.run(cmd,capture_output=True,text=True)
    V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)}; vals=np.array([V.get(k,0.0) for k in ent])
    open(f'{D}/rungfree.out','a').write(f"{name:60s} {len(arrs):3d} arrangements: the 128 made in its place with exact chance {vals.mean():.4f}\n")
open(f'{D}/rungfree.out','w').write('')
slides=[[14,13,12,11,10,9,8,0]+[0]*8,[14,13,12,11,0,10,9,8]+[0]*8]
run('large tiles: top row fixed, second row may slide',slides)
run('large tiles: every arrangement of our own play',A,maskout='/mnt/steamlibrary/g2048math/blk/rung128h')
