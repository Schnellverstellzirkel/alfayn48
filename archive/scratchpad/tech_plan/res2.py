import collections
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_plan/'
v={int(a):float(b) for a,b in (l.split() for l in open(D+'t8_0.78.txt'))}
acc=collections.defaultdict(lambda:[0.0,0.0,0,'',''])
for l in open(D+'meta2.txt'):
    k,pi,fam,p,b=l.split(); a=acc[int(pi)]; a[1]+=float(p); a[3]=fam; a[4]=b
    if int(k) in v: a[0]+=float(p)*v[int(k)]; a[2]+=1
def grid(h):
    b=int(h,16); c=[(b>>(4*i))&15 for i in range(16)]; return ' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in c[r*4:r*4+4]) for r in range(3))
for fam in ('row','block','other'):
    L=sorted([(a[0]/a[1],a[4]) for a in acc.values() if a[3]==fam], reverse=True)
    if not L: continue
    print(f"{fam}: {len(L)} placements, best {L[0][0]:.4f}, median {L[len(L)//2][0]:.4f}")
    for val,h in L[:3]: print(f"   {val:.4f}  {grid(h)}")
