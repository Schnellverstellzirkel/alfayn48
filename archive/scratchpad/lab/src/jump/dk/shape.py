import sys, collections
W=3
def dec(h): return [(h>>(4*i))&15 for i in range(9)]
LINES=[[[k*W+c for c in range(W)] for k in range(W)],[[k*W+c for c in reversed(range(W))] for k in range(W)],
       [[r*W+k for r in range(W)] for k in range(W)],[[r*W+k for r in reversed(range(W))] for k in range(W)]]
def slide(c,d):
    o=c[:]
    for cells in LINES[d]:
        v=[c[i] for i in cells if c[i]]; r=[]; i=0
        while i<len(v):
            if i+1<len(v) and v[i]==v[i+1]: r.append(v[i]+1); i+=2
            else: r.append(v[i]); i+=1
        r+= [0]*(W-len(r))
        for j,ci in enumerate(cells): o[ci]=r[j]
    return o
CORN={0:(1,2,3,6),2:(1,0,5,8),6:(3,0,7,8),8:(5,2,7,6)}  # corner: (edge nb A, next along A, edge nb B, next along B)
def shape(c):
    order=sorted(range(9),key=lambda i:-c[i]); L=order[0]
    if c[L]==0 or L not in CORN: return 'loose'
    a,a2,b,b2=CORN[L]; s2,s3=order[1],order[2]
    if c[s2]==0: return 'other'
    if (s2==a and s3==a2) or (s2==b and s3==b2): return 'line'
    if s2 in (a,b) and s3 in (a,b,4): return 'block'
    if s2 in (a,b): return 'nb'   # second next to the big tile, third elsewhere
    return 'other'
def corner(c): L=max(range(9),key=lambda i:c[i]); return L in CORN
def am(v):
    b=None
    for d,x in enumerate(v):
        if x is None: continue
        if b is None or x>v[b]+1e-9: b=d
    return b
if __name__=="__main__":
  name={7:'build 128',6:'build 64',5:'build 32',4:'build 16'}
  f=sys.argv[1]; pl=sys.argv[2] if len(sys.argv)>2 else 'b'   # 'b' depth 8 of the dump, 'a' depth 4
  vis=collections.defaultdict(lambda: collections.defaultdict(float))
  cost=collections.defaultdict(lambda: collections.defaultdict(float))
  trans=collections.defaultdict(lambda: collections.defaultdict(float))
  for l in open(f):
      p=l.rstrip('\n').split('\t'); sg=int(p[1]); ma,mb,mo=float(p[3]),float(p[4]),float(p[5])
      mv=[None if p[6+6*d]=='NA' else [float(x) for x in p[6+6*d:12+6*d]] for d in range(4)]
      col=lambda j:[None if m is None else m[j] for m in mv]
      qs,qa,qb=col(0),col(1),col(2)
      c=dec(int(p[0],16)); sh=shape(c)
      for k,m in (('V*',mo),('d4',ma),('d8',mb)): vis[(sg,k)][sh]+=m; vis[(sg,k)]['_tot']+=m
      m=mb if pl=='b' else ma; a=am(qb if pl=='b' else qa); o=am(qs)
      if a is None or m==0: continue
      dq=qs[o]-qs[a]; cs=cost[sg]; cs['_tot']+=m*dq
      if dq<=1e-12: continue
      ka=corner(slide(c,a)); ko=corner(slide(c,o))
      cs[f'board {sh}']+=m*dq
      cs['both keep corner' if ka and ko else ('only V* keeps' if ko else ('only player keeps' if ka else 'neither'))]+=m*dq
      trans[sg][f"{shape(slide(c,a))} -> V* {shape(slide(c,o))}"]+=m*dq
  for sg in (7,6,5,4):
      print(f"== {name[sg]}: decision cost {100*cost[sg]['_tot']:.3f} pts")
      for k in ('V*','d4','d8'):
          v=vis[(sg,k)]; t=v['_tot']
          print(f"   visits {k}: {t:.2f}; shares " + ', '.join(f"{s} {v[s]/t:.2f}" for s in ('line','block','nb','other','loose')))
      for k,v in sorted(cost[sg].items(), key=lambda x:-x[1]):
          if k!='_tot': print(f"   cost {k}: {100*v:.3f}")
      print('   after the move, player -> V*: ' + '; '.join(f"{k} {100*v:.2f}" for k,v in sorted(trans[sg].items(), key=lambda x:-x[1])[:6]))
  