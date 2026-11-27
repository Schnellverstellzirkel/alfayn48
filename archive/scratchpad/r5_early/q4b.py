#!/usr/bin/env python3
"""Q4 calibration: network value V(afterstate) of each (board, move) pair (computed by vtool/v, it is not in the luck file)
against the measured win rate. Monotone (isotonic) map per band of the tile sum, checked on held-out boards."""
import numpy as np, math, os
from scipy.stats import spearmanr
OUT=os.path.dirname(os.path.abspath(__file__))+'/'
rowsT=[l.rstrip('\n').split('\t') for l in open(OUT+'q4_table.tsv')][1:]
bi=np.array([int(r[0]) for r in rowsT]); ts=np.array([int(r[3]) for r in rowsT]); cho=np.array([int(r[6]) for r in rowsT]); mvn=[r[5] for r in rowsT]
p=np.array([float(r[9]) for r in rowsT]); se=np.array([float(r[10]) for r in rowsT]); pa=np.array([float(r[11]) for r in rowsT]); sea=np.array([float(r[12]) for r in rowsT])
V=np.array([float(l.split()[2]) for l in open(OUT+'q4_values.txt')]); tab=np.array([int(l.split()[1]) for l in open(OUT+'q4_values.txt')]); PR=np.load(OUT+'q4_pairs.npy'); rew=PR[:,2].astype(float)
DN=['left','right','up','down']; assert all(DN[int(d)]==m for d,m in zip(PR[:,1],mvn)) and (PR[:,0]==bi).all()
with open(OUT+'q4_table_values.tsv','w') as f:
    f.write('board_index\tboard_hex\ttile_sum\tmove\tchosen\twin_rate\tse\twin_rate_luck_adjusted\tse_adjusted\treward\tnetwork_value_afterstate\ttable\n')
    for i,r in enumerate(rowsT): f.write('\t'.join([r[0],r[1],r[3],r[5],r[6],r[9],r[10],r[11],r[12],'%d'%rew[i],'%.1f'%V[i],str(tab[i])])+'\n')
print('table with the network values: %sq4_table_values.tsv'%OUT)
def pav(x,y,w):
    o=np.argsort(x,kind='stable'); x,y,w=x[o],y[o],w[o]; bl=[]
    for xi,yi,wi in zip(x,y,w):
        bl.append([yi,wi,xi,xi])
        while len(bl)>1 and bl[-2][0]>=bl[-1][0]:
            a=bl.pop(); b=bl.pop(); ww=a[1]+b[1]; bl.append([(a[0]*a[1]+b[0]*b[1])/ww,ww,b[2],a[3]])
    xs=[];ys=[]
    for m,ww,lo,hi in bl: xs+= [lo,hi]; ys+=[m,m]
    return np.array(xs),np.array(ys)
def predict(xs,ys,x): return np.interp(x,xs,ys)
bands=[(31744,32256),(32256,32512),(32512,32768),(32768,10**9)]
for name,y,s in (('luck-adjusted win rates',pa,sea),('plain win rates',p,se)):
    print('\n==== monotone map from V(afterstate) to the win rate, one map per band of the tile sum | %s'%name)
    pred_in=np.zeros(len(y)); pred_cv=np.zeros(len(y))
    print('band | pairs | boards | V range | win rate range | Spearman(V, win rate) | fit error in the sample, rms | on held-out boards, rms | error bar of a pair, rms | spread of the win rate, sd')
    for lo,hi in bands:
        m=(ts>=lo)&(ts<hi); idx=np.flatnonzero(m)
        xs,ys=pav(V[m],y[m],np.ones(m.sum())); pred_in[m]=predict(xs,ys,V[m])
        for k in range(5):
            te=m&(bi%5==k); tr=m&(bi%5!=k); xs,ys=pav(V[tr],y[tr],np.ones(tr.sum())); pred_cv[te]=predict(xs,ys,V[te])
        rho=spearmanr(V[m],y[m])[0]
        print('%5d-%5s | %3d | %3d | %.0f to %.0f | %.1f%% to %.1f%% | %.3f | %.1f points | %.1f points | %.1f points | %.1f points'%(lo,str(hi-1) if hi<10**8 else '',m.sum(),len(np.unique(bi[m])),V[m].min(),V[m].max(),100*y[m].min(),100*y[m].max(),rho,100*math.sqrt(np.mean((pred_in[m]-y[m])**2)),100*math.sqrt(np.mean((pred_cv[m]-y[m])**2)),100*math.sqrt(np.mean(s[m]**2)),100*y[m].std()))
    e=pred_cv-y; tot=y.var(); noise=np.mean(s**2)
    print('all bands, held-out boards: rms error %.1f points (noise of the measured rates %.1f) | true error about %.1f points | share of the true variance of the win rate explained %.1f%%'%(100*math.sqrt(np.mean(e**2)),100*math.sqrt(noise),100*math.sqrt(max(np.mean(e**2)-noise,0)),100*(1-(np.mean(e**2)-noise)/(tot-noise))))
    # the same without the hopeless moves: pairs with a win rate above 50%
    g=y>0.5; print('pairs with a measured win rate above 50%% (%d): rms held-out error %.1f points, noise %.1f, true error about %.1f | Spearman(V, win rate) %.3f'%(g.sum(),100*math.sqrt(np.mean(e[g]**2)),100*math.sqrt(np.mean(s[g]**2)),100*math.sqrt(max(np.mean(e[g]**2)-np.mean(s[g]**2),0)),spearmanr(pred_cv[g],y[g])[0]))
    print('calibration table, 10 bins of equal count by predicted win rate (held-out prediction):')
    print('  bin | pairs | predicted | observed +- se | observed - predicted | z')
    o=np.argsort(pred_cv,kind='stable'); 
    for k in range(10):
        ii=o[k*len(o)//10:(k+1)*len(o)//10]; sm=math.sqrt(np.sum(s[ii]**2))/len(ii); sd=y[ii].std(ddof=1)/math.sqrt(len(ii))
        d=y[ii].mean()-pred_cv[ii].mean(); print('  %2d | %3d | %5.1f%% (%.1f to %.1f) | %5.1f%% +- %.1f | %+5.1f | %+.1f'%(k+1,len(ii),100*pred_cv[ii].mean(),100*pred_cv[ii].min(),100*pred_cv[ii].max(),100*y[ii].mean(),100*sd,100*d,d/sd if sd>0 else float('nan')))
    print('calibration table, fixed bins of the predicted win rate:')
    edges=[0,0.1,0.3,0.5,0.7,0.8,0.85,0.9,0.95,0.99,1.5]
    for a,b in zip(edges[:-1],edges[1:]):
        ii=np.flatnonzero((pred_cv>=a)&(pred_cv<b))
        if len(ii)<2: print('  %3.0f-%3.0f%% | %3d pairs'%(100*a,100*min(b,1),len(ii))); continue
        sd=y[ii].std(ddof=1)/math.sqrt(len(ii)); d=y[ii].mean()-pred_cv[ii].mean(); print('  %3.0f-%3.0f%% | %3d pairs | predicted %5.1f%% | observed %5.1f%% +- %.1f | %+5.1f'%(100*a,100*min(b,1),len(ii),100*pred_cv[ii].mean(),100*y[ii].mean(),100*sd,100*d))
# does the value rank the moves of a board as the win rates do
print('\n==== the moves of one board: the pick of the 1-ply value (reward + V) against the chosen move (3-ply with the frames) and the measured win rates')
same=0; d1=[]; top=0; n=0; pc=[]; rk=[]
for b in np.unique(bi):
    m=np.flatnonzero(bi==b); j1=m[np.argmax(rew[m]+V[m])]; jc=m[cho[m]==1][0]; same+=int(j1==jc); d1.append(pa[j1]-pa[jc]); n+=1
    if len(m)>=2: rk.append(spearmanr(rew[m]+V[m],pa[m])[0] if np.ptp(pa[m])>0 else np.nan)
d1=np.array(d1); print('the move with the best reward + V is the chosen move on %d of %d boards | its win rate minus the chosen move\'s (luck-adjusted): %+.2f points +- %.2f per board | boards where it loses more than 5 points: %d'%(same,n,100*d1.mean(),100*d1.std(ddof=1)/math.sqrt(n),int((d1<-0.05).sum())))
print('rank correlation between reward + V and the win rate over the moves of a board: mean %.2f (boards %d)'%(np.nanmean(rk),int(np.sum(~np.isnan(rk)))))
