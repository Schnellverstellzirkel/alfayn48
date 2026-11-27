# holes.py (tech A 2026-11-27, coordinator's question): how often a game stands on a one-hole afterstate in the last squeeze, ours
# (28,000 base games, conf a81d905e0877) against macroxue d8 (mx_d8_n*.bin), at the same tile sums. Per game and per 32 of tile sum
# from 32640: afterstates, their empty cells, one-hole afterstates, one-hole with the chain end at 2 beside the hole (data's chain: greedy
# path from the largest tile to its largest strictly lower neighbour), and Lean's K1 (one hole, no equal neighbours, a 2 beside the
# hole and no 4: a 4 in the hole ends the game).
import numpy as np, glob, sys, collections
def nibs(x): return [(x >> (4 * i)) & 15 for i in range(16)]
def nb(i):
    r, k = divmod(i, 4); v = []
    if r > 0: v.append(i - 4)
    if r < 3: v.append(i + 4)
    if k > 0: v.append(i - 1)
    if k < 3: v.append(i + 1)
    return v
NB=[nb(i) for i in range(16)]
def chain_end(c):
    i = max(range(16), key=lambda j: c[j])
    while True:
        best = -1
        for j in NB[i]:
            if 0 < c[j] < c[i] and (best < 0 or c[j] >= c[best]): best = j
        if best < 0: return i
        i = best
def tsum(c): return sum(1 << v for v in c if v)
def merges(c): return any(c[i] and c[i]==c[j] for i in range(16) for j in NB[i] if j>i)
def stats(files, d8):
    T=collections.defaultdict(lambda: collections.Counter()); G=collections.Counter()
    for f in files:
        w=np.memmap(f,dtype='<u8',mode='r'); z=np.flatnonzero(np.asarray(w)==0); s0=np.r_[0,z[:-1]+1]
        for a,e in zip(s0,z):
            lo=max(a,e-700); lo+= (lo-a)%2; g=np.asarray(w[lo:e]).tolist(); X=g[1::2]; B=g[0::2]
            seen=set()
            for x in X:
                c=nibs(x); s=tsum(c)
                if s<32640 or s>=32768: continue
                if 14 not in c: continue
                band=(s-32640)//32; t=T[band]; em=[j for j in range(16) if c[j]==0]; t['afterstates']+=1; t['empty cells']+=len(em)
                if band not in seen: seen.add(band); G[band]+=1
                if len(em)==1:
                    t['one hole']+=1; h=em[0]; e_=chain_end(c)
                    if c[e_]==1 and h in NB[e_]: t['one hole, chain end 2 beside it']+=1
                    if not merges(c):
                        t2=any(c[i]==1 for i in NB[h]); t4=any(c[i]==2 for i in NB[h])
                        if t2 and not t4: t['K1 (a 4 ends the game)']+=1
                        if t4 and not t2: t['a 2 ends the game']+=1
                        if not t2 and not t4: t['any tile ends the game']+=1
                if len(em)==2: t['two holes']+=1
    return T,G
def main():
    if __name__!="__main__": sys.argv=sys.argv[:1]
    M="/mnt/steamlibrary/g2048math"
    ours=[f'{M}/traces/base/c_a81d905e0877_empty_4000_{i}.tr' for i in range(1,6)]+[f'{M}/traces/base/c_a81d905e0877_empty_500_{i}.tr' for i in range(30010,30026)]
    if len(sys.argv)>1: ours=ours[:int(sys.argv[1])]
    for nm,files,d8 in (('d8',sorted(glob.glob(f'{M}/macroxue/run/mx_d8_n*.bin')),True),('ours',ours,False)):
        T,G=stats(files,d8); print(f'== {nm}: games in the band (first column), per game that enters the band')
        keys=['afterstates','empty cells','one hole','two holes','one hole, chain end 2 beside it','K1 (a 4 ends the game)','a 2 ends the game','any tile ends the game']
        for band in sorted(T):
            t=T[band]; n=G[band]; print(f'   {32640+32*band}-{32640+32*band+31}: games {n:6d} | moves {t["afterstates"]/n:5.2f} | mean empty {t["empty cells"]/max(t["afterstates"],1):.2f} | one hole {t["one hole"]/n:.3f} a game ({t["one hole"]/max(t["afterstates"],1):.3f} of moves) | two holes {t["two holes"]/max(t["afterstates"],1):.3f} of moves | one hole + end 2 {t["one hole, chain end 2 beside it"]/n:.3f} | K1 {t["K1 (a 4 ends the game)"]/n:.4f} | a 2 kills {t["a 2 ends the game"]/n:.4f} | any kills {t["any tile ends the game"]/n:.4f}')
        tot=collections.Counter(); 
        for band in T: tot.update(T[band])
        n=G[0] if 0 in G else max(G.values()); print(f'   all 32640-32767 per game entering at 32640 ({n}): moves {tot["afterstates"]/n:.2f}, one hole {tot["one hole"]/n:.3f}, one hole + end 2 {tot["one hole, chain end 2 beside it"]/n:.3f}, K1 {tot["K1 (a 4 ends the game)"]/n:.4f}, a 2 kills {tot["a 2 ends the game"]/n:.4f}, any kills {tot["any tile ends the game"]/n:.4f}')
if __name__=="__main__": main()
