# skread.py DIR [SEEDS] : the slotkeep arm against the base, per game. Fired games = games with srclog code 11.
# Non-fired games must equal the base bytes. Prints fires, fired games, base and arm wins on the fired games.
import sys, os, collections
CODE=sys.argv[3] if len(sys.argv)>3 else '13'
D=sys.argv[1]; seeds=[int(x) for x in (sys.argv[2] if len(sys.argv)>2 else '1').split(',')]
B='/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_%d.out'
tot=collections.Counter(); per=[]
for s in seeds:
    base=open(B%s).read().splitlines()
    for f in (0,1000,2000,3000):
        o=f'{D}/s{s}_{f}.out'
        if not os.path.exists(o): continue
        arm=open(o).read().splitlines(); fires=collections.Counter()
        for l in open(f'{D}/s{s}_{f}.src'):
            p=l.split()
            if len(p)>=5 and p[4]==CODE: fires[int(p[0])]+=1
        for i,a in enumerate(arm):
            g=f+i; b=base[g]; fz=fires.get(g,0)
            if fz==0:
                tot['games without a fire']+=1
                if a!=b: tot['NON-FIRED GAMES THAT DIFFER']+=1; print('differs without a fire',s,g)
            else:
                tot['fired games']+=1; tot['fires']+=fz; bw=b.split()[0]=='1'; aw=a.split()[0]=='1'
                tot['base wins on fired games']+=bw; tot['arm wins on fired games']+=aw
                tot['gained']+=aw and not bw; tot['lost']+=bw and not aw; per.append((s,g,fz,int(bw),int(aw)))
for k,v in tot.items(): print(f'  {k}: {v}')
open(f'{D}/fired.txt','w').write(''.join(f'{s} {g} {fz} {bw} {aw}\n' for s,g,fz,bw,aw in per))
