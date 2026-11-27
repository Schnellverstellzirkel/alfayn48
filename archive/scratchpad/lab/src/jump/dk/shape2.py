import sys, collections
sys.path.insert(0, sys.argv[0].rsplit('/',1)[0])
from shape import dec, slide, CORN, am, corner
name={7:'build 128',6:'build 64',5:'build 32',4:'build 16'}
INTO={0:(0,2),2:(1,2),6:(0,3),8:(1,3)}   # moves that push toward the corner (left/right, up/down)
def pat(c):
    order=sorted(range(9),key=lambda i:-c[i]); L=order[0]
    if L not in CORN: return 'loose'
    a,a2,b,b2=CORN[L]
    lab={a:'A',b:'B',4:'C',a2:'a',b2:'b'}
    s=''.join(lab.get(i,'x') for i in order[1:4] if c[i]>0)
    return s.replace('B','A',1) if False else s
def canon(s):  # A/B and a/b are mirror images: name the cell of the second tile A
    if s and s[0] in 'Bb': s=s.translate(str.maketrans('ABab','BAba'))
    return s
def mclass(c,d):
    L=max(range(9),key=lambda i:c[i])
    if L not in CORN: return 'loose'
    return 'into' if d in INTO[L] else 'away'
f=sys.argv[1]; pl=sys.argv[2]
cost=collections.defaultdict(lambda: collections.defaultdict(float)); vis=collections.defaultdict(lambda: collections.defaultdict(float))
mc=collections.defaultdict(lambda: collections.defaultdict(float))
for l in open(f):
    p=l.rstrip('\n').split('\t'); sg=int(p[1]); ma,mb,mo=float(p[3]),float(p[4]),float(p[5])
    mv=[None if p[6+6*d]=='NA' else [float(x) for x in p[6+6*d:12+6*d]] for d in range(4)]
    col=lambda j:[None if m is None else m[j] for m in mv]
    qs,qa,qb=col(0),col(1),col(2)
    c=dec(int(p[0],16)); pt=canon(pat(c))
    vis[sg][('V*',pt)]+=mo; vis[sg][('pl',pt)]+=mb if pl=='b' else ma
    m=mb if pl=='b' else ma; a=am(qb if pl=='b' else qa); o=am(qs)
    if a is None or m==0: continue
    dq=qs[o]-qs[a]
    if dq<=1e-12: continue
    cost[sg][(pt, canon(pat(slide(c,a))), canon(pat(slide(c,o))))]+=m*dq
    # second-tile axis: does the V* move and the player move push along the axis of the second tile?
    L=max(range(9),key=lambda i:c[i])
    mc[sg][(mclass(c,a), mclass(c,o))]+=m*dq
for sg in (6,5,4):
    tv=sum(v for (k,_),v in vis[sg].items() if k=='V*'); tp=sum(v for (k,_),v in vis[sg].items() if k=='pl')
    pts=sorted({p for _,p in vis[sg]}, key=lambda p:-(vis[sg][('V*',p)]/tv+vis[sg][('pl',p)]/tp))[:8]
    print(f"== {name[sg]}: patterns of the 2nd to 4th tiles (A = edge cell next to the corner, B = the other, C = centre, a/b = far edge cells, x = elsewhere)")
    print('   ' + '; '.join(f"{p}: V* {vis[sg][('V*',p)]/tv:.2f} player {vis[sg][('pl',p)]/tp:.2f}" for p in pts))
    tot=sum(cost[sg].values())
    print(f"   cost {100*tot:.2f}; top (board, after player move, after V* move): " + '; '.join(f"{k} {100*v:.2f}" for k,v in sorted(cost[sg].items(), key=lambda x:-x[1])[:6]))
    print('   by move class (player, V*): ' + '; '.join(f"{k} {100*v:.2f}" for k,v in sorted(mc[sg].items(), key=lambda x:-x[1])))
