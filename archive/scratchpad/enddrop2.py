# enddrop.py: the end drops in the last stage, on real boards with exact values: when the table plays them, what the
# network does, and a narrow rule tested as code.
import numpy as np, collections, random
src=open('regret.py').read().split("NAME='LRUD'")[0].replace("G=int(sys.argv[1]); vals=sys.argv[2]; show=int(sys.argv[3]) if len(sys.argv)>3 else 0","vals='uni8a_vals.txt'")
exec(src)
NB=[[j for j in (i-4,i+4,i-1 if i%4 else -1,i+1 if i%4<3 else -1) if 0<=j<16] for i in range(16)]
def frame(c):
    for s in range(8):
        t=turn(c,s)
        if t[0]==14 and t[1]==13: return s
    return None
def pairs(c):
    h=[(i,i+1) for i in range(16) if i%4<3 and c[i] and c[i]==c[i+1]]; v=[(i,i+4) for i in range(12) if c[i] and c[i]==c[i+4]]
    return h,v
games=0; drops=[]; rule=collections.Counter(); rgain=0.0; rex=[]
for s,e in zip(starts,ends):
    s=int(s); e=int(e); games+=1
    for i in range(s,e-1):
        k=int(b[i])
        if k not in V: continue
        v,m,sy=V[k]; c0=cells(k); fr=frame(c0)
        if fr is None: continue
        cc=turn(c0,fr)
        if cc[0:4]!=[14,13,12,11] or sum(1<<x for x in cc if x)>=32764: continue
        c=turn(c0,sy); inv=[q for q in range(8) if turn(c,q)==c0][0]
        mv={}
        for d2 in range(4):
            if m[d2]<0: continue
            a=turn(turn(move(c,d2),inv),fr)
            d=[q for q in range(4) if move(cc,q)==a][0]; mv[d]=(m[d2],a)
        nx=turn(cells(b[i+1]),fr); played=None
        for d,(val,a) in mv.items():
            diff=[j for j in range(16) if a[j]!=nx[j]]
            if len(diff)==1 and a[diff[0]]==0 and nx[diff[0]] in (1,2) and (played is None or val>mv[played][0]): played=d
        if played is None or 3 not in mv: continue
        down=mv[3][1]; top_after=down[0:4]
        enddrop = top_after in ([0,13,12,11],[14,13,12,0])   # only an end tile of the top row comes down
        h,vp=pairs(cc); empt=cc.count(0)
        quiet=[val for d,(val,a) in mv.items() if d!=3]
        bestq=max(quiet) if quiet else 0.0
        if enddrop and mv[3][0]-bestq>=0.02:
            col=0 if top_after[0]==0 else 3
            only_end=(not h) and all(p[0]%4==col for p in vp) and len(vp)>=1
            drops.append((mv[3][0]-bestq,empt,len(h),only_end,played==3,cc,mv,played))
        # the narrow rule: the drop is the only move besides one other, and after that other move the board is dead for a new 2
        others=[d for d in mv if d!=3]
        if enddrop and len(others)<=1:
            deadafter=True
            for d in others:
                a=mv[d][1]; e=[j for j in range(16) if a[j]==0]
                # dead for a new 2 on every free cell: no pair anywhere afterwards
                for j in e:
                    x=list(a); x[j]=1; hh,vv=pairs(x)
                    if hh or vv or x.count(0)>0: deadafter=False
            if deadafter:
                rule['fires']+=1
                if played!=3:
                    rule['network breaks it']+=1; rgain+=mv[3][0]-mv[played][0]
                    if len(rex)<3: rex.append((cc,mv[3][0],mv[played][0]))
                else: rule['network follows it']+=1
print(games,'games.',len(drops),'boards where an end drop beats every other move by 0.02 or more')
d=drops
print('   board full: %.0f%%; one free cell: %.0f%%; two or more: %.0f%%'%(100*np.mean([x[1]==0 for x in d]),100*np.mean([x[1]==1 for x in d]),100*np.mean([x[1]>=2 for x in d])))
print('   no pair in any row: %.0f%%; every pair stands in the end column that drops: %.0f%%'%(100*np.mean([x[2]==0 for x in d]),100*np.mean([x[3] for x in d])))
print('   the network plays the drop on %.0f%% of them; mean gain of the drop over the best other move %.3f'%(100*np.mean([x[4] for x in d]),np.mean([x[0] for x in d])))
alt=collections.Counter()
for g,empt,nh,oe,pl,cc,mv,played in d:
    if not pl: alt['LRUD'[played]]+=1
print('   when the network declines it plays:',dict(alt))
print('the narrow rule (an end drop or one other move, and the other move leaves a board with no pair once a 2 lands: press down):',dict(rule),'; overruling the network gains %.2f wins per 100 games'%(100*rgain/games))
for cc,a,bv in rex: print('     ',fmt(cc),' down %.3f, network %.3f'%(a,bv))
