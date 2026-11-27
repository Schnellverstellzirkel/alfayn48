# dvfires.py DIR BASEPATTERN SEEDS: every deathveto fire one by one (board, table, sum, the table's move, the safe move, death p),
# and the outcome of both arms per fired game; non-fired games must equal the base bytes.
import sys, os, glob, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import grid, tsum
D=sys.argv[1]; BP=sys.argv[2]; seeds=sys.argv[3].split(',')
TAB=['sq8y','uni8q','st11k','uni6x','st13c','st12i']; N='LRUD'
tot=collections.Counter()
for s in seeds:
    base=open(BP%s).read().splitlines()
    for o in sorted(glob.glob(f'{D}/s{s}_*.out')):
        f=int(o.split('_')[-1].split('.')[0]); arm=open(o).read().splitlines()
        fires=collections.defaultdict(list)
        for l in open(o.replace('.out','.log')):
            if l.startswith('deathveto '): p=l.split(); fires[int(p[1])].append(p)
            if l.startswith('tailguard '): p=l.split(); fires[int(p[1])].append(['tg',p[1],p[2],p[3],p[4],p[5]])
            if l.startswith('s3veto '): p=l.split(); fires[int(p[1])].append(['s3',p[1],p[2],p[3],p[6],p[5],p[4],p[9],p[7],p[8]])
            if l.startswith('deathvetoall '): p=l.split(); fires[int(p[1])].append(['all',p[1],p[2],p[3],'-1','-1',p[4],p[5]])
        for i,a in enumerate(arm):
            g=f+i; b=base[g]
            if g not in fires:
                tot['games without a fire']+=1
                if a!=b: tot['NON-FIRED GAMES THAT DIFFER']+=1; print('DIFFERS WITHOUT A FIRE',s,g)
                continue
            bw=b.split()[0]=='1'; aw=a.split()[0]=='1'; tot['fired games']+=1; tot['fires']+=len(fires[g]); tot['gained']+=aw and not bw; tot['lost']+=bw and not aw
            tot['base wins']+=bw; tot['arm wins']+=aw
            print(f'== seed {s} game {g}: base {"won" if bw else "lost"} (final sum {b.split()[3]}), arm {"won" if aw else "lost"} (final sum {a.split()[3]})')
            for p in fires[g]:
                bb=int(p[3],16)
                if p[0]=='tg':
                    print(f'   move {p[2]} sum {tsum(bb)} tailguard -> {N[int(p[4])]} (tail at path index {p[5]}) | {grid(bb).replace(chr(10)," / ")}'); continue
                if p[0]=='s3':
                    code=int(p[5]); src={0:'search',5:'frame',6:'envelope',1:'table',2:'table',3:'table',4:'relabelled',7:'other'}.get(code,str(code))
                    if code in (1,2,3): src+=' '+TAB[int(p[4])]
                    print(f'   move {p[2]} sum {tsum(bb)} chooser {src} (code {code}) | S2 played {p[8]} best {p[9]}, next-spawn death {p[7]} -> {N[int(p[6])]} | {grid(bb).replace(chr(10)," / ")}')
                    continue
                src=TAB[int(p[4])]+' its move '+N[int(p[5])] if p[0]!='all' else 'other chooser (code 14)'
                print(f'   move {p[2]} sum {tsum(bb)} {src} (dies {p[7]}) -> safe {N[int(p[6])]} | {grid(bb).replace(chr(10)," / ")}')
for k,v in tot.items(): print(f'  {k}: {v}')
