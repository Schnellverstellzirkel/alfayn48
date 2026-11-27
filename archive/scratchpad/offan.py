import numpy as np, collections
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
meta=[l.split() for l in open(S+'/offpool_meta.txt')]; z=np.loadtxt(S+'/offroll.out',ndmin=2)[:,0]
R=collections.defaultdict(lambda: collections.defaultdict(list)); band={}
for m,w in zip(meta,z): R[int(m[0])][m[1]].append(w); band[int(m[0])]='pre' if int(m[3])<32700 else 'casc'
for b in ['pre','casc']:
    ids=[i for i in R if band[i]==b]; dbest=[]; dmean=[]; p=[]; kb=[]
    for i in ids:
        P=np.mean(R[i]['P']); ks=[np.mean(v) for k,v in R[i].items() if k!='P']
        p.append(P); kb.append(max(ks)); dbest.append(max(ks)-P); dmean.append(np.mean(ks)-P)
    n=len(ids); se=lambda v: np.std(v,ddof=1)/np.sqrt(len(v))
    print(f'{b}: {n} boards | played move {100*np.mean(p):.1f}% | best corner move {100*np.mean(kb):.1f}% | best minus played {100*np.mean(dbest):+.1f} +- {100*se(dbest):.1f} | mean corner move minus played {100*np.mean(dmean):+.1f} +- {100*se(dmean):.1f}')
