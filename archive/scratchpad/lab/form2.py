# form2.py: formations of seven large tiles compared from the same harmless start (a 2 and a 4 in the bottom right
# corner cells), exact optimum, build the 128. Large tiles never move unless several layouts are given.
from lab import *
def lay(s):
    t=s.replace('/',' ').split(); return [0 if x=='.' else int(x) for x in t]
def run(name,layouts,G=7,ot=128):
    arrs=[lay(s) for s in layouts]; ws=sum(1<<v for v in arrs[0] if v); pool=[]
    for a in arrs:
        for i in range(16):
            if a[i]==0: b=list(a); b[i]=1; pool.append(pack(b)); break
    tag='f2_'+name.replace(' ','_').replace(',',''); pf=f'{D}/{tag}_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf)
    P=[]
    for (i,j) in ((15,14),(14,15),(15,11),(11,15)):
        b=list(arrs[0])
        if b[i]==0 and b[j]==0: b[i]=1; b[j]=2; P.append(b)
    qf=f'{D}/{tag}_probe.bin'; np.array([pack(p) for p in P],dtype=np.uint64).tofile(qf); of=f'{D}/{tag}_vals.txt'
    if os.path.exists(of): os.remove(of)
    r=subprocess.run(['nice','taskset','-c','0-7',BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of],capture_output=True,text=True)
    V=[float(l.split()[1]) for l in open(of)]
    open(f'{D}/form2.out','a').write(f"{name:44s} {layouts[0]:42s} lost {100*(1-np.mean(V)):6.2f}%  (starts {['%.3f'%v for v in V]})\n")
T='14 13 12 11'
open(f'{D}/form2.out','w').write('')
run('row and partial row, strict',[T+' / 10 9 8 . / . . . . / . . . .'])
run('row and partial row, the partial row slides',[T+' / 10 9 8 . / . . . . / . . . .',T+' / . 10 9 8 / . . . . / . . . .'])
run('row and column (L), strict',[T+' / 10 . . . / 9 . . . / 8 . . .'])
run('stair, strict',[T+' / 10 9 . . / 8 . . . / . . . .'])
run('two rows, snake order, strict',[T+' / . 8 9 10 / . . . . / . . . .'])
run('second row full with the 2048, corner free',['14 13 12 . / 10 9 8 11 / . . . . / . . . .'])
run('second row full with the 16384, corner free',['. 13 12 11 / 14 10 9 8 / . . . . / . . . .'])
