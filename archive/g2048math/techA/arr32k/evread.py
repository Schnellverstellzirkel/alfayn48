# evread.py DIR [SEEDS]: an envum arm against the base, per game, split by the table that took over after each veto (srclog code 12,
# last column = the deciding masked table). Non-vetoed games must equal the base bytes.
import sys, os, collections
D=sys.argv[1]; seeds=[int(x) for x in (sys.argv[2] if len(sys.argv)>2 else '1').split(',')]
TAB={'0':'sq8y','1':'uni8q','2':'st11k','3':'uni6x','4':'st13c','5':'st12i'}
B='/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_%d.out'
tot=collections.Counter(); cls=collections.defaultdict(collections.Counter); rows=[]
for s in seeds:
    base=open(B%s).read().splitlines()
    for f in (0,1000,2000,3000):
        o=f'{D}/s{s}_{f}.out'
        if not os.path.exists(o): continue
        arm=open(o).read().splitlines(); vt=collections.defaultdict(collections.Counter)
        for l in open(f'{D}/s{s}_{f}.src'):
            p=l.split()
            if p[4]=='12': vt[int(p[0])][TAB.get(p[5],p[5])]+=1
        for i,a in enumerate(arm):
            g=f+i; b=base[g]
            if g not in vt:
                tot['games without a veto']+=1
                if a!=b: tot['NO-VETO GAMES THAT DIFFER']+=1; print('differs without a veto',s,g)
                continue
            k='+'.join(sorted(vt[g])); bw=b.split()[0]=='1'; aw=a.split()[0]=='1'
            c=cls[k]; c['games']+=1; c['vetoes']+=sum(vt[g].values()); c['base wins']+=bw; c['arm wins']+=aw; c['gained']+=aw and not bw; c['lost']+=bw and not aw
            c['same bytes']+=a==b; rows.append((s,g,k,sum(vt[g].values()),int(bw),int(aw)))
for k,v in tot.items(): print(f'  {k}: {v}')
for k,c in sorted(cls.items()): print(f"  vetoes by {k}: {c['games']} games, {c['vetoes']} vetoes, base wins {c['base wins']}, arm wins {c['arm wins']}, gained {c['gained']}, lost {c['lost']}, same bytes {c['same bytes']}")
g=sum(c['gained'] for c in cls.values()); l=sum(c['lost'] for c in cls.values()); n=sum(c['games'] for c in cls.values())
print(f'  all vetoed games: {n}, gained {g}, lost {l}, net {g-l:+d} ({(g-l)/max(1,tot["games without a veto"]+n)*100:+.2f} points over {tot["games without a veto"]+n} games)')
open(f'{D}/vetoed.txt','w').write(''.join(f'{s} {g} {k} {n} {bw} {aw}\n' for s,g,k,n,bw,aw in rows))
