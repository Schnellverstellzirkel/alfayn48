# supervised template check: templates from my eye labels (leave-one-frame-out), per (line, digit).
# reports, for each labelled digit, the template reading and its margin.
import sys, json
from fr import *
from em import gray, hpatch, load_labels, frame_shift, LY, D
vs=['t3p1','t3p2','t3p3','t3p4']
ref=gray('t3p1',1)[88:130,276:304]
S_=[] # samples: (v,n,li,col,ch,patch)
shifts={}
for v in vs:
    for n,lines in load_labels(v).items():
        a=gray(v,n); dx,dy=frame_shift(a,ref); shifts[(v,n)]=(dx,dy)
        for li,(mv,val) in enumerate(lines):
            if val=='None' or len(val)<4: continue
            for col,ch in enumerate(val):
                if ch in '.?': continue
                S_.append((v,n,li,col,ch,hpatch(a,li,col,dx,dy)))
print('shifts seen',sorted(set(shifts.values())))
sums={};cnts={}
for v,n,li,col,ch,p in S_:
    k=(li,ch); sums[k]=sums.get(k,0)+p; cnts[k]=cnts.get(k,0)+1
# pooled per-pixel variance per line
res={li:[] for li in range(4)}
for v,n,li,col,ch,p in S_:
    res[li].append(p-sums[(li,ch)]/cnts[(li,ch)])
var={li:np.maximum(np.var(res[li],axis=0),150.0) for li in range(4)}
# per-frame sums for leave-one-frame-out
fs={}
for v,n,li,col,ch,p in S_:
    k=(v,n,li,ch); 
    if k not in fs: fs[k]=[0,0]
    fs[k][0]=fs[k][0]+p; fs[k][1]+=1
out={}
conf={};tot=0;bad=0
for v,n,li,col,ch,p in S_:
    ds=[]
    for d in D:
        k=(li,d)
        if k not in cnts: continue
        s=sums[k];c=cnts[k]
        if (v,n,li,d) in fs: s=s-fs[(v,n,li,d)][0]; c=c-fs[(v,n,li,d)][1]
        if c<3: continue
        ds.append((float((((p-s/c)**2)/var[li]).sum()),d))
    ds.sort()
    pred=ds[0][1]; margin=ds[1][0]-ds[0][0]
    # distance of my label
    mine=[x for x in ds if x[1]==ch]
    gap=(mine[0][0]-ds[0][0]) if mine else 99
    out[f'{v}|{n}|{li}|{col}']=dict(eye=ch,tpl=pred,second=ds[1][1],margin=round(margin,2),gap=round(gap,2))
    tot+=1
    if pred!=ch: bad+=1; conf[(ch,pred)]=conf.get((ch,pred),0)+1
print('digits',tot,'template disagrees with eye',bad, f'{100*bad/tot:.1f}%')
print('confusions eye->tpl', sorted(conf.items(), key=lambda x:-x[1])[:25])
# column-0 zeros (certain) and how the templates read them
c0=[(k,o) for k,o in out.items() if k.endswith('|0')]
print('col0 certain zeros',len(c0),'tpl misreads',sum(1 for k,o in c0 if o['tpl']!='0'))
bycol={}
for k,o in out.items():
    c=int(k.split('|')[3]); x=bycol.setdefault(c,[0,0]); x[0]+=1; x[1]+=(o['eye']!=o['tpl'])
print('disagreement by column', {c:f'{x[1]}/{x[0]}' for c,x in sorted(bycol.items())})
json.dump(out,open(f'{O}/tplcheck.json','w'))
