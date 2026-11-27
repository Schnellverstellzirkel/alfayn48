import pickle, sys, collections, numpy as np
G=pickle.load(open(sys.argv[1],'rb'))
S=[g for g in G if g['sym']]
print(f"games at 30720: {len(G)}, with 16384 at (0,0) and 8192 at (0,1) after symmetry: {len(S)}")
def grp(g): return 'W' if g['won'] else ('D' if g['smax']<31744 else 'L')
cnt=collections.Counter(grp(g) for g in S); print("groups", dict(cnt))
def show(b): return ' / '.join(' '.join(f'{x:2d}' if x else ' .' for x in b[r*4:r*4+4]) for r in range(4))
# 1. entry shape: row 0 and the right part of row 1
for name,key in (('row 0',lambda b:tuple(b[:4])),('row 0 + row 1',lambda b:tuple(b[:8])),('row 1',lambda b:tuple(b[4:8]))):
    t=collections.defaultdict(collections.Counter)
    for g in S: t[key(g['entry'])][grp(g)]+=1
    print(f"== entry {name}: most common, share died in the build")
    for k,c in sorted(t.items(),key=lambda x:-sum(x[1].values()))[:8]:
        n=sum(c.values()); print(f"   {k}: n {n}  died {100*c['D']/n:.1f}%  won {100*c['W']/n:.1f}%")
# 2. moves by index among games still alive
print("== move direction at move t (share among games alive at t, D = died in the build, W = won)")
for t in range(12):
    row=[]
    for gname in 'DW':
        mv=[g['moves'][t] for g in S if grp(g)==gname and len(g['moves'])>t]
        c=collections.Counter(mv); n=len(mv)
        row.append(f"{gname} n {n:4d} " + ' '.join(f"{d} {100*c[d]/max(n,1):4.1f}" for d in 'LURD'))
    print(f"  t {t:2d}: " + ' | '.join(row))
# 3. spawn position in first 9 moves
print("== spawns in the first 9 moves: share by row, share of 4s")
for gname in 'DLW':
    sp=[s for g in S if grp(g)==gname for s in g['spawns'][:9] if s]
    r=collections.Counter(i//4 for i,v in sp); n=len(sp)
    print(f"  {gname}: n {n} rows " + ' '.join(f"{k}:{100*r[k]/n:.1f}" for k in range(4)) + f" | 4s {100*sum(v==2 for i,v in sp)/n:.1f}%")
# 4. disturbance of row 0 in the first 9 moves
print("== row 0 changed in the first 9 moves (other than the last cell)")
for gname in 'DLW':
    gg=[g for g in S if grp(g)==gname]; k=0
    for g in gg:
        r0=tuple(g['entry'][:3])
        if any(tuple(r[:3])!=r0 for r in g['row0'][:9]): k+=1
    print(f"  {gname}: {100*k/len(gg):.1f}% of {len(gg)}")
# 5. merges: largest merge in first 9 moves, and first index of a merge >= 6
print("== largest merge in the first 9 moves")
for gname in 'DLW':
    gg=[g for g in S if grp(g)==gname]; c=collections.Counter(max(g['merge'][:9] or [0]) for g in gg)
    print(f"  {gname}: " + ' '.join(f"{k}:{100*c[k]/len(gg):.0f}" for k in sorted(c)))
# 6. empties at entry and after 3, 6, 9 moves
print("== empty cells at t = 0, 3, 6, 9 (mean)")
for gname in 'DLW':
    gg=[g for g in S if grp(g)==gname]
    print(f"  {gname}: " + ' '.join(f"t{t} {np.mean([g['nb'][t].count(0) for g in gg if len(g['nb'])>t]):.2f}" for t in (0,3,6,9)))
print("== examples of died games: entry board and first 9 moves")
for g in [g for g in S if grp(g)=='D'][:10]:
    print("  ", show(g['entry']), '|', ''.join(g['moves'][:12]), '| moves left', g['nmoves_left'])
