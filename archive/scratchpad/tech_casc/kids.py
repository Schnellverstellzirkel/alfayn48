import sys, numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'; D=S+'/tech_casc/'
sys.path.insert(0,S); import mx_cmp2 as X
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def pack(c): return sum(int(v)<<(4*i) for i,v in enumerate(c))
meta=[l.split() for l in open(D+'pool_meta.txt') if ' loss ' in l]
kids=[]; rec=open(D+'kids_meta.txt','w')   # pool index of parent, move, child index, prob
for m in meta:
    k=int(m[0]); b=int(m[7],16); c=cells(b)
    for d in range(4):
        a=X.slide_board(c,d)
        if a==c: continue
        e=[i for i in range(16) if a[i]==0]
        for i in e:
            for t,p in ((1,0.9),(2,0.1)):
                n=list(a); n[i]=t; rec.write(f"{k} {d} {len(kids)} {p/len(e)} {pack(a):016x}\n"); kids.append(pack(n))
np.array(kids,dtype='<u8').tofile(D+'kids.bin'); print(len(kids),'children of',len(meta),'boards')
