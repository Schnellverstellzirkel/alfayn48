from fr import *
import numpy as np, json, itertools
O_=O
LY6=[86,96,106,117]
vals={}
for ln in open(O_+'/values_T6.txt'):
    p=[x.strip() for x in ln.split('|')]; vals[int(p[0])]=p[1:]
B=json.load(open(O_+'/boards_T6.json'))
A=json.load(open(O_+'/t6_label_clusters.json'))
def legal(b):
    g=[b[i*4:i*4+4] for i in range(4)]
    def can_left(rows):
        for row in rows:
            for i in range(3):
                if row[i]==0 and any(row[i+1:]): return True
                if row[i]!=0 and row[i]==row[i+1]: return True
        return False
    cols=[[g[r][c] for r in range(4)] for c in range(4)]
    return dict(L=can_left(g),R=can_left([r[::-1] for r in g]),U=can_left(cols),D=can_left([c[::-1] for c in cols]))
def crop(g,li,dy=0): return g[LY6[li]-3+dy:LY6[li]+8+dy, 277:288]
# templates from the clean clusters of lines 1 and 2 (identified by eye on the cluster means)
ident={(1,0):'U',(1,1):'L',(1,2):'R',(1,3):'D',(2,0):'R',(2,1):'D',(2,2):'L',(2,3):'U',(0,0):'D',(0,1):'R',(0,2):'U'}
acc={}
G={}
for n in vals:
    G[n]=255-np.asarray(frame('T6',n).convert('L')).astype(float)
    for li in (0,1,2):
        k=(li,A[f'{n}|{li}'])
        if k in ident: acc.setdefault((ident[k],li),[]).append(crop(G[n],li))
T={k:np.mean(v,axis=0) for k,v in acc.items()}
print('templates',{k:len(v) for k,v in acc.items()})
out={};bad=[]
for n in vals:
    cost=np.zeros((4,4)); L='UDLR'
    for li in range(4):
        for j,lab in enumerate(L):
            best=1e18
            for (tl,src_li),t in T.items():
                if tl!=lab: continue
                for dy in (-1,0,1):
                    c=((crop(G[n],li,dy)-t)**2).sum()
                    best=min(best,c)
            cost[li,j]=best
    bp=min(itertools.permutations(range(4)),key=lambda p:sum(cost[i,p[i]] for i in range(4)))
    labs=[L[bp[i]] for i in range(4)]
    # margin to second best permutation
    cs=sorted(sum(cost[i,p[i]] for i in range(4)) for p in itertools.permutations(range(4)))
    lg=legal(B[str(n)])
    shown={labs[i]:(vals[n][i]!='None') for i in range(4)}
    ok=all(shown[m]==lg[m] for m in 'UDLR')
    out[n]=dict(labels=labs,margin=round(cs[1]/cs[0],2),legal_ok=ok,legal=''.join(m for m in 'UDLR' if lg[m]))
    if not ok: bad.append(n)
json.dump({str(k):v for k,v in out.items()},open(O_+'/t6_labels.json','w'))
print('frames',len(out),'legality mismatch',len(bad),bad)
print('low margin',[(n,o['margin']) for n,o in out.items() if o['margin']<1.15])
for n in bad: print(n,out[n],vals[n],B[str(n)])
