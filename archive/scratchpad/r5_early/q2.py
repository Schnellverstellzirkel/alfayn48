#!/usr/bin/env python3
"""Q2: the games of the trace that die before the first 16384. Trace = u64 boards to move, a zero word after each game."""
import numpy as np, math, sys, collections
T='/mnt/steamlibrary/g2048math/pools/trace_f94_3ply_empty.bin'
LUCK='/home/amipo/workspace/Glass-of-water/g2048/eval/luck_f94_empty_trace.txt'
w=np.fromfile(T,dtype=np.uint64); z=np.flatnonzero(w==0); st=np.concatenate(([0],z[:-1]+1)); en=z
G=len(z); print('trace: %d words, %d games, %d boards'%(len(w),G,len(w)-G))
E=np.zeros((len(w),16),dtype=np.int8)
for i in range(16): E[:,i]=((w>>np.uint64(4*i))&np.uint64(15)).astype(np.int8)
S=np.where(E>0,1<<E.astype(np.int64),0).sum(1); MX=E.max(1)
corner=np.maximum.reduce([E[:,0],E[:,3],E[:,12],E[:,15]])
off=(corner<MX)                      # no largest tile on a corner
edgeidx=[0,1,2,3,4,7,8,11,12,13,14,15]; offedge=(E[:,edgeidx].max(1)<MX)   # the largest tile is on none of the 12 edge cells
gmax=np.array([MX[a:b].max() if b>a else 0 for a,b in zip(st,en)]); glen=en-st
lk=[l.split() for l in open(LUCK) if len(l.split())==71]
assert len(lk)==G; lm=np.array([int(p[2]) for p in lk]); le=np.array([int(p[1]) for p in lk]); lw=np.array([int(p[0]) for p in lk]); ls=np.array([int(p[-1]) for p in lk])
print('check against eval/luck_f94_empty_trace.txt: moves equal the boards of the trace in %d of %d games, reached-16384 flag agrees in %d'%((lm==glen).sum(),G,((gmax>=14)==(le==1)).sum()))
early=np.flatnonzero(gmax<14); ne=len(early)
print('games that die before the first 16384: %d of %d = %.2f%% +- %.2f | wins %d (%.2f%%)'%(ne,G,100*ne/G,100*math.sqrt(ne*(G-ne)/G)/G,lw.sum(),100*lw.mean()))
c=collections.Counter(int(min(ls[g]>>10,16)) for g in early); print('deaths before the first 16384 by band of the last tile sum:',' '.join('%d-%d:%d'%(b*1024,b*1024+1023,c[b]) for b in sorted(c)))
# ---------- moves
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def slide(l):
    t=[x for x in l if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
LINES=[[[4*r+c for c in range(4)] for r in range(4)],[[4*r+3-c for c in range(4)] for r in range(4)],[[4*r+c for r in range(4)] for c in range(4)],[[4*(3-r)+c for r in range(4)] for c in range(4)]]
DN=['left','right','up','down']
def move(c,d):
    o=list(c)
    for line in LINES[d]:
        s=slide([c[i] for i in line])
        for i,v in zip(line,s): o[i]=v
    return o
def legal(c): return [d for d in range(4) if move(c,d)!=c]
def nb(i):
    r,cc=divmod(i,4); o=[]
    if r>0:o.append(i-4)
    if r<3:o.append(i+4)
    if cc>0:o.append(i-1)
    if cc<3:o.append(i+1)
    return o
def dead(c): return all(c) and not legal(c)
def which(c,nxt):
    for d in range(4):
        m=move(c,d)
        if m==c: continue
        df=[i for i in range(16) if m[i]!=nxt[i]]
        if len(df)==1 and m[df[0]]==0 and nxt[df[0]] in (1,2): return d
    return -1
def fmt(e): return '.' if e==0 else str(1<<e)
def show(bs,labels):
    wd=5
    print('   '+'  |  '.join(l.ljust(4*wd-1)[:4*wd-1] for l in labels))
    for r in range(4): print('   '+'  |  '.join(' '.join(fmt(c[4*r+k]).rjust(wd-1) for k in range(4)) for c in bs))
def trapped(c):
    """a tile of 32 or less between two or more neighbours of 128 or more, or on a corner beside a neighbour of 512 or more"""
    o=[]
    for i in range(16):
        e=c[i]
        if e==0 or e>5: continue
        n=[c[j] for j in nb(i)]
        if sum(1 for x in n if x>=7)>=2 or (i in (0,3,12,15) and max(n)>=9): o.append((i,1<<e))
    return o
def pdeath(c):
    """for each legal move of board c: the chance that the spawn leaves a dead board"""
    o={}
    for d in legal(c):
        m=move(c,d); emp=[i for i in range(16) if m[i]==0]; p=0.0
        for i in emp:
            for t,pt in ((1,0.9),(2,0.1)):
                x=list(m); x[i]=t
                if dead(x): p+=pt/len(emp)
        o[DN[d]]=round(p,3)
    return o
def death_boards(c):
    o=[]
    for d in legal(c):
        m=move(c,d); emp=[i for i in range(16) if m[i]==0]
        if len(emp)!=1: continue
        for t in (1,2):
            x=list(m); x[emp[0]]=t
            if dead(x): o.append((d,emp[0],t,x))
    return o
print('\n==== the last 12 boards to move of each game that dies before the first 16384, oldest first; then the possible death boards')
print('(cell 0 is top left. The trace holds boards to move, so the dead board itself is not in the file: it is rebuilt from the last board.)')
rows=[]
for g in early:
    a,b=int(st[g]),int(en[g]); n=b-a; k0=max(a,b-12)
    bs=[cells(w[k]) for k in range(k0,b)]
    lg=[len(legal(c)) for c in bs]; em=[c.count(0) for c in bs]
    mv=[which(bs[i],bs[i+1]) for i in range(len(bs)-1)]
    offg=off[a:b]; # last index where the largest tile was on a corner
    oncorner=np.flatnonzero(~offg); lastcorner=(n-1-int(oncorner[-1])) if len(oncorner) else n
    offshare=float(offg.mean()); off12=int(offg[-12:].sum()); off100=float(offg[-100:].mean())
    L=bs[-1]; mx=max(L); db=death_boards(L)
    # the death board: if every candidate gives the same class it does not matter which one; take the candidates
    tr_last=trapped(L); tr_dead=sorted({t for d in db for t in trapped(d[3])})
    forced_last=lg[-1]==1; nforced=sum(1 for x in lg if x==1)
    # the largest tile on the dead board
    dead_off=[max(d[3][i] for i in (0,3,12,15))<max(d[3]) for d in db]
    # how many of the 8192 chain tiles: two largest tiles equal?
    cnt=collections.Counter(L); dup_big=[1<<e for e in sorted(cnt,reverse=True) if e>=8 and cnt[e]>=2]
    # classify (rules on the last board to move)
    pd=pdeath(L)
    if offg[-1] and lastcorner<=100: cls='A largest tile off its corner (left it %d moves before the end)'%lastcorner
    elif offg[-1]: cls='E early game, the largest tile was never held on a corner (as in every game below 2048)'
    elif tr_last: cls='B small tile trapped under or between large tiles'
    elif forced_last: cls='C board filled during a forced move'
    else: cls='D other: largest tile on its corner, the free cells filled with small tiles that do not merge'
    rows.append((g,n,int(S[b-1]),mx,cls,lastcorner,off12,off100,offshare,nforced,forced_last,tr_last,dup_big,len(db),lg[-1],pd,em[-1]))
    print('\ngame %d | %d moves | last tile sum to move %d (final %d) | largest tile %d | legal moves on the last 12 boards %s | empty cells %s'%(g,n,S[b-1],ls[g],1<<mx,lg,em))
    print('   moves played: %s then the last move'%' '.join(DN[m] if m>=0 else '?' for m in mv))
    show(bs,['-%d'%(len(bs)-1-i) for i in range(len(bs))])
    print('   largest tile off every corner: last board %s, %d of the last 12 boards, %.0f%% of the last 100, %.1f%% of the game | trapped small tiles on the last board (cell, tile): %s | equal large tiles: %s'%(bool(offg[-1]),off12,100*off100,100*offshare,tr_last,dup_big))
    if db:
        print('   possible death boards (%d): '%len(db)+'; '.join('%s + a %d on cell %d'%(DN[d],1<<t,i) for d,i,t,x in db))
        show([d[3] for d in db[:4]],['dead after '+DN[d[0]] for d in db[:4]])
    else: print('   no single move and spawn from the last board gives a dead board (check)')
    print('   chance of an immediate death for each legal move of the last board: %s'%pd)
    print('   class: '+cls)
print('\n==== summary of the %d early deaths'%ne)
print('game | moves | last sum | largest | moves since the largest tile was last on a corner | off-corner in last 12 | in last 100 | in the game | forced boards in last 12 | last move forced | class')
for r in sorted(rows,key=lambda r:r[2]): print('%4d | %5d | %5d | %5d | %5d | %2d | %3.0f%% | %5.1f%% | %d | %s | %s'%(r[0],r[1],r[2],1<<r[3],r[5],r[6],100*r[7],100*r[8],r[9],r[10],r[4]))
cc=collections.Counter(r[4][0] for r in rows); print('classes: A (largest tile left its corner in the last 100 moves) %d, B (trapped small tile, largest tile on its corner) %d, C (forced move) %d, D (other) %d, E (dies below 2048, largest tile never on a corner) %d'%(cc['A'],cc['B'],cc['C'],cc['D'],cc['E']))
print('legal moves on the last board to move:',dict(collections.Counter(r[14] for r in rows)),'| empty cells on it:',dict(collections.Counter(r[16] for r in rows)))
print('a trapped small tile on the last board, in any class: %d of %d | class A games that also have one: %d'%(sum(1 for r in rows if r[11]),ne,sum(1 for r in rows if r[11] and r[4][0]=='A')))
mn=[min(r[15].values()) for r in rows]; mxp=[max(r[15].values()) for r in rows]
print('chance of an immediate death on the last board: the safest legal move has 0 in %d games, the mean of the safest move is %.2f, of the most dangerous %.2f'%(sum(1 for x in mn if x==0),sum(mn)/ne,sum(mxp)/ne))
print('class by band of the last tile sum:')
for lo,hi in ((0,2048),(2048,8192),(8192,15360),(15360,16384),(16384,99999)):
    sub=[r for r in rows if lo<=r[2]<hi]; print('  %5d-%5d: %2d deaths | %s'%(lo,hi-1,len(sub),dict(collections.Counter(r[4][0] for r in sub))))
# ---------- share of moves with the largest tile off every corner, by band, early deaths against the other games
print('\n==== share of the boards to move where no largest tile is on a corner, by band of the tile sum (boards without a 16384 only)')
gid=np.repeat(np.arange(G),glen+1)[:len(w)]; real=(w!=0)&(MX<14); band=np.minimum(S>>10,16)
isearly=np.zeros(G,bool); isearly[early]=True
def ratio(mask,flag):
    x=np.bincount(gid[mask],minlength=G).astype(float); y=np.bincount(gid[mask],weights=flag[mask].astype(float),minlength=G)
    return x,y
def rs(x,y,sel):
    x=x[sel]; y=y[sel]; use=x>0; n=int(use.sum()); X=x.sum(); Y=y.sum()
    if X==0: return None
    r=Y/X; se=math.sqrt(((y-r*x)**2).sum()*(n/(n-1) if n>1 else 1))/X
    return n,int(X),r,se
print('band | early deaths: games, boards, share off-corner +- se (clustered by game) | other games: games, boards, share +- se | ratio | z')
tot={}
for b in list(range(17))+['all <16384','last 1024 before death / 15360-16383']:
    if b=='all <16384': m=real&(S<16384)
    elif isinstance(b,str): m=real&(S>=15360)&(S<16384)
    else: m=real&(band==b)
    x,y=ratio(m,off); e=rs(x,y,isearly); o=rs(x,y,~isearly)
    lab=('%5d-%5d'%(b*1024,b*1024+1023) if not isinstance(b,str) else b) if b!=16 else '16384+ (no 16384 tile yet)'
    if e is None: print('%s | no boards of early deaths | %4d %8d %6.2f%% +- %.2f'%(lab,o[0],o[1],100*o[2],100*o[3])); continue
    zz=(e[2]-o[2])/math.sqrt(e[3]**2+o[3]**2) if (e[3]>0 or o[3]>0) else float('nan')
    print('%s | %3d %7d %6.2f%% +- %5.2f | %4d %8d %6.2f%% +- %.2f | x%.1f | z=%+.1f'%(lab,e[0],e[1],100*e[2],100*e[3],o[0],o[1],100*o[2],100*o[3],e[2]/o[2] if o[2]>0 else float('nan'),zz))
# same with the stricter flag (largest tile on no edge cell)
x,y=ratio(real&(S<16384),offedge); e=rs(x,y,isearly); o=rs(x,y,~isearly)
print('largest tile on none of the 12 edge cells, all boards below 16384: early deaths %.3f%% +- %.3f, other games %.3f%% +- %.3f'%(100*e[2],100*e[3],100*o[2],100*o[3]))
# early deaths: before the last 100 moves, to separate cause from the death scene itself
m2=real.copy(); 
for g in early: m2[max(int(st[g]),int(en[g])-100):int(en[g])]=False
x,y=ratio(m2&(S<16384),off); e=rs(x,y,isearly); o=rs(x,y,~isearly)
print('all boards below 16384 without the last 100 boards of the early deaths: early deaths %.2f%% +- %.2f, other games %.2f%% +- %.2f'%(100*e[2],100*e[3],100*o[2],100*o[3]))
# hazard: the chance to die before the first 16384 given the largest tile is off the corner on a board, by band
print('\n==== share of the boards (to move) whose game dies before the first 16384, by where the largest tile is')
for lab,m in (('largest tile on a corner',real&(S<16384)&~off),('largest tile off every corner',real&(S<16384)&off),('largest tile on no edge cell',real&(S<16384)&offedge)):
    k=int(isearly[gid[m]].sum()); n=int(m.sum()); print('%s: %d boards, %.3f%% in games that die early | games with such a board: %d, of which die early %d'%(lab,n,100*k/n,len(np.unique(gid[m])),len(np.unique(gid[m&isearly[gid]]))))
# run lengths off corner
print('\n==== longest run of consecutive boards with the largest tile off every corner (boards below 16384), per game')
def longest(a):
    best=cur=0
    for v in a:
        cur=cur+1 if v else 0; best=max(best,cur)
    return best
lr=np.array([longest((off[a:b]&real[a:b]&(S[a:b]<16384)).tolist()) for a,b in zip(st,en)])
for th in (1,5,20,50,100,200):
    k=int((lr>=th).sum()); ke=int(((lr>=th)&isearly).sum()); print('run of %3d or more: %4d games, %2d die early = %.1f%% (games without: %.2f%%)'%(th,k,ke,100*ke/max(k,1),100*(ne-ke)/max(G-k,1)))

print('\n==== share of the boards with no largest tile on a corner, by the largest tile of the board (all games, boards without a 16384)')
for k in range(3,14):
    m=real&(MX==k); x,y=ratio(m,off); o=rs(x,y,np.ones(G,bool))
    if o: print('largest tile %5d: %8d boards, %6.2f%% +- %.2f off every corner'%(1<<k,o[1],100*o[2],100*o[3]))
