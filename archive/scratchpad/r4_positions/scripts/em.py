import sys, json, itertools
from fr import *
X0=295.3; PITCH=4.88
LY=[93,102,112,121]   # integer row tops per line (vertical phase differs per line -> per-line templates)
PW,PH=6,7
D='0123456789'
def gray(v,n): return 255-np.asarray(frame(v,n).convert('L')).astype(float)
def hpatch(a,li,col,dx=0.0,dy=0):
    xs=X0+PITCH*col-0.5+dx
    y=LY[li]-1+dy
    x0=int(np.floor(xs)); fr_=xs-x0
    blk=a[y:y+PH,x0:x0+PW+1]
    return blk[:,:-1]*(1-fr_)+blk[:,1:]*fr_
def lpatch(a,li,dy=0,dx=0):
    return a[LY[li]-2+dy:LY[li]+7+dy,278+dx:290+dx]
def load_labels(v):
    lab={}
    try:
        for ln in open(f'{O}/labels_{v}.txt'):
            ln=ln.strip()
            if not ln or ln.startswith('#'): continue
            parts=[p.strip() for p in ln.split('|')]
            lab[int(parts[0])]=[tuple(p.split()[:2]) for p in parts[1:] if p]
    except FileNotFoundError: pass
    return lab
def frame_shift(a,ref):
    # integer shift maximizing correlation of the 'X: 0.' block
    best=(0,0);bv=-1
    for dy in (-2,-1,0,1,2):
        for dx in (-2,-1,0,1,2):
            blk=a[88+dy:130+dy,276+dx:304+dx]
            val=(blk*ref).sum()/np.sqrt((blk**2).sum()+1)
            if val>bv: bv=val;best=(dx,dy)
    return best
def collect(vs):
    G=[] # glyph records: dict(v,n,li,col,p)
    L=[] # line records
    ref=gray('t3p1',1)[88:130,276:304]
    for v in vs:
        N=nframes(v)
        for n in range(N):
            a=gray(v,n)
            dx,dy=frame_shift(a,ref)
            for li in range(4):
                ink=a[LY[li]-1+dy:LY[li]+6+dy, 294+dx:300+dx].sum()
                dot=a[LY[li]+3+dy:LY[li]+6+dy, 300+dx:303+dx].sum()
                ink2=a[LY[li]-1+dy:LY[li]+6+dy, 304+dx:330+dx].sum()
                rec=dict(v=v,n=n,li=li,dx=dx,dy=dy,ink=ink,ink2=ink2,lp=lpatch(a,li,dy,dx),cols=[])
                if ink2>1500:
                    for col in range(12):
                        if col==1: continue
                        p=hpatch(a,li,col,dx,dy)
                        if p[1:6,1:5].sum()<500: break
                        g=dict(v=v,n=n,li=li,col=col,p=p)
                        rec['cols'].append(g); G.append(g)
                L.append(rec)
    return G,L
def classify(G,T,var):
    for g in G:
        ds=sorted((float((((g['p']-T[(g['li'],d)])**2)/var[g['li']]).sum()),d) for d in D if (g['li'],d) in T)
        g['d']=ds[0][1]; g['d2']=ds[1][1]; g['m']=ds[1][0]-ds[0][0]; g['best']=ds[0][0]
def run(vs,iters=6,verbose=True):
    G,L=collect(vs)
    idx={(g['v'],g['n'],g['li'],g['col']):g for g in G}
    # init from labels
    acc={}
    for v in vs:
        for n,lines in load_labels(v).items():
            for li,(mv,val) in enumerate(lines):
                if val=='None': continue
                for col,ch in enumerate(val):
                    if ch in '.?': continue
                    g=idx.get((v,n,li,col))
                    if g is not None: acc.setdefault((li,ch),[]).append(g['p'])
    T={k:np.mean(x,axis=0) for k,x in acc.items()}
    # fill missing (line,digit) templates from other lines
    for li in range(4):
        for d in D:
            if (li,d) not in T:
                alt=[T[(l2,d)] for l2 in range(4) if (l2,d) in T]
                T[(li,d)]=np.mean(alt,axis=0)
    var={li:np.full((PH,PW),900.0) for li in range(4)}
    for it in range(iters):
        classify(G,T,var)
        acc={};res={li:[] for li in range(4)}
        for g in G:
            d='0' if g['col']==0 else g['d']
            if g['col']==0 or g['m']>4.0:
                acc.setdefault((g['li'],d),[]).append(g['p'])
        for k,x in acc.items():
            if len(x)>=5:
                T[k]=np.mean(x,axis=0)
                res[k[0]].extend([p-T[k] for p in x])
        for li in range(4):
            if len(res[li])>50: var[li]=np.maximum(np.var(res[li],axis=0),100.0)
        if verbose: print('iter',it,'counts',{d:sum(len(acc.get((li,d),[])) for li in range(4)) for d in D})
    classify(G,T,var)
    return G,L,T,var
if __name__=='__main__':
    vs=sys.argv[1].split(',')
    G,L,T,var=run(vs)
    # anchor test: col 0 must be '0'
    c0=[g for g in G if g['col']==0]
    wrong=[g for g in c0 if g['d']!='0']
    print('col0 zeros:',len(c0),'misread:',len(wrong),{d:sum(1 for g in wrong if g['d']==d) for d in D if any(g['d']==d for g in wrong)})
    import pickle
    pickle.dump((G,L,T,var),open(f'{O}/em_state.pkl','wb'))
    # compare with eye labels
    idx={(g['v'],g['n'],g['li'],g['col']):g for g in G}
    tot=bad=0;conf={}
    for v in vs:
        for n,lines in sorted(load_labels(v).items()):
            for li,(mv,val) in enumerate(lines):
                if val=='None': continue
                s=''
                for col,ch in enumerate(val):
                    if ch=='.': s+='.'; continue
                    g=idx.get((v,n,li,col)); s+= g['d'] if g else '_'
                    if g and ch!='?':
                        tot+=1
                        if g['d']!=ch: bad+=1; conf[(ch,g['d'])]=conf.get((ch,g['d']),0)+1
                extra=''.join(idx[(v,n,li,c)]['d'] for c in range(len(val),12) if (v,n,li,c) in idx)
                if s!=val or extra: print('DIFF',v,n,li,mv,'eye',val,'em',s,'+'+extra)
    print('eye-vs-em digits',tot,'differ',bad,conf)
