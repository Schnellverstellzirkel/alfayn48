#!/usr/bin/env python3
"""Q1: deaths before the first 16384 in the luck result files (line: won e14 moves score 33 la 33 lr last_sum)."""
import sys, math, collections
G='/home/amipo/workspace/Glass-of-water/g2048/eval/'
def load(f):
    r=[]
    for l in open(G+f):
        p=l.split()
        if len(p)!=71: continue
        r.append((int(p[0]),int(p[1]),int(p[2]),int(p[3]),int(p[-1])))
    return r
def se(k,n): return 100*math.sqrt(max(k,0)*(n-k)/n)/n
def wil(k,n,z=1.96):
    p=k/n; d=1+z*z/n; c=(p+z*z/(2*n))/d; h=z*math.sqrt(p*(1-p)/n+z*z/(4*n*n))/d; return 100*(c-h),100*(c+h)
def report(name,r):
    n=len(r); early=[(i,x) for i,x in enumerate(r) if x[1]==0]
    print('== %s | %d games | won %d (%.2f%%) | reached 16384: %d (%.2f%%)'%(name,n,sum(x[0] for x in r),100*sum(x[0] for x in r)/n,sum(x[1] for x in r),100*sum(x[1] for x in r)/n))
    k=len(early); lo,hi=wil(k,n)
    print('die before the first 16384: %d = %.2f%% +- %.2f (Wilson 95%%: %.2f to %.2f)'%(k,100*k/n,se(k,n),lo,hi))
    # sanity: a game with e14=0 and last sum >= 16384?
    odd=[(i,x) for i,x in early if x[4]>=16384]; print('early deaths with last tile sum >= 16384 (no 16384 tile made): %d %s'%(len(odd),[(i,x[2],x[4]) for i,x in odd]))
    c=collections.Counter(min(x[4]>>10,16) for i,x in early)
    print('band of last tile sum | deaths | %% of games +- se | cumulative deaths')
    cum=0
    for b in range(0,17):
        cum+=c[b]
        if c[b] or b>=14: print('%6d-%-6s | %4d | %.3f%% +- %.3f | %d'%(b*1024,(b+1)*1024-1 if b<16 else '', c[b],100*c[b]/n,se(c[b],n),cum))
    k1=sum(1 for i,x in early if 15360<=x[4]<16384); k2=sum(1 for i,x in early if x[4]<8192)
    print('tile sum 15360..16383: %d = %.2f%% +- %.2f | tile sum below 8192: %d = %.2f%% | 8192..15359: %d = %.2f%%'%(k1,100*k1/n,se(k1,n),k2,100*k2/n,k-k1-k2-len(odd),100*(k-k1-k2-len(odd))/n))
    print('games below tile sum 8192 (line index, moves, score, last tile sum), by moves:')
    for i,x in sorted(((i,x) for i,x in early if x[4]<8192), key=lambda t:t[1][2]): print('   game %4d  moves %5d  score %6d  last sum %5d'%(i,x[2],x[3],x[4]))
    print('all early deaths sorted by last tile sum (game, moves, last sum):'); print('   '+' '.join('%d:%d:%d'%(i,x[2],x[4]) for i,x in sorted(early,key=lambda t:t[1][4])))
    return {i for i,x in early}
a=load('luck_f94_scratch3_tball2.txt'); b=load('luck_f94_scratch4_tball.txt')
ea=report('3-ply + tables (luck_f94_scratch3_tball2.txt)',a); print()
eb=report('4-ply + tables (luck_f94_scratch4_tball.txt)',b); print()
n=len(b); ea1={i for i in ea if i<n}
print('== paired on the first %d games (same seed 20261113, game g = line g in both files)'%n)
print('3-ply early deaths in these games: %d (%.2f%% +- %.2f) | 4-ply: %d (%.2f%% +- %.2f)'%(len(ea1),100*len(ea1)/n,se(len(ea1),n),len(eb),100*len(eb)/n,se(len(eb),n)))
both=ea1&eb; o3=ea1-eb; o4=eb-ea1
print('die early in both: %d | only at 3-ply: %d | only at 4-ply: %d | in neither: %d'%(len(both),len(o3),len(o4),n-len(ea1|eb)))
d=len(o4)-len(o3); print('paired difference 4-ply minus 3-ply: %+.2f points +- %.2f (McNemar se)'%(100*d/n,100*math.sqrt(len(o3)+len(o4)-d*d/n)/n))
from math import comb
m=len(o3)+len(o4); kk=min(len(o3),len(o4)); p=min(1.0,2*sum(comb(m,j) for j in range(kk+1))/2**m) if m else 1.0
print('exact sign test p = %.3f'%p)
print('both:',sorted(both)); print('only 3-ply:',[(i,a[i][2],a[i][4],'4ply:',b[i][2],b[i][4],b[i][0]) for i in sorted(o3)]); print('only 4-ply:',[(i,b[i][2],b[i][4],'3ply:',a[i][2],a[i][4],a[i][0]) for i in sorted(o4)])
# are the first boards the same? compare the moves/score of the first games as a hint that games diverge
same=sum(1 for i in range(n) if a[i][2]==b[i][2] and a[i][3]==b[i][3]); print('games with the same moves and score in both files: %d of %d (the games share the start board and the seed, they diverge when the moves differ)'%(same,n))
# chance expectation of overlap under independence
print('expected overlap if independent: %.2f'%(len(ea1)*len(eb)/n))
