"""ftlabel.py: distill --rel labels from the fine-tune rollouts. Per board: win rate of each legal move (8 rollouts), f94 1-ply
V (mvals). Label of move d = mean V + K (wr_d - mean wr), K = sd of within-board V differences / sd of within-board win-rate
differences over the training boards. Writes ft_K.txt, lab_tr_dis.bin (boards where argmax r+V differs from argmax wr), lab_tr_all.bin, lab_ho.bin."""
import numpy as np, re, struct, collections
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
V={}
for bf,mf in (('ft_boards.txt','ft_mv_s.txt'),('ftw_boards.txt','ftw_mv_s.txt')):
    order=[l.strip() for l in open(S+'/'+bf)]; bi=-1
    for l in open(S+'/'+mf):
        if l.startswith('board'): bi+=1; continue
        m=re.match(r'\s+move (\d): \S+ +(\S+) +1-ply +(\S+) +reward +(\d+)',l)
        if m and bi>=0: V[(order[bi],int(m.group(1)))]=(float(m.group(3))-float(m.group(4)), int(m.group(4)))
def boards(name, outs):
    meta=[l.split() for l in open(f'{S}/{name}_meta.txt')]; z=np.concatenate([np.loadtxt(f'{S}/{o}.out',ndmin=2)[:,0] for o in outs])
    assert len(z)==len(meta), (len(z),len(meta))
    B=collections.OrderedDict()
    for m,w in zip(meta,z):
        k=(m[0],m[2]); B.setdefault(k,{}).setdefault(int(m[3]),[m[5],[]])[1].append(w)
    res=[]
    for (bi,b),mv in B.items():
        ds=sorted(mv); 
        if any((b,d) not in V for d in ds): continue
        wr=np.array([np.mean(mv[d][1]) for d in ds]); v=np.array([V[b,d][0] for d in ds]); r=np.array([V[b,d][1] for d in ds])
        res.append(dict(b=b, ds=ds, aft=[int(mv[d][0],16) for d in ds], wr=wr, v=v, r=r, off=None))
    return res
tr=boards('ft_tr',['ft_tr0','ft_tr1','ft_tr2','ft_tr3']) + boards('ft_w',['ft_w0','ft_w1']); ho=boards('ft_ho',['ft_ho'])
dv=np.concatenate([x['v']-x['v'].mean() for x in tr]); dw=np.concatenate([x['wr']-x['wr'].mean() for x in tr])
K=dv.std()/dw.std(); print(f'{len(tr)} training boards, {len(ho)} held out | K = {K:.0f} points per unit of win rate')
open(S+'/ft_K.txt','w').write(f'{K}\n')
def dis(x): return np.argmax(x['r']+x['v'])!=np.argmax(x['wr']+1e-9*x['v'])
def write(fn, bs):
    with open(fn,'wb') as f:
        for x in bs:
            lab=x['v'].mean()+K*(x['wr']-x['wr'].mean())
            for j,(a,l,r) in enumerate(zip(x['aft'],lab,x['r'])): f.write(struct.pack('<Qfi' if False else '<QfI', a, float(l), int(r)|(1<<31 if j==0 else 0)))
    print(fn, len(bs), 'boards')
for nm,bs in (('train',tr),('held out',ho)):
    d=[dis(x) for x in bs]; print(f'{nm}: f94 1-ply move differs from the rollout move on {100*np.mean(d):.1f}% | the f94 move loses {100*np.mean([x["wr"].max()-x["wr"][np.argmax(x["r"]+x["v"])] for x in bs]):.2f} win-rate points on average')
write(S+'/lab_tr_dis.bin',[x for x in tr if dis(x)]); write(S+'/lab_tr_all.bin',tr); write(S+'/lab_ho.bin',ho)
