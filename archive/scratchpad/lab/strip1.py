from oracle import *
import collections, sys
L='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab'
for G in (6,7):
    o=Oracle(f'{L}/s24_{G}',2,4,G); print(f'=== 2 by 4 strip under the large tiles, build the {1<<G} (three moves: left, right, up)')
    print(' value of the first tile by cell (a 2):',[round(o.val([1 if i==j else 0 for i in range(8)]),4) for j in range(8)])
    # the largest working tile alone on each cell
    for big in (G-1,G-2):
        print(f' a lone {1<<big} on each cell:',[round(o.val([big if i==j else 0 for i in range(8)]),4) for j in range(8)])
    # best and worst layouts of the three largest working tiles
    tiles=[G-1,G-2,G-3]; res=[]
    for pos in itertools.permutations(range(8),3):
        t=[0]*8
        for p,v in zip(pos,tiles): t[p]=v
        res.append((o.val(t),t))
    res.sort(key=lambda x:-x[0])
    print(f' the {1<<tiles[0]}, {1<<tiles[1]}, {1<<tiles[2]} alone on the strip, best layouts:'); [print('    %.4f  %s'%(v,o.fmt(t))) for v,t in res[:6]]
    print(' worst layouts:'); [print('    %.4f  %s'%(v,o.fmt(t))) for v,t in res[-4:]]
    # games with best play: how they end, what moves are used
    rng=random.Random(1); N=3000; wins=0; use=collections.Counter(); deaths=collections.Counter(); ex=[]; decl=0; tot=0; mergeavail=0
    for g in range(N):
        won,hist,last=o.play(rng); wins+=won
        for t,d in hist:
            use[d]+=1; mv=o.moves(t); tot+=1
            if any(x[3] for x in mv.values()):
                mergeavail+=1
                if not mv[d][3]: decl+=1
        if not won:
            top=last[0:4]; bot=last[4:8]
            kind='row lock: top row full, no pair, bottom row empty' if all(top) and not any(bot) else ('full board, no pair' if all(last) else 'other')
            deaths[kind]+=1
            if len(ex)<3: ex.append((kind,last,hist[-3:]))
    print(f' {N} games with best play: won {100*wins/N:.1f}% | moves used: '+', '.join(f'{k} {100*v/tot:.1f}%' for k,v in use.most_common())+f' | a merge was possible on {100*mergeavail/tot:.1f}% of the moves and best play declined it on {100*decl/max(mergeavail,1):.1f}% of those')
    print(' how the lost games end:',dict(deaths))
    for kind,last,h in ex:
        print('   ',kind,'|',' -> '.join(o.fmt(t)+' ['+d+']' for t,d in h),'->',o.fmt(last))
