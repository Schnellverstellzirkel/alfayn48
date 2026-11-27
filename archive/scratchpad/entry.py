import sys
from collections import defaultdict
adj=lambda a,b: abs(a//3-b//3)+abs(a%3-b%3)==1
def feats(s):
    e=[int(c,16) for c in s]
    emp=e.count(0)
    pos={}
    for i,x in enumerate(e):
        if x>0: pos.setdefault(x,[]).append(i)
    dup=any(len(v)>1 for v in pos.values())
    # longest connected chain from the 256 downward
    L=0; cur=pos.get(8,[None])[0]
    for k in range(7,0,-1):
        nxt=[p for p in pos.get(k,[]) if adj(cur,p)]
        if not nxt: break
        cur=nxt[0]; L+=1
    corner=pos.get(8,[4])[0] in (0,2,6,8)
    return emp,dup,L,corner
for f in sys.argv[1:]:
    games=defaultdict(list)
    for l in open(f):
        g,st,s,o=l.split('\t')[:4]; games[g].append((s.zfill(9),int(o)))
    cnt=defaultdict(lambda:[0,0])
    for g,v in games.items():
        won=v[-1][1]
        for s,_ in v:
            e=[int(c,16) for c in s]
            if max(e)==8 and sum(1<<x for x in e if x>0)>=510:
                emp,dup,L,c=feats(s); k=('chain%d'%L, 'dup' if dup else 'distinct', 'empty%d'%emp, 'corner' if c else 'side')
                cnt[k][0]+=1; cnt[k][1]+=1-won; break
    n=sum(a for a,b in cnt.values()); print(f.split('/')[-1],'entries',n,'lost',sum(b for a,b in cnt.values()))
    for k,(a,b) in sorted(cnt.items(),key=lambda x:-x[1][0])[:8]: print('   %-40s share %.3f  lost %.1f%%'%(' '.join(k),a/n,100*b/a))
    # marginal by chain length
    m=defaultdict(lambda:[0,0])
    for k,(a,b) in cnt.items(): m[k[0]][0]+=a; m[k[0]][1]+=b
    print('   by chain: '+' | '.join('%s %.3f %.1f%%'%(k,a/n,100*b/a) for k,(a,b) in sorted(m.items())))
