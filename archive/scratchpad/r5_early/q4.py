#!/usr/bin/env python3
"""Q4: the regret audit file eval/luck_regret_all55.txt. One line per game (luck format), game i starts from pool row i of
pools/regret_all55.bin; pools/regret_all55.npz maps pool rows to (board, move, repetition) and holds the boards and the chosen moves."""
import numpy as np, math, os, sys, collections
G='/home/amipo/workspace/Glass-of-water/g2048/'; P='/mnt/steamlibrary/g2048math/pools/'; OUT=os.path.dirname(os.path.abspath(__file__))+'/'
Z=np.load(P+'regret_all55.npz'); rows,boards,chosen=Z['rows'],Z['boards'],Z['chosen']; pool=np.fromfile(P+'regret_all55.bin',dtype=np.uint64)
cache=OUT+'q4_luck.npy'
if os.path.exists(cache): Dm=np.load(cache)
else: Dm=np.loadtxt(G+'eval/luck_regret_all55.txt',ndmin=2,dtype=np.float32); np.save(cache,Dm)
n=len(Dm); print('file: %d lines, %d columns (won, reached-16384 flag, moves, score, 33 luck sums, 33 relative luck sums, last tile sum) | pool rows %d | boards %d | (board, move) pairs %d | repetitions per pair %s'%(n,Dm.shape[1],len(pool),len(boards),len(np.unique(rows[:,0]*4+rows[:,1])),np.unique(np.bincount(rows[:,0]*4+rows[:,1])[np.bincount(rows[:,0]*4+rows[:,1])>0])))
assert n==len(rows)==len(pool)
won=Dm[:,0].astype(np.float64); NBD=33; L=Dm[:,4:4+NBD].astype(np.float64)
def cells(b): return [(int(b)>>(4*i))&15 for i in range(16)]
def tsum(c): return sum(1<<e for e in c if e)
def overdue(c):
    have=set(c); ts=tsum(c)
    if 14 not in have or 15 in have: return False
    if ts>=32768: return True
    h=13
    while h>0 and h in have: h-=1
    if h==0: return False
    return ts>=sum(1<<e for e in c if e>h)+(1<<h)
BC=[cells(b) for b in boards]; TS=np.array([tsum(c) for c in BC]); OD=np.array([overdue(c) for c in BC])
print('the 300 boards: tile sum %d to %d, median %d | overdue (net::overdue rule) %d of 300 | largest tile 16384 in %d, 32768 in %d'%(TS.min(),TS.max(),np.median(TS),OD.sum(),sum(1 for c in BC if max(c)==14),sum(1 for c in BC if max(c)==15)))
print('boards by band of the tile sum:',dict(sorted(collections.Counter(int(t)>>10<<10 for t in TS).items())))
print('all games: %d wins of %d = %.2f%%'%(won.sum(),n,100*won.mean()))
# luck-adjusted outcome: cross-fitted ridge on the luck sums in bands of 2048, as runs/luckfit.py --line, with the pair means removed from the fit
pid=rows[:,0]*4+rows[:,1]; K=8
def merge(X,m): return np.stack([X[:,i:i+m].sum(1) for i in range(0,X.shape[1],m)],1)
X=merge(L,2); X=X[:,X.std(0)>0]; X=X/X.std(0)
pm=np.zeros(pid.max()+1); cnt=np.bincount(pid,minlength=pid.max()+1).astype(float); pm[cnt>0]=np.bincount(pid,weights=won,minlength=pid.max()+1)[cnt>0]/cnt[cnt>0]
Zc=won-pm[pid]                      # outcome minus the mean of its pair: the fit sees only the within-pair variation
fold=rows[:,2]%K; Y=np.empty(n)
for k in range(K):
    tr,te=fold!=k,fold==k
    A=X[tr]; b=np.linalg.solve(A.T@A+1e-2*tr.sum()*np.eye(X.shape[1]),A.T@Zc[tr]); Y[te]=won[te]-X[te]@b
print('luck adjustment (bands of 2048, ridge 0.01, 8 folds by repetition): within-pair variance of the outcome %.4f, of the adjusted outcome %.4f, variance ratio %.2f | mean of the adjusted outcome %.2f%%'%(np.mean((won-pm[pid])**2),np.mean((Y-(np.bincount(pid,weights=Y,minlength=len(pm))/np.maximum(cnt,1))[pid])**2),np.mean((won-pm[pid])**2)/np.mean((Y-(np.bincount(pid,weights=Y,minlength=len(pm))/np.maximum(cnt,1))[pid])**2),100*Y.mean()))
DN=['left','right','up','down']
# the table
T=[]   # board index, move, chosen?, n, wins, p, se, padj, seadj, tile sum, even-half p, odd-half p (plain and adjusted)
for bi in range(len(boards)):
    for d in np.unique(rows[rows[:,0]==bi,1]):
        m=(rows[:,0]==bi)&(rows[:,1]==d); k=int(won[m].sum()); nn=int(m.sum()); p=k/nn; se=math.sqrt(max(p*(1-p),(0.5/nn)*(1-0.5/nn))/nn)
        y=Y[m]; ev=rows[m,2]%2==0
        T.append((bi,int(d),int(d==chosen[bi]),nn,k,p,se,y.mean(),y.std(ddof=1)/math.sqrt(nn),int(TS[bi]),won[m][ev].mean(),won[m][~ev].mean(),y[ev].mean(),y[~ev].mean()))
T=np.array(T,dtype=float)
with open(OUT+'q4_table.tsv','w') as f:
    f.write('board_index\tboard_hex\tboard_rows\ttile_sum\toverdue\tmove\tchosen\tgames\twins\twin_rate\tse\twin_rate_luck_adjusted\tse_adjusted\n')
    for t in T:
        bi=int(t[0]); c=BC[bi]; f.write('%d\t%016x\t%s\t%d\t%d\t%s\t%d\t%d\t%d\t%.4f\t%.4f\t%.4f\t%.4f\n'%(bi,int(boards[bi]),' / '.join(' '.join(str(1<<e) if e else '.' for e in c[4*r:4*r+4]) for r in range(4)),t[9],int(OD[bi]),DN[int(t[1])],t[2],t[3],t[4],t[5],t[6],t[7],t[8]))
print('table written: %sq4_table.tsv (%d rows)'%(OUT,len(T)))
print('error bar of a pair: plain mean %.2f points (median %.2f, max %.2f) | luck-adjusted mean %.2f points (median %.2f)'%(100*T[:,6].mean(),100*np.median(T[:,6]),100*T[:,6].max(),100*T[:,8].mean(),100*np.median(T[:,8])))
print('first rows of the table:'); 
for t in T[:7]: print('  board %d %016x sum %d | %-5s%s | %d/%d = %.1f%% +- %.1f | adjusted %.1f%% +- %.1f'%(t[0],int(boards[int(t[0])]),t[9],DN[int(t[1])],' (chosen)' if t[2] else '',t[4],t[3],100*t[5],100*t[6],100*t[7],100*t[8]))
def q(x): return ' '.join('%.1f'%(100*v) for v in np.percentile(x,[0,5,10,25,50,75,90,95,100]))
for name,pc,sc,h0,h1 in (('plain count',5,6,10,11),('luck-adjusted',7,8,12,13)):
    print('\n==== %s'%name)
    best=[];cho=[];zs=[];reg=[];split=[];nalt=0;flag=[];bestse=[];second=[];bts=[];chobest=0;zalt=[]
    for bi in range(len(boards)):
        t=T[T[:,0]==bi]; ic=int(np.flatnonzero(t[:,2]==1)[0]); ib=int(np.argmax(t[:,pc])); best.append(t[ib,pc]); bestse.append(t[ib,sc]); cho.append(t[ic,pc]); bts.append(t[0,9])
        alt=[j for j in range(len(t)) if j!=ic]; nalt+=len(alt)
        ja=max(alt,key=lambda j:t[j,pc]); z=(t[ja,pc]-t[ic,pc])/math.sqrt(t[ja,sc]**2+t[ic,sc]**2); zs.append(z); reg.append(max(0.0,t[ja,pc]-t[ic,pc])); chobest+=int(ib==ic)
        zalt+=[(t[j,pc]-t[ic,pc])/math.sqrt(t[j,sc]**2+t[ic,sc]**2) for j in alt]
        # split sample: pick the best move on one half, read it on the other
        g=0.0
        for a,b2 in ((h0,h1),(h1,h0)):
            jb=int(np.argmax(t[:,a])); g+=0.5*(t[jb,b2]-t[ic,b2])
        split.append(g); flag.append((bi,z,t[ja,pc]-t[ic,pc],int(t[ja,1]),int(t[ic,1]),t[ic,pc],t[ja,pc],0.5*((t[ja,h1]-t[ic,h1]) if True else 0)+0.0))
    best=np.array(best);cho=np.array(cho);zs=np.array(zs);reg=np.array(reg);split=np.array(split);bts=np.array(bts);zalt=np.array(zalt);nb=len(boards)
    print('win rate of the best-looking move, percentiles 0 5 10 25 50 75 90 95 100: %s | mean %.2f%% (the largest of 2 to 4 noisy estimates, so it reads high)'%(q(best),100*best.mean()))
    print('win rate of the chosen move,       percentiles 0 5 10 25 50 75 90 95 100: %s | mean %.2f%% +- %.2f'%(q(cho),100*cho.mean(),100*cho.std(ddof=1)/math.sqrt(nb)))
    h=np.histogram(best,bins=[0,0.5,0.6,0.7,0.8,0.85,0.9,0.95,1.01])[0]; hc=np.histogram(cho,bins=[0,0.5,0.6,0.7,0.8,0.85,0.9,0.95,1.01])[0]
    print('boards by win rate of the best-looking move: <50%%: %d, 50-60: %d, 60-70: %d, 70-80: %d, 80-85: %d, 85-90: %d, 90-95: %d, 95+: %d | of the chosen move: %s'%(*h,' '.join(map(str,hc))))
    k2=int((zs>2).sum()); k3=int((zs>3).sum()); 
    print('the chosen move is the best-looking one on %d of %d boards (%.1f%%)'%(chobest,nb,100*chobest/nb))
    print('another move beats the chosen one by more than 2 standard errors of the difference on %d boards (%.1f%%), by more than 3 on %d | alternatives tested %d, of which %d sit within 2 se of the chosen move or above (z > -2)'%(k2,100*k2/nb,k3,nalt,int((zalt>-2).sum())))
    print('   chance level if every alternative with z > -2 were equal to the chosen move: about %.1f boards above 2 se (2.3%% of %d)'%(0.0228*(zalt>-2).sum(),int((zalt>-2).sum())))
    print('   all alternatives: z below -2 (clearly worse) %d, between -2 and 2: %d, above 2: %d | mean of z among those above -2: %+.2f, sd %.2f (0 and 1 if they were all equal to the chosen move)'%(int((zalt<-2).sum()),int(((zalt>=-2)&(zalt<=2)).sum()),int((zalt>2).sum()),zalt[zalt>-2].mean(),zalt[zalt>-2].std()))
    print('regret (win rate of the best-looking move minus the chosen one), naive: mean %.2f points, percentiles 50 75 90 95 100: %s (reads high: the pick is made on the same games)'%(100*reg.mean(),' '.join('%.1f'%(100*v) for v in np.percentile(reg,[50,75,90,95,100]))))
    print('regret, split sample (the move picked on one half of the repetitions, read on the other half): %+.2f points +- %.2f per board'%(100*split.mean(),100*split.std(ddof=1)/math.sqrt(nb)))
    fl=sorted([f for f in flag if f[1]>2],key=lambda f:-f[1])
    # honest check of the flagged boards: flag on the even half, measure on the odd half
    chk=[]
    for bi in range(nb):
        t=T[T[:,0]==bi]; ic=int(np.flatnonzero(t[:,2]==1)[0])
        for a,b2 in ((h0,h1),(h1,h0)):
            alt=[j for j in range(len(t)) if j!=ic]; ja=max(alt,key=lambda j:t[j,a]); s2=math.sqrt(2)*math.sqrt(t[ja,sc]**2+t[ic,sc]**2)
            if (t[ja,a]-t[ic,a])/s2>2: chk.append(t[ja,b2]-t[ic,b2])
    if chk: print('   flagged on one half (z > 2 with the half-sample error bar): %d cases, their gap on the other half: %+.1f points +- %.1f (a real regret keeps its size, noise falls to 0)'%(len(chk),100*np.mean(chk),100*np.std(chk,ddof=1)/math.sqrt(len(chk)) if len(chk)>1 else float('nan')))
    print('   boards with z > 2 (board, tile sum, chosen move and its rate, better move and its rate, gap, z):')
    for f in fl[:25]: print('     board %3d %016x sum %5d | chosen %-5s %.1f%% | %-5s %.1f%% | %+.1f | z=%.1f'%(f[0],int(boards[f[0]]),TS[f[0]],DN[f[4]],100*f[5],DN[f[3]],100*f[6],100*f[2],f[1]))
    print('by band of the tile sum: boards | chosen move win rate | best-looking | naive regret | split-sample regret +- se | boards with z > 2')
    for lo,hi in ((0,24576),(24576,28672),(28672,30720),(30720,31744),(31744,32256),(32256,32512),(32512,32768),(32768,99999)):
        s=(bts>=lo)&(bts<hi)
        if s.sum()==0: continue
        print('  %5d-%5d | %3d | %.1f%% | %.1f%% | %.2f | %+.2f +- %.2f | %d'%(lo,hi-1,s.sum(),100*cho[s].mean(),100*best[s].mean(),100*reg[s].mean(),100*split[s].mean(),100*split[s].std(ddof=1)/math.sqrt(s.sum()) if s.sum()>1 else float('nan'),int((zs[s]>2).sum())))
    # true spread of the win rates between pairs: observed variance minus sampling variance
    v=T[:,pc].var(ddof=1); sv=(T[:,sc]**2).mean(); print('spread of the win rate over the %d pairs: observed sd %.1f points, sampling sd %.1f, true sd about %.1f points | over the chosen moves: observed %.1f, true about %.1f'%(len(T),100*math.sqrt(v),100*math.sqrt(sv),100*math.sqrt(max(v-sv,0)),100*cho.std(ddof=1),100*math.sqrt(max(cho.var(ddof=1)-(T[T[:,2]==1][:,sc]**2).mean(),0))))
    # within-board spread of the moves (the signal a calibration map must reproduce to rank moves)
    wb=[];wbs=[]
    for bi in range(nb):
        t=T[T[:,0]==bi]; wb.append(t[:,pc].var(ddof=1)); wbs.append((t[:,sc]**2).mean())
    print('spread of the win rate between the moves of one board: observed sd %.1f points, sampling sd %.1f, true sd about %.1f points'%(100*math.sqrt(np.mean(wb)),100*math.sqrt(np.mean(wbs)),100*math.sqrt(max(np.mean(wb)-np.mean(wbs),0))))
# what a predictor made of the tile sum alone would give (the file holds no network value)
print('\n==== calibration: the file holds no network value (columns: outcome, flag, moves, score, luck sums, last tile sum). The only predictor inside the file is the tile sum of the board.')
