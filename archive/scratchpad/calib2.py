import numpy as np, re, collections
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/ubgeo.py').read().split("S='")[0])
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
order=[l.strip() for l in open(S+'/mv_boards.txt')]; V={}; bi=-1
for l in open(S+'/mv_out_s.txt'):
    if l.startswith('board'): bi+=1; continue
    m=re.match(r'\s+move (\d): \S+ +(\S+) +1-ply +(\S+) +reward +(\d+)',l)
    if m and bi>=0: V[(order[bi],int(m.group(1)))]=(float(m.group(3)),float(m.group(3))-float(m.group(4)))
za=np.loadtxt(S+'/ub_big_A.out',ndmin=2)[:,0]; zb=np.loadtxt(S+'/ub_big_B.out',ndmin=2)[:,0]
R=collections.defaultdict(list)
for x,a,b in zip((l.split() for l in open(S+'/ub_big.txt')),za,zb):
    cs=cells(int(x[3],16)); bd,nd=int(x[5]),int(x[6])
    if (x[3],bd) not in V or (x[3],nd) not in V: continue
    cl='down' if nmove(cs,nd)=='D' else 'other'
    s1t,vt=V[x[3],bd]; s1s,vs=V[x[3],nd]
    R[cl].append((s1s-s1t, vs-vt, b-a, float(x[8])-float(x[7])))
for cl,v in R.items():
    v=np.array(v); n=len(v)
    print(f'{cl}: {n} boards | 1-ply (reward + f94) prefers the search move on {100*(v[:,0]>0).mean():.1f}% | mean 1-ply gap search minus table {v[:,0].mean():+.0f} (median {np.median(v[:,0]):+.0f}) | deep gap {v[:,3].mean():+.0f} | rollout search minus table {100*v[:,2].mean():+.1f}')
    for s in (v[:,0]>0, v[:,0]<=0):
        if s.any(): print(f'   1-ply {"prefers search" if s is not None and v[s,0].mean()>0 else "prefers table "}: {s.sum()} boards, rollout search minus table {100*v[s,2].mean():+.1f}')
