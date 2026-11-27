# gambitmiss.py VALS: the network's games against the exact table, by gambit.
# A move is loud when it displaces a tile of 1024 or more; a gambit is named by which large tiles it displaces (frame: 14 in the
# corner, 13 next to it in the top row). Declined = the table's best move is loud and the network played a quiet move.
# Unsound = the network played loud and a quiet move was better. Regret in wins per 100 games.
import numpy as np, sys, collections, random
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
src=open(S+'/regret.py').read().split("NAME='LRUD'")[0].replace("G=int(sys.argv[1]); vals=sys.argv[2]; show=int(sys.argv[3]) if len(sys.argv)>3 else 0","vals=sys.argv[1]")
exec(src)
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return s
    return None
def building(c):
    for v in range(14,0,-1):
        if c.count(v)!=1: return v
    return 0
def moved(c,a): return tuple(x for x in range(10,15) if c.count(x)==1 and a.count(x)==1 and c.index(x)!=a.index(x))
def name(c,a,fr,sy):
    # c, a in the table's turned frame; convert to the standard frame for the name
    inv=[q for q in range(8) if turn(turn([i for i in range(16)],sy),q)==[i for i in range(16)]][0]
    c0=turn(c,inv); a0=turn(a,inv); cc=turn(c0,fr); aa=turn(a0,fr); mv=moved(cc,aa)
    d=[k for k in range(4) if move(cc,k)==aa]; d='LRUD'[d[0]] if d else '?'
    std=cc[0:4]==[14,13,12,11]
    if not std: return 'top row already broken, '+d
    if mv==(10,) and d in 'LR': return 'second-row slide'
    if 14 in mv and len(mv)<=2 and d=='D': return 'corner drop (16384 leaves the corner)'
    if mv==(11,) and d=='D': return '2048 drop (far column)'
    if len(mv)>=4 and d=='D': return 'row drop (whole top row)'
    if d in 'LR' and 14 in mv: return 'top-row slide'
    return 'other '+d+' '+str(mv)
games=0; dec=collections.defaultdict(lambda:[0,0.0]); uns=collections.defaultdict(lambda:[0,0.0]); both=collections.defaultdict(lambda:[0,0.0]); qq=[0,0.0]
ex=collections.defaultdict(list); nmoves=0; okloud=collections.Counter()
for s,e in zip(starts,ends):
    s=int(s); e=int(e); games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); fr=frame(c0)
        if fr is None: continue
        c=turn(c0,sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        ts=sum(1<<x for x in c if x)
        if ts>=32764: continue
        nmoves+=1; best=int(np.argmax(m)); r=v-m[played]
        lp=bool(moved(c,move(c,played))); lb=bool(moved(c,move(c,best)))
        if lp and r<1e-9: okloud[name(c,move(c,played),fr,sy)]+=1
        if r<0.002: continue
        if lb and not lp: n=name(c,move(c,best),fr,sy); dec[n][0]+=1; dec[n][1]+=r; ex[('declined',n)].append((r,c0,fr,best,played,v,m,sy))
        elif lp and not lb: n=name(c,move(c,played),fr,sy); uns[n][0]+=1; uns[n][1]+=r; ex[('unsound',n)].append((r,c0,fr,best,played,v,m,sy))
        elif lp and lb: n=name(c,move(c,played),fr,sy)+' instead of '+name(c,move(c,best),fr,sy); both[n][0]+=1; both[n][1]+=r
        else: qq[0]+=1; qq[1]+=r
print(games,'games,',nmoves,'moves scored before the last squeeze (tile sum under 32764)')
print('loud moves the network played that the table also plays (no loss):',sorted(okloud.items(),key=lambda x:-x[1]))
tot=qq[1]+sum(x[1] for x in dec.values())+sum(x[1] for x in uns.values())+sum(x[1] for x in both.values())
print(f"loss per 100 games: total {100*tot/games:.2f}; quiet against quiet {100*qq[1]/games:.2f} on {qq[0]} moves")
for lab,dd in (('DECLINED (table plays the gambit, network stays quiet)',dec),('UNSOUND (network plays it, a quiet move was better)',uns),('WRONG ONE (both loud)',both)):
    print(lab)
    for n,(cnt,rg) in sorted(dd.items(),key=lambda x:-x[1][1])[:8]: print(f"   {n:55s} {cnt:5d} moves, {100*rg/games:.2f} wins per 100 games, mean loss {rg/cnt:.3f}")
random.seed(5)
for key in sorted(ex,key=lambda k:-sum(x[0] for x in ex[k]))[:6]:
    print('==',key)
    l=sorted(ex[key],key=lambda x:-x[0]); 
    for r,c0,fr,best,played,v,m,sy in l[:2]+random.sample(l[2:],min(3,max(0,len(l)-2))):
        cc=turn(c0,fr); ct=turn(c0,sy); inv=[q for q in range(8) if turn(ct,q)==c0][0]
        ab=turn(turn(move(ct,best),inv),fr); ap=turn(turn(move(ct,played),inv),fr)
        print(f"  loss {r:.3f}: table move worth {m[best]:.3f}, network move worth {m[played]:.3f}, building the {1<<building(cc)}")
        print('      board  ',fmt(cc)); print('      table  ',fmt(ab)); print('      network',fmt(ap))
