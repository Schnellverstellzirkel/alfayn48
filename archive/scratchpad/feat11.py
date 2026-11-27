# idea 11: what do the weak arrival boards at 31744 share? 1,024 boards, 8 games each (f94, 3-ply).
import numpy as np, sys
S=sys.argv[1]; K=8
b=np.fromfile(S+'/first1024.bin',dtype=np.uint64); n=len(b)
w=np.array([int(l.split()[0]) for l in open(S+'/rep8_f94.txt')]).reshape(-1,K); p=w.mean(1)
d=np.loadtxt(S+'/v1024_f94.txt'); d=np.insert(d,359,np.nan,axis=0); v=d[:n,1]
cells=np.array([[(int(x)>>(4*i))&15 for i in range(16)] for x in b])   # cell i = row i//4, col i%4
def adj(i,j): return abs(i//4-j//4)+abs(i%4-j%4)==1
def pos(c,e):
    k=np.where(c==e)[0]; return int(k[0]) if len(k) else -1
F={}
def add(name,f): F[name]=np.array([f(c) for c in cells],dtype=float)
add('empty', lambda c:(c==0).sum())
add('n_2_4', lambda c:((c==1)|(c==2)).sum())
add('n_small(<=64)', lambda c:((c>0)&(c<=6)).sum())
add('n_distinct_small', lambda c:len(set(c[(c>0)&(c<=8)])))
add('dup_small (tiles minus distinct, <=128)', lambda c:((c>0)&(c<=7)).sum()-len(set(c[(c>0)&(c<=7)])))
corner={0,3,12,15}
add('16384 in corner', lambda c:pos(c,14) in corner)
def chain(c,top,bot):
    # number of consecutive adjacent links from top down to bot
    k=0
    for e in range(top,bot,-1):
        a,bb=pos(c,e),pos(c,e-1)
        if a<0 or bb<0 or not adj(a,bb): break
        k+=1
    return k
add('links 16384..2048 (max 3)', lambda c:chain(c,14,11))
def edge_row(c):
    # are the four largest on one edge line?
    ps=[pos(c,e) for e in (14,13,12,11)]
    rows={q//4 for q in ps}; cols={q%4 for q in ps}
    return (len(rows)==1 and rows<= {0,3}) or (len(cols)==1 and cols<={0,3})
add('four largest on one edge line', edge_row)
add('512 adjacent to 2048', lambda c:adj(pos(c,9),pos(c,11)) if pos(c,9)>=0 else 0)
add('256 adjacent to 512', lambda c:adj(pos(c,8),pos(c,9)) if pos(c,8)>=0 and pos(c,9)>=0 else 0)
add('has 128', lambda c:(c==7).any())
add('128 adjacent to 256', lambda c:any(adj(i,pos(c,8)) for i in np.where(c==7)[0]) if pos(c,8)>=0 else 0)
def dist(c,e1,e2):
    a,bb=pos(c,e1),pos(c,e2)
    return abs(a//4-bb//4)+abs(a%4-bb%4) if a>=0 and bb>=0 else 9
add('distance 512 to 2048', lambda c:dist(c,9,11))
add('distance 256 to 512', lambda c:dist(c,8,9))
def merges(c):
    k=0
    for i in range(16):
        for j in (i+1,i+4):
            if j<16 and adj(i,j) and c[i]>0 and c[i]==c[j]: k+=1
    return k
add('adjacent equal pairs', merges)
def second_line_small(c):
    # small tiles (<=3) adjacent to one of the four largest
    big=[pos(c,e) for e in (14,13,12,11)]
    return sum(1 for i in range(16) if 0<c[i]<=3 and any(adj(i,q) for q in big))
add('tiles 2,4,8 touching the four largest', second_line_small)
def buried(c):
    # a tile <=4 (16 or less) whose every neighbour is larger by 3 exponents or more, or wall
    k=0
    for i in range(16):
        if 0<c[i]<=4:
            nb=[c[j] for j in range(16) if adj(i,j)]
            if all(x>=c[i]+3 for x in nb): k+=1
    return k
add('buried small tiles', buried)
add('value (f94 1-ply)', lambda c:0); F['value (f94 1-ply)']=v
print(f'{n} boards, mean win {p.mean():.4f}; noise ceiling of a correlation with phat: {np.sqrt(0.063**2/p.var(ddof=1)):.3f}')
print(f'{"feature":45s} corr   | win by value of the feature (count)')
for name,f in F.items():
    k=~np.isnan(f); c=np.corrcoef(f[k],p[k])[0,1]
    u=np.unique(f[k])
    if len(u)<=9: s=' '.join(f'{x:g}:{p[k][f[k]==x].mean():.3f}({(f[k]==x).sum()})' for x in u)
    else:
        q=np.quantile(f[k],[0.2,0.4,0.6,0.8]); g=np.digitize(f,q); s=' '.join(f'q{i}:{p[k&(g==i)].mean():.3f}' for i in range(5))
    print(f'{name:45s} {c:+.3f} | {s}')
# linear fit of phat on all features but the value, 5-fold cross-validated correlation
names=[x for x in F if not x.startswith('value')]
X=np.column_stack([F[x] for x in names]+[np.ones(n)]); k=~np.isnan(v)
rng=np.random.default_rng(0); idx=rng.permutation(n); pred=np.zeros(n)
for f in range(5):
    te=idx[f::5]; tr=np.setdiff1d(idx,te); co=np.linalg.lstsq(X[tr],p[tr],rcond=None)[0]; pred[te]=X[te]@co
print(f'cross-validated corr of the feature fit with phat: {np.corrcoef(pred,p)[0,1]:.3f}; of the value: {np.corrcoef(v[k],p[k])[0,1]:.3f}')
X2=np.column_stack([X[k],(v[k]-v[k].mean())/v[k].std()]); pk=p[k]; m=len(pk); idx=rng.permutation(m); pred=np.zeros(m)
for f in range(5):
    te=idx[f::5]; tr=np.setdiff1d(idx,te); co=np.linalg.lstsq(X2[tr],pk[tr],rcond=None)[0]; pred[te]=X2[te]@co
print(f'cross-validated corr of features + value: {np.corrcoef(pred,pk)[0,1]:.3f}')
# the weak fifth by value: mean of each feature against the rest
lo=k&(v<=np.nanquantile(v,0.2)); hi=k&~lo
print(f'weak fifth by value: win {p[lo].mean():.3f} against {p[hi].mean():.3f}')
for name in names: print(f'   {name:45s} weak {F[name][lo].mean():.2f}  rest {F[name][hi].mean():.2f}')
print()
an=(F['four largest on one edge line']==0)|(F['distance 512 to 2048']<4)|(F['tiles 2,4,8 touching the four largest']>0)|(F['buried small tiles']>0)
print(f'unusual boards (chain off the edge, 512 not at distance 4, small tile touching or buried): {an.sum()} boards, win {p[an].mean():.3f}; the others: {(~an).sum()} boards, win {p[~an].mean():.3f}')
print(f'weak fifth by value: {lo.sum()} boards, of which unusual {(lo&an).sum()} (win {p[lo&an].mean():.3f}), usual {(lo&~an).sum()} (win {p[lo&~an].mean():.3f}); usual boards of the rest win {p[hi&~an].mean():.3f}')
# inside the usual boards: deciles of the value
u=k&~an; q=np.quantile(v[u],np.linspace(0.1,0.9,9)); g=np.digitize(v,q)
print('usual boards, win by decile of the value:',' '.join(f'{p[u&(g==i)].mean():.3f}' for i in range(10)))
print('   empty cells by decile:',' '.join(f'{F["empty"][u&(g==i)].mean():.2f}' for i in range(10)))
print('   tile sum 31744 share by decile:',' '.join(f'{(d[:n,0][u&(g==i)]==31744).mean():.2f}' for i in range(10)))
print('   adjacent equal pairs by decile:',' '.join(f'{F["adjacent equal pairs"][u&(g==i)].mean():.2f}' for i in range(10)))
# lowest decile of the usual boards: print 6
import itertools
def show(i):
    c=cells[i]; return [' '.join(f'{(1<<x if x else 0):6d}' for x in c[r*4:r*4+4]) for r in range(4)]
ids=np.where(u&(g==0))[0][:6]
for grp in (ids[:3],ids[3:6]):
    rows=[show(i) for i in grp]; print('   '.join(f'board {i:4d} wins {int(p[i]*8)}/8 v {v[i]:.0f}'.ljust(27) for i in grp))
    for r in range(4): print('   '.join(x[r] for x in rows))
