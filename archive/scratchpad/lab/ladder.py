# ladder.py TRACE G FAMILY(comma list, e.g. 14,12,11,10,9,8,7) [MINSEEN]: exact optimum of one rung (build the tile 2^G with
# the large tiles of FAMILY on the board) on the boards where real games enter it in the most common arrangement, for
# three sets of arrangements of the large tiles: frozen, top row fixed, every arrangement seen in real play.
from lab import *
import sys, collections
trace=sys.argv[1]; G=int(sys.argv[2]); fam=sorted([int(x) for x in sys.argv[3].split(',')],reverse=True); MIN=int(sys.argv[4]) if len(sys.argv)>4 else 10
OUT=open(f'{D}/ladder.out','a')
def say(s): print(s,flush=True); OUT.write(s+'\n'); OUT.flush()
b=np.fromfile(trace,dtype=np.uint64); z=np.where(b==0)[0]; st=np.concatenate([[0],z[:-1]+1])
def frame(c):
    big=fam[0]; nxt=fam[1]
    for s in range(8):
        t=turn(c,s)
        if t[0]==big and t[1]==nxt: return t
    return None
def isfam(c): return sorted([v for v in c if v>G],reverse=True)==fam and c.count(G)==0
cnt=collections.Counter(); ent=[]; made=[]; entarr=[]
for s,e in zip(st,z):
    first=None
    for i in range(s,e):
        c=cells(b[i])
        if isfam(c):
            t=frame(c); key=tuple(v if v>G else 0 for v in (t if t is not None else min(turn(c,q) for q in range(8))))
            cnt[key]+=1
            if first is None and t is not None:
                first=i; ent.append(pack(t)); entarr.append(key)
                ok=False
                for j in range(i,e):
                    cj=cells(b[j])
                    if cj.count(G)>=1 and sorted([v for v in cj if v>G],reverse=True)==fam: ok=True; break
                    if not all(cj.count(v)>=1 for v in fam): break
                made.append(ok)
std=collections.Counter(entarr).most_common(1)[0][0]
keep=[i for i in range(len(ent)) if entarr[i]==std]; ent=[ent[i] for i in keep]; made=np.array([made[i] for i in keep])
real=[list(k) for k,n in cnt.items() if n>=MIN]
say(f"rung of the {1<<G} with large tiles {fmt(list(std)).replace('#','W')}: {len(ent)} real games enter it so; the network makes the {1<<G} in {100*made.mean():.2f}% (loses {100*(1-made.mean()):.2f}%)")
def run(name,arrs,ot=96):
    ws=sum(1<<v for v in fam); pool=[]
    for a in arrs:
        for i in range(16):
            if a[i]==0: bb=list(a); bb[i]=1; pool.append(pack(bb)); break
    tag=f'lad{G}_{len(fam)}'; pf=f'{D}/{tag}_pool.bin'; np.array(pool,dtype=np.uint64).tofile(pf); qf=f'{D}/{tag}_probe.bin'; np.array(ent,dtype=np.uint64).tofile(qf); of=f'{D}/{tag}_vals.txt'
    if os.path.exists(of): os.remove(of)
    r=subprocess.run(['nice','taskset','-c','0-7',BLKU,str(G),pf,'--smin',str(ws),'--target',str(G),'--scap',str(ws+(1<<G)+ot),'--min','1','--hcap',str(((1<<G)+ot)//2),'--u16','--probe',qf,of],capture_output=True,text=True)
    V={int(l.split()[0],16):float(l.split()[1]) for l in open(of)}; vals=np.array([V.get(k,0.0) for k in ent])
    say(f"   {name:58s} {len(arrs):4d} arrangements: lost {100*(1-vals.mean()):6.2f}%")
top=list(std[0:4])
run('the large tiles never move',[list(std)])
run('top row fixed, the others as in real play',[a for a in real if a[0:4]==top])
run('every arrangement seen in real play',real)
