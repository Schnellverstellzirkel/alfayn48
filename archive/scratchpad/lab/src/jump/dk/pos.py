import sys, collections
sys.path.insert(0, sys.argv[0].rsplit('/',1)[0])
from shape import dec, CORN
name={107:'stage 128',106:'stage 64',105:'stage 32',7:'build 128',6:'build 64',5:'build 32',4:'build 16'}
def cls(c):
    o=sorted(range(9),key=lambda i:-c[i]); L,S=o[0],o[1]
    adj=lambda a,b: abs(a//3-b//3)+abs(a%3-b%3)==1
    if L in CORN: return 'big in corner, 2nd next to it' if adj(L,S) else 'big in corner, 2nd apart'
    if L==4: return 'big in centre'
    return 'big on edge, 2nd in the corner next to it' if (S in CORN and adj(L,S)) else 'big on edge, other'
V=collections.defaultdict(lambda: collections.defaultdict(float))
for f in sys.argv[1:]:
    for l in open(f):
        p=l.split('\t',6); sg=int(p[1]); mb,mo=float(p[4]),float(p[5]); k=cls(dec(int(p[0],16)))
        V[(sg,'V*')][k]+=mo; V[(sg,'d8')][k]+=mb
keys=['big in corner, 2nd next to it','big in corner, 2nd apart','big on edge, 2nd in the corner next to it','big on edge, other','big in centre']
print('segment / player: ' + ' | '.join(keys))
for sg in (106,107,7,6,5,4):
    for pl in ('V*','d8'):
        v=V[(sg,pl)]; t=sum(v.values())
        if t: print(f"{name[sg]:10} {pl:3}: " + ' | '.join(f"{v[k]/t:.2f}" for k in keys))
