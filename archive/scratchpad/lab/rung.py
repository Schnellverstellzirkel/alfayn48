# rung.py: the true optimum of each rung of the last stage as a confined build: the large tiles stand as in our formation,
# everything smaller is free. "strict": the large tiles never move. "slide": the tiles of the second row may slide along it.
from lab import *
import sys
def run(name,arrs,G,cores):
    ws=sum(1<<v for v in arrs[0] if v); pool=[]
    for a in arrs:
        for i in range(16):
            if a[i]==0:
                b=list(a); b[i]=1; pool.append(pack(b))
    pf=f'{D}/{name}_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf)
    P=starts(arrs[0]); qf=f'{D}/{name}_probe.bin'; np.array([pack(p) for p,_ in P],dtype=np.uint64).tofile(qf); of=f'{D}/{name}_vals.txt'
    cmd=['nice','taskset','-c',cores,BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+64),'--min','1','--hcap',str(((1<<G)+64)//2),'--u16','--probe',qf,of]
    r=subprocess.run(cmd,capture_output=True,text=True)
    V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)}
    v=sum(w*V[pack(p)] for p,w in P)/sum(w for p,w in P)
    info=[l for l in r.stdout.split('\n') if l.startswith('G =')]
    print(f"{name}: success from the empty region {v:.5f} (failure {100*(1-v):.2f}%)   [{info[0][:80] if info else r.stderr[-200:]}]",flush=True)
T=[14,13,12,11]
cores=sys.argv[1] if len(sys.argv)>1 else '0'
run('rung128_strict',[T+[10,9,8,0]+[0]*8],7,cores)
run('rung128_slide',[T+[10,9,8,0]+[0]*8,T+[0,10,9,8]+[0]*8],7,cores)
run('rung256_strict',[T+[10,9,0,0]+[0]*8],8,cores)
run('rung256_slide',[T+[10,9,0,0]+[0]*8,T+[0,10,9,0]+[0]*8,T+[0,0,10,9]+[0]*8],8,cores)
