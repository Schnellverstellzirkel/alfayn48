# mkboards.py: the turn list for the networks agent: game_id won move_no tile_sum board_hex our_afterstate_hex pattern_name k
# (k = 0 at the turn, 1 to 10 before it). Lost games: the turn of turn.py; pattern spawn_after_best or s6short_<chooser>.
import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i','none':'none'}
S={}; A={}
for l in open('tail_L.s6'):
    p=l.split(); S[(p[1],int(p[2]))]=(p[4],[float(x) for x in p[6:10]],float(p[11]))
for l in open('tail_L.adv'):
    p=l.split(); A[(p[1],int(p[2]))]=(TAB[p[6]],p[7])
out=open(sys.argv[1],'w'); n=0
for l in open('turns_L.txt'):
    p=l.split(); g,kt=p[0],int(p[1]); pl,q,best=S[(g,kt)]
    t,m=A[(g,kt)]; name='spawn_after_best' if q[NAMES.index(pl)]>=best-0.02 else 's6short_'+('notable' if t=='none' else t)
    s,gi=map(int,g.split('_')); B,Af,won=game(s,gi); i0=len(B)-1+kt
    for k in range(0,11):
        i=i0-k
        if i<0: break
        out.write(f'{g} 0 {i} {tsum(int(B[i]))} {int(B[i]):016x} {int(Af[i]):016x} {name} {k}\n'); n+=1
out.close(); print(n,'lines')
