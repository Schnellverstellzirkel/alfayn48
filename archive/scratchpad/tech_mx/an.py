# techniques agent A: board-level paired gain of the record player's move (theirs minus ours), over passes; split by what their move does
import sys, re, collections, math
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_mx'
def ex(b): return [(b>>(4*i))&15 for i in range(16)]
ours=[l.split() for l in open(D+'/boards.txt')]
mx=[re.findall(r'[0-9a-f]{16}', l) for l in open(D+'/mxout.txt') if re.search(r'[0-9a-f]{16} [0-9a-f]{16}', l)]
O=collections.defaultdict(list); T=collections.defaultdict(list)
for P in sys.argv[1:]:
    idx=[int(l) for l in open(f'{D}/idx_p{P}.txt')]; o=[int(l.split()[0]) for l in open(f'{D}/o_p{P}.out')]; t=[int(l.split()[0]) for l in open(f'{D}/t_p{P}.out')]
    assert len(idx)==len(o)==len(t)
    for k,a,b in zip(idx,o,t): O[k].append(a); T[k].append(b)
def kind(k):
    b=ex(int(ours[k][3],16)); xt=ex(int(mx[k][1],16))
    if xt.index(14)!=b.index(14): return 'moves the 16384'
    if any(xt[i]!=b[i] and b[i]>=11 for i in range(16)): return 'moves another chain tile'
    return 'leaves the chain'
m=lambda v: sum(v)/len(v)
def rep(name, ks):
    if len(ks)<2: return
    d=[m(T[k])-m(O[k]) for k in ks]; mu=m(d); se=math.sqrt(sum((x-mu)**2 for x in d)/(len(d)-1)/len(d))
    print(f"{name}: {len(ks)} boards | ours {100*m([m(O[k]) for k in ks]):.1f}% | theirs {100*m([m(T[k]) for k in ks]):.1f}% | theirs - ours {100*mu:+.2f} +- {100*se:.2f}")
ks=sorted(O); rep('all differing', ks)
for kd in ('leaves the chain','moves another chain tile','moves the 16384'): rep(kd, [k for k in ks if kind(k)==kd])
# boards where their move is better by a clear margin
good=[k for k in ks if kind(k)=='leaves the chain' and m(T[k])-m(O[k])>=0.3]; print(len(good),'boards where their chain-keeping move gains 30 points or more (10 rollouts each, noisy)')
