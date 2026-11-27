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

def merges(c,a):
    # values created by the move (count in a above count in c)
    return tuple(sorted(v for v in range(2,15) for _ in range(max(0,a.count(v)-c.count(v)))))
games=0; cl=collections.defaultdict(lambda:[0,0.0]); ex=collections.defaultdict(list); tot=0.0
for s,e in zip(starts,ends):
    s=int(s); e=int(e); games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); fr=frame(c0)
        if fr is None: continue
        cc=turn(c0,fr)
        if cc[0:4]!=[14,13,12,11]: continue
        ts=sum(1<<x for x in cc if x)
        if ts>=32764: continue
        c=turn(c0,sy); nx=turn(cells(b[i+1]),sy); played=None
        for d in range(4):
            a=move(c,d)
            if a==c: continue
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or m[d]>m[played]): played=d
        if played is None: continue
        best=int(np.argmax(m)); r=v-m[played]
        if r<0.002: continue
        if moved(c,move(c,played)) or moved(c,move(c,best)): continue
        inv=[q for q in range(8) if turn(c,q)==c0][0]
        ap=turn(turn(move(c,played),inv),fr); ab=turn(turn(move(c,best),inv),fr)
        dp='LRUD'[[q for q in range(4) if move(cc,q)==ap][0]]; db='LRUD'[[q for q in range(4) if move(cc,q)==ab][0]]
        mp=merges(cc,ap); mb=merges(cc,ab); rung=building(cc)
        def mk(mm): return 'no merge' if not mm else ('merges into the chain tile' if max(mm)==rung else ('big merge' if max(mm)>=rung-2 else 'small merge'))
        row2p=ap[4:8]!=cc[4:8]; row2b=ab[4:8]!=cc[4:8]
        key=(f"network {dp} ({mk(mp)}{', moves row 2' if row2p else ''})", f"table {db} ({mk(mb)}{', moves row 2' if row2b else ''})")
        cl[key][0]+=1; cl[key][1]+=r; tot+=r; ex[key].append((r,cc,ab,ap,v,m[best],m[played],rung))
print(games,'games; quiet against quiet on the standard top row:',sum(x[0] for x in cl.values()),'moves,',round(100*tot/games,2),'wins per 100 games')
random.seed(7)
for key,(cnt,rg) in sorted(cl.items(),key=lambda x:-x[1][1])[:14]:
    print(f"{100*rg/games:5.2f} per 100 games, {cnt:5d} moves, mean {rg/cnt:.3f} | {key[0]} | {key[1]}")
for key,(cnt,rg) in sorted(cl.items(),key=lambda x:-x[1][1])[:5]:
    print('==',key); l=sorted(ex[key],key=lambda x:-x[0])
    for r,cc,ab,ap,v,mb_,mp_,rung in random.sample(l[:len(l)//4+1],min(4,len(l)//4+1)):
        print(f"  loss {r:.3f} (table {mb_:.3f}, network {mp_:.3f}), building the {1<<rung}")
        print('      board  ',fmt(cc)); print('      table  ',fmt(ab)); print('      network',fmt(ap))
