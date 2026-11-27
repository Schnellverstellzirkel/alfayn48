# setchg.py FILE_OLD FILE_NEW FLIPS: st13c's own mask (6th column group, index 4) old against new on each board; per game the
# visits where the new set is wider, narrower, disjoint or crossed; split by gained/lost.
import collections, sys
F={int(l.split()[0]):l.split()[1]=='0' for l in open(sys.argv[3])}
K=collections.defaultdict(collections.Counter)
for lo,ln in zip(open(sys.argv[1]),open(sys.argv[2])):
    a=lo.split(); b=ln.split(); o=a[13]; n=b[13]; g=int(a[1].split('_')[1])
    if o==n: continue
    om=set() if o=='-' else set(o); nm=set() if n=='-' else set(n)
    k='wider' if om<nm else ('narrower' if nm<om else ('disjoint' if not (om&nm) else 'crossed'))
    K[g][k]+=1
for side in (True,False):
    gs=[g for g in F if F[g]==side]
    print('gained' if side else 'lost', len(gs), 'games | games with one, visits:', {k: (sum(1 for g in gs if K[g][k]>0), sum(K[g][k] for g in gs)) for k in ('wider','narrower','disjoint','crossed')})
