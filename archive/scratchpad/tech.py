import numpy as np, random, sys
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
b=np.fromfile(S+'/trace31744.bin',dtype=np.uint64)
z=np.where(b==0)[0]
starts=np.concatenate([[0],z[:-1]+1]); ends=z
def cells(x):
    x=int(x); return [(x>>(4*i))&15 for i in range(16)]
def grid(x):
    c=cells(x); return [c[4*r:4*r+4] for r in range(4)]
def tsum(x):
    return sum((1<<v) for v in cells(x) if v)
def fmt(x):
    return ' / '.join(' '.join('%2s'%('.' if v==0 else v) for v in r) for r in grid(x))
games=[(int(s),int(e)) for s,e in zip(starts,ends)]
won=[g for g in games if cells(b[g[1]-1]).count(14)>=2]
lost=[g for g in games if cells(b[g[1]-1]).count(14)<2]
if __name__=='__main__':
    print(len(games),'games',len(won),'won',len(lost),'lost')
    random.seed(int(sys.argv[1]) if len(sys.argv)>1 else 1)
    n=int(sys.argv[2]) if len(sys.argv)>2 else 6
    k=int(sys.argv[3]) if len(sys.argv)>3 else 14
    for s,e in random.sample(lost,n):
        print('--- lost game at',s,'length',e-s,'final sum',tsum(b[e-1]))
        for i in range(max(s,e-k),e):
            print(tsum(b[i]),fmt(b[i]))
