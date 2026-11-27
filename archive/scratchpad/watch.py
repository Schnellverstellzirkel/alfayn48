# watch.py SEED N K LO HI: the last K boards of N lost games that died with tile sum in [LO, HI), with the move played and the legal moves
import numpy as np, sys, random
sys.argv=[sys.argv[0]]+sys.argv[1:]
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/line.py').read().split("stats=dict(")[0])
seed,N,K,LO,HI=[int(x) for x in sys.argv[1:6]]
NAME='LRUD'
games=[]
for s,e in zip(starts,ends):
    s=int(s); e=int(e); last=cells(b[e-1])
    if last.count(14)>=2: continue
    if LO<=tsum(last)<HI: games.append((s,e))
print(len(games),'lost games with the last board in the range')
random.seed(seed)
for s,e in random.sample(games,min(N,len(games))):
    print(f'--- game of {e-s} boards')
    for i in range(max(s,e-K),e):
        c=cells(b[i]); legal=[d for d in range(4) if move(c,d)!=c]; played='?'
        if i+1<e:
            nx=cells(b[i+1])
            for d in legal:
                a=move(c,d); diff=[j for j in range(16) if a[j]!=nx[j]]
                if len(diff)==1 and a[diff[0]]==0: played=NAME[d]
        print(f"{tsum(c)} {fmt(c)}   legal {''.join(NAME[d] for d in legal):4s} played {played}")
