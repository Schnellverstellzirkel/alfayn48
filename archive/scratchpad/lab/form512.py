# form512.py: the last 512 with the six large tiles FROZEN on a given layout, every tile under 512 free (blku 9, --dup 9).
# Value = chance of the second 512 (99.67% of real games then win), mean over one new tile (2 or 4) on each free cell.
import numpy as np, subprocess, os
from lab import pack, BLKU, D
def lay(s): t=s.replace('/',' ').split(); return [0 if x=='.' else int(x) for x in t]
F={
 'layered (ours)            ':'14 13 12 11 / 10 9 . . / . . . . / . . . .',
 'layered, snake second row ':'14 13 12 11 / . . 9 10 / . . . . / . . . .',
 'T: pair on top, block below, big tiles on top  ':'14 13 . . / . . . . / 11 12 . . / 10 9 . .',
 'T: pair on top, block below, big tiles in block':'9 10 . . / . . . . / 11 12 . . / 14 13 . .',
 'T: pair on top, block below, other snake       ':'10 9 . . / . . . . / 11 12 . . / 14 13 . .',
 '2 by 3 block, snake       ':'14 13 . . / 11 12 . . / 10 9 . . / . . . .',
 'column of four and a pair ':'14 10 . . / 13 9 . . / 12 . . . / 11 . . .',
}
for name,s in F.items():
    a=lay(s); P=[]; W=[]
    for i in range(16):
        if a[i]==0:
            for t,w in ((1,0.9),(2,0.1)):
                b=list(a); b[i]=t; P.append(pack(b)); W.append(w)
    pf=f'{D}/f512_pool.bin'; np.array(P,dtype=np.uint64).tofile(pf); of=f'{D}/f512_vals.txt'
    if os.path.exists(of): os.remove(of)
    r=subprocess.run(['nice',BLKU,'9',pf,'--smin','32256','--min','1','--dup','9','--hcap','288','--u16','--probe',pf,of],capture_output=True,text=True)
    V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)} if os.path.exists(of) else {}
    v=sum(w*V.get(p,0.0) for p,w in zip(P,W))/sum(W); print(f'{name}: {v:.4f}   {s}',flush=True)
