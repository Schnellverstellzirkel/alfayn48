# form.py: formations compared as confined builds with exact optimal play. Large tiles: numbers 8 to 14 in the layout
# strings; '.' is a free cell. Several layouts in one solve = the large tiles may pass from one to the other.
from lab import *
import sys
def lay(s):
    t=s.replace('/',' ').split(); assert len(t)==16; return [0 if x=='.' else int(x) for x in t]
def run(name,layouts,G,ot,cores='0-7',show=True):
    arrs=[lay(s) for s in layouts]; ws=sum(1<<v for v in arrs[0] if v); pool=[]
    for a in arrs:
        assert sum(1<<v for v in a if v)==ws
        for i in range(16):
            if a[i]==0:
                b=list(a); b[i]=1; pool.append(pack(b))
    tag=name.replace(' ','_').replace(',',''); pf=f'{D}/{tag}_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf)
    P=starts(arrs[0]); qf=f'{D}/{tag}_probe.bin'; np.array([pack(p) for p,_ in P],dtype=np.uint64).tofile(qf); of=f'{D}/{tag}_vals.txt'
    if os.path.exists(of): os.remove(of)
    cmd=['nice','taskset','-c',cores,BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of]
    r=subprocess.run(cmd,capture_output=True,text=True)
    try:
        V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)}; v=sum(w*V[pack(p)] for p,w in P)/sum(w for p,w in P)
    except Exception as ex:
        print(name,'FAILED',r.stdout[-300:],r.stderr[-300:]); return None
    if show: print(f"{name:34s} {layouts[0]:44s} build the {1<<G}: failure {100*(1-v):6.2f}%",flush=True)
    return v
if __name__=='__main__':
    T='14 13 12 11'
    print('--- 7 large tiles, 9 free cells, build the 128 (2 spare cells)')
    run('ours strict',[T+' / 10 9 8 . / . . . . / . . . .'],7,128)
    run('ours, second row slides',[T+' / 10 9 8 . / . . . . / . . . .',T+' / . 10 9 8 / . . . . / . . . .'],7,128)
    run('L strict',[T+' / 10 . . . / 9 . . . / 8 . . .'],7,128)
    run('stair strict',[T+' / 10 9 . . / 8 . . . / . . . .'],7,128)
    run('stair, slides',[T+' / 10 9 . . / 8 . . . / . . . .',T+' / . 10 9 . / 8 . . . / . . . .',T+' / . . 10 9 / 8 . . . / . . . .',T+' / 10 9 . . / . 8 . . / . . . .',T+' / 10 9 . . / . . 8 . / . . . .',T+' / 10 9 . . / . . . 8 / . . . .'],7,128)
    print('--- 6 large tiles, 10 free cells, build the 256 (2 spare cells)')
    run('ours strict',[T+' / 10 9 . . / . . . . / . . . .'],8,192)
    run('ours, second row slides',[T+' / 10 9 . . / . . . . / . . . .',T+' / . 10 9 . / . . . . / . . . .',T+' / . . 10 9 / . . . . / . . . .'],8,192)
    run('L strict',[T+' / 10 . . . / 9 . . . / . . . .'],8,192)
    run('L, column slides',[T+' / 10 . . . / 9 . . . / . . . .',T+' / . . . . / 10 . . . / 9 . . .'],8,192)
