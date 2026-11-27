import sys, glob, re
from fr import *
X0=295.0; PITCH=5.0
LY=[93.0,102.33,111.67,121.0]
PW,PH=7,8
def gray(v,n):
    return np.asarray(frame(v,n).convert('L')).astype(float)
_ref=None
def shift(a):
    # align on the fixed 'X: 0.' columns using the '0.' column profile
    global _ref
    prof=(255-a[90:128,290:306]).sum(axis=0)
    rprof=(255-a[88:130,276:300]).sum(axis=1)
    if _ref is None:
        _ref=(prof,rprof); return 0,0
    best=None
    out=[]
    for which,(p,ref) in enumerate(((prof,_ref[0]),(rprof,_ref[1]))):
        bs=0;bv=-1e18
        for s in (-2,-1,0,1,2):
            q=np.roll(p,-s)
            val=(q[2:-2]*ref[2:-2]).sum()
            if val>bv: bv=val;bs=s
        out.append(bs)
    return out[0],out[1]
def patch(a,line,col,dx=0,dy=0):
    x=int(round(X0+PITCH*col))-1+dx
    y=int(round(LY[line]))-2+dy
    return a[y:y+PH,x:x+PW].copy()
def load_labels(v):
    lab={}
    try:
        for ln in open(f'{O}/labels_{v}.txt'):
            ln=ln.strip()
            if not ln or ln.startswith('#'): continue
            parts=[p.strip() for p in ln.split('|')]
            n=int(parts[0]); lab[n]=[tuple(p.split()[:2]) for p in parts[1:] if p]
    except FileNotFoundError: pass
    return lab
def build_templates(vs):
    acc={}
    for v in vs:
        lab=load_labels(v)
        for n,lines in lab.items():
            a=gray(v,n)
            for li,(mv,val) in enumerate(lines):
                if val=='None' or '?' in val: 
                    pass
                if val=='None': continue
                for col,ch in enumerate(val):
                    if ch in '?.': continue
                    acc.setdefault((li,ch),[]).append(patch(a,li,col))
    T={k:np.mean(vv,axis=0) for k,vv in acc.items()}
    cnt={k:len(vv) for k,vv in acc.items()}
    return T,cnt,acc
def read_line(a,li,T):
    # returns string, margins
    s='';mg=[]
    p0=patch(a,li,0)
    for col in range(12):
        p=patch(a,li,col)
        dark=(255-p[1:7,1:6]).sum()
        if col==1: s+='.'; mg.append(9); continue
        if dark<700: break
        ds=sorted(((((p-T[(li,d)])**2).sum(),d) for d in '0123456789' if (li,d) in T))
        s+=ds[0][1]; mg.append(ds[1][0]/max(ds[0][0],1))
    return s,mg
if __name__=='__main__':
    vs=sys.argv[1].split(',')
    T,cnt,acc=build_templates(vs)
    print('template counts', {d:sum(cnt.get((li,d),0) for li in range(4)) for d in '0123456789'})
    # self check on labeled data
    conf={}
    tot=0;bad=0
    for v in vs:
        lab=load_labels(v)
        for n,lines in sorted(lab.items()):
            a=gray(v,n)
            for li,(mv,val) in enumerate(lines):
                if val=='None': continue
                s,mg=read_line(a,li,T)
                if s!=val:
                    print('DIFF',v,n,li,mv,'label',val,'ocr',s,' '.join(f'{m:.1f}' for m in mg))
                for x,y in zip(val,s):
                    if x in '.?': continue
                    tot+=1; bad+=(x!=y); 
                    if x!=y: conf[(x,y)]=conf.get((x,y),0)+1
    print('digits',tot,'disagree',bad,conf)
