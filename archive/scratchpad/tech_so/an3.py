# techniques agent A: board-level paired means of the three arms over the passes given; split by kind (single: only the 16384 moved)
import sys, collections, math
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; D=S+'/tech_so/a3'
kind=[l.strip() for l in open(S+'/tech_so/kind.txt')]
W={x: collections.defaultdict(list) for x in 'abc'}
for P in sys.argv[1:]:
    idx=[tuple(map(int,l.split())) for l in open(f'{D}/idx_p{P}.txt')]
    a=[int(l.split()[0]) for l in open(f'{D}/a_p{P}.out')]; b=[int(l.split()[0]) for l in open(f'{D}/b_p{P}.out')]
    cb={}
    for e in open(f'{D}/bands_p{P}.txt').read().split():
        band=int(e.split(':')[0]); cb[band]=iter([int(l.split()[0]) for l in open(f'{D}/c{band}_p{P}.out')])
    assert len(a)==len(idx)==len(b)
    for (k,band),x,y in zip(idx,a,b): W['a'][k].append(x); W['b'][k].append(y); W['c'][k].append(next(cb[band]))
def m(v): return sum(v)/len(v)
def rep(name, ks):
    n=len(ks); out=[]
    for arm in 'abc': out.append(f"{arm} {100*m([m(W[arm][k]) for k in ks]):.1f}%")
    for x in 'bc':
        d=[m(W[x][k])-m(W['a'][k]) for k in ks]; mu=m(d); se=math.sqrt(sum((v-mu)**2 for v in d)/(n-1)/n)
        out.append(f"{x} - a {100*mu:+.1f} +- {100*se:.1f}")
    print(f"{name} ({n} boards, {len(W['a'][ks[0]])} rollouts per arm): " + " | ".join(out))
ks=sorted(W['a']); rep('all', ks); rep('single (only the 16384 moves)', [k for k in ks if kind[k]=='single']); rep('shove (8192 or 4096 move too)', [k for k in ks if kind[k]=='shove'])
