# s3sum.py FIRES: summary of a dvfires.py listing of the s3veto arm: per chooser and kind of the game's first fire (next = the played
# move dies on the next spawn, later = on the second), fired games, gained and lost; then the gained and lost games one per line.
import sys, re, collections
G=[]; cur=None
for l in open(sys.argv[1]):
    m=re.match(r'== seed (\d+) game (\d+): base (\w+) \(final sum (\d+)\), arm (\w+) \(final sum (\d+)\)',l)
    if m: cur=dict(seed=m[1],game=m[2],base=m[3],bsum=m[4],arm=m[5],asum=m[6],fires=[]); G.append(cur); continue
    m=re.match(r'\s+move (\d+) sum (\d+) chooser (.+?) \(code (\d+)\) \| S2 played ([\d.]+) best ([\d.]+), next-spawn death ([\d.]+) -> (\w) \| (.*)',l)
    if m and cur: cur['fires'].append(dict(move=m[1],sum=int(m[2]),ch=m[3],s2=m[5],best=m[6],pd=float(m[7]),new=m[8],board=m[9]))
C=collections.defaultdict(lambda:[0,0,0])
for g in G:
    f=g['fires'][0]; k=(f['ch'], 'next' if f['pd']>=0.5 else 'later'); C[k][0]+=1
    C[k][1]+=g['base']=='lost' and g['arm']=='won'; C[k][2]+=g['base']=='won' and g['arm']=='lost'
print('first fire: chooser, kind | fired games, gained, lost')
for k in sorted(C,key=lambda k:-C[k][0]): print(f'   {k[0]:18s} {k[1]:5s} | {C[k][0]:3d} {C[k][1]:3d} {C[k][2]:3d}')
T=[sum(C[k][i] for k in C) for i in range(3)]; print('   total', T)
for tag,cond in (('GAINED',lambda g:g['base']=='lost' and g['arm']=='won'),('LOST',lambda g:g['base']=='won' and g['arm']=='lost')):
    print(tag)
    for g in G:
        if not cond(g): continue
        fs='; '.join(f"{f['sum']} {f['ch']} S2 {f['s2']}->{f['best']} {'next' if f['pd']>=0.5 else 'later'} -> {f['new']}" for f in g['fires'])
        print(f"   {g['seed']}/{g['game']} (base end {g['bsum']}, arm end {g['asum']}): {fs}")
