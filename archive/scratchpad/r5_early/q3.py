#!/usr/bin/env python3
"""Q3: the relabel matrix of eval/entry.txt (tag f94) and the layouts of the four board sets pools/entry_X.bin."""
import re, math, numpy as np, collections
G='/home/amipo/workspace/Glass-of-water/g2048/'; P='/mnt/steamlibrary/g2048math/pools/'
XS=[24576,28672,30720,31744]
M={}
for l in open(G+'eval/entry.txt'):
    m=re.match(r'(\S+) \| boards of the crossing (\d+) played as the crossing (\d+) \| (\d+) games \| die before \d+: ([\d.]+)% \+- ([\d.]+) \| die before \d+: ([\d.]+)% \+- ([\d.]+)',l)
    if m and m.group(1)=='f94': M[(int(m.group(2)),int(m.group(3)))]=(int(m.group(4)),float(m.group(5)),float(m.group(7)))
def se(p,n): return 100*math.sqrt(p/100*(1-p/100)/n)
for idx,name in ((2,'die before Y + 256'),(1,'die before Y (before the tile sum passes the crossing)')):
    print('== f94, 3-ply, no frames | %s, %% of games +- se | rows: boards of the crossing X, columns: played with the labels of the crossing Y'%name)
    print('boards X \\ labels Y |'+' |'.join('%14d'%y for y in XS)+' | games | deaths (counts)')
    for x in XS:
        print('%18d |'%x+' |'.join('  %5.2f +- %.2f'%(M[(x,y)][idx],se(M[(x,y)][idx],M[(x,y)][0])) for y in XS)+' | %d | %s'%(M[(x,XS[0])][0],' '.join(str(round(M[(x,y)][idx]*M[(x,y)][0]/100)) for y in XS)))
    print('column tests (same labels, four board sets): each row against the pooled other three rows')
    for y in XS:
        ks={x:round(M[(x,y)][idx]*M[(x,y)][0]/100) for x in XS}; ns={x:M[(x,y)][0] for x in XS}
        K=sum(ks.values()); N=sum(ns.values()); p0=K/N; chi=sum((ks[x]-ns[x]*p0)**2/(ns[x]*p0*(1-p0)) for x in XS)
        out=[]
        for x in XS:
            p=ks[x]/ns[x]; ko=K-ks[x]; no=N-ns[x]; po=ko/no; pp=K/N; z=(p-po)/math.sqrt(pp*(1-pp)*(1/ns[x]+1/no)); out.append('X=%d: %.2f%% vs %.2f%% ratio %.2f z=%+.1f'%(x,100*p,100*po,p/po if po else float('nan'),z))
        print('  labels %d: chi2(3 dof)=%.1f | '%(y,chi)+' | '.join(out))
    print('row tests (same boards, four label sets): each column against the pooled other three')
    for x in XS:
        ks={y:round(M[(x,y)][idx]*M[(x,y)][0]/100) for y in XS}; n=M[(x,XS[0])][0]; out=[]
        for y in XS:
            p=ks[y]/n; po=(sum(ks.values())-ks[y])/(3*n); pp=sum(ks.values())/(4*n); z=(p-po)/math.sqrt(pp*(1-pp)*(1/n+1/(3*n))); out.append('Y=%d: %.2f%% vs %.2f%% z=%+.1f'%(y,100*p,100*po,z))
        print('  boards %d: '%x+' | '.join(out))
    # additive fit on the logit scale: board effect + label effect, residuals in se
    import itertools
    L={k:math.log((v[idx]/100+1e-9)/(1-v[idx]/100)) for k,v in M.items()}; mu=sum(L.values())/16
    r={x:sum(L[(x,y)] for y in XS)/4-mu for x in XS}; c={y:sum(L[(x,y)] for x in XS)/4-mu for y in XS}
    print('fit logit(death) = board effect + label effect: board effects (as a factor on the odds) '+' '.join('%d: x%.2f'%(x,math.exp(r[x])) for x in XS)+' | label effects '+' '.join('%d: x%.2f'%(y,math.exp(c[y])) for y in XS))
    print('cells that differ from the additive fit by more than 2 se:')
    for x in XS:
        for y in XS:
            n=M[(x,y)][0]; p=M[(x,y)][idx]/100; fit=1/(1+math.exp(-(mu+r[x]+c[y]))); s=math.sqrt(fit*(1-fit)/n); z=(p-fit)/s
            if abs(z)>2: print('   boards %d as %d: %.2f%% observed, %.2f%% fitted, z=%+.1f'%(x,y,100*p,100*fit,z))
    print()
# ---------------- layouts of the board sets
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
print('== the four board sets (pools/entry_X.bin): boards in the one most frequent placement of the tiles of 128 and more')
for x in XS:
    a=np.fromfile(P+'entry_%d.bin'%x,dtype=np.uint64); C=np.array([cells(b) for b in a]); S=np.where(C>0,1<<C.astype(np.int64),0).sum(1)
    print('\nboards of the crossing %d: %d boards | tile sum %d to %d (mean %.0f) | tiles on the board %.2f | empty cells %.2f'%(x,len(a),S.min(),S.max(),S.mean(),(C>0).sum(1).mean(),(C==0).sum(1).mean()))
    plc=collections.Counter(tuple(int(v) if v>=7 else 0 for v in c) for c in C); top=plc.most_common(1)[0]
    print('  placement of the tiles of 128 and more (%d of %d boards):'%(top[1],len(a)))
    for r in range(4): print('     '+' '.join(('%5d'%(1<<v) if v else '    .') for v in top[0][4*r:4*r+4]))
    # where the 5th, 6th and 7th largest tiles sit
    for k in (5,6,7,8):
        pos=collections.Counter()
        for c in C:
            order=sorted(range(16),key=lambda i:(-c[i],i)); i=order[k-1]; pos[(i//4,i%4,1<<int(c[i]))]+=1
        print('  the %dth largest tile: '%k+', '.join('row %d col %d (a %d) %.1f%%'%(p[0]+1,p[1]+1,p[2],100*n/len(a)) for p,n in pos.most_common(4)))
    print('  mean exponent by cell (0 = empty) and share of boards where the cell is empty:')
    for r in range(4): print('     '+' '.join('%5.2f'%C[:,4*r+k].mean() for k in range(4))+'     |  '+' '.join('%4.0f%%'%(100*(C[:,4*r+k]==0).mean()) for k in range(4)))
    # second row order: the cell under the largest tile and the cell under the smallest tile of the top row
    under_big=C[:,4]; under_small=C[:,7]
    print('  second row: under the 16384 (col 1) the tile is 512 in %.1f%%, under the 4th tile of the top row (col 4) it is 512 in %.1f%% | cell row 2 col 1 empty or below 128 in %.1f%%, row 2 col 4 empty or below 128 in %.1f%%'%(100*(under_big==9).mean(),100*(under_small==9).mean(),100*(under_big<7).mean(),100*(under_small<7).mean()))
    small=C.copy(); small[small>=7]=0
    print('  tiles below 128: %.2f per board, their sum %.1f | a 64 on the board in %.1f%% | the open cell of the second row holds: %s'%((small>0).sum(1).mean(),np.where(small>0,1<<small.astype(np.int64),0).sum(1).mean(),100*(C==6).any(1).mean(),dict(collections.Counter((1<<int(v)) if v else 0 for v in (C[:,7] if top[0][7]==0 else C[:,4])).most_common(6))))
