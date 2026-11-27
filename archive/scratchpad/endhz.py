import sys
def seg(s):
    e=[int(c,16) for c in s]; ts=sum(1<<x for x in e if x>0); mx=max(e)
    if mx>=9: return 'win',ts
    if mx<8: return 'pre',ts
    r=512-ts
    if r<=2: return 'end',ts
    k=r.bit_length()-1   # build k: ts in [512-2^(k+1), 512-2^k)
    if (512-ts) == (1<<k): k-=1
    return 'b%d'%(1<<k),ts
for f in sys.argv[1:]:
    games={}
    for l in open(f):
        g,st,s,o=l.split('\t')[:4]
        games.setdefault(g,[]).append((s.zfill(9),int(o)))
    reach={};die={}
    for g,v in games.items():
        segs=[seg(s)[0] for s,_ in v]; won=v[-1][1]
        seen=[]
        for x in segs:
            if x not in seen: seen.append(x)
        for x in seen: reach[x]=reach.get(x,0)+1
        if not won: die[segs[-1]]=die.get(segs[-1],0)+1
    n=len(games); print(f.split('/')[-1], 'games',n,'P',round(sum(v[-1][1] for v in games.values())/n*100,2))
    print('  '+' | '.join('%s %d %.1f%%'%(k,reach[k],100*die.get(k,0)/reach[k]) for k in ['b128','b64','b32','b16','b8','b4','b2','end'] if k in reach))
