# flips.py (tech A 2026-11-26): the games of architecture's st13ss1_own23552_2 pairtest whose outcome differs between the arm
# (st13c_ss1b64, t_c*.out) and the control (live conf, own23552 seed 2). Writes flips.txt (game base_won arm_won base_end arm_end)
# and boards.txt: every board of those games in the control trace with tile sum 23392 to 25599, "hex gid k sum played" for umadv.
import sys, glob, re
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
import g as G
G.TR='/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_own23552_5857_{}'
from g import mv, NAMES, tsum
P='/mnt/steamlibrary/g2048math/pairtest/st13ss1_own23552_2/'
ch=sorted(glob.glob(P+'t_c*.out'), key=lambda f:int(re.search(r't_c(\d+)\.out',f)[1]))
arm=[l for f in ch for l in open(f).read().splitlines()]
base=open(G.TR.format(2)+'.out').read().splitlines()
print(len(ch),'chunks',len(arm),'arm games',len(base),'base games')
fl=open('flips.txt','w'); bo=open('boards.txt','w'); n=0; nb=0
for i,(a,b) in enumerate(zip(arm,base)):
    aw=a.split()[0]=='1'; bw=b.split()[0]=='1'
    if aw==bw: continue
    n+=1; fl.write(f'{i} {int(bw)} {int(aw)} {b.split()[3]} {a.split()[3]}\n')
    B,A,won=G.game(2,i); assert won==bw
    for k,(x,y) in enumerate(zip(B,A)):
        s=tsum(x)
        if 23392<=s<25600:
            d=[j for j in range(4) if mv(x,j)==y]; bo.write(f'{x:016x} 2_{i} {k} {s} {NAMES[d[0]] if d else "?"}\n'); nb+=1
print(n,'flipped games', nb,'boards')
