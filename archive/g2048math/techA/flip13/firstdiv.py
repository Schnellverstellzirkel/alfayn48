# firstdiv.py: per flipped game, walk the control's boards in the st13c window and find the first board where the deciding mask
# advice (first advising table and its moves) differs between the live tables (old.adv) and the arm's (new.adv).
# Kinds at that board: sure = the control's move is not allowed by the new advice (the arm must play another move there, unless
# the new advice is empty and a later chooser happens to pick the same move); same = the new advice forces the control's move
# (no divergence, go on); amb = the control's move is allowed among several new moves (the search decides: needs the replay).
import sys, collections
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from g import *
exec(open('/mnt/steamlibrary/g2048math/techA/win16/deathgate.py').read().split("for f in")[0])
F={int(l.split()[0]):l.split() for l in open('flips.txt')}
O=collections.defaultdict(list)
for lo,ln in zip(open('old.adv'),open('new.adv')):
    a=lo.split(); b=ln.split(); assert a[:5]==b[:5]
    O[int(a[1].split('_')[1])].append((int(a[0],16),int(a[2]),int(a[3]),a[4],(a[6],a[7]),(b[6],b[7])))
res={}
for g,rows in O.items():
    out=None; amb=[]
    for bd,k,s,pl,old,new in rows:
        if old==new: continue
        om=set(old[1]) if old[0]!='none' else None; nm=set(new[1]) if new[0]!='none' else None
        if nm is not None and len(nm)==1 and pl in nm: continue          # same forced move
        if nm is not None and pl in nm: amb.append((k,s)); continue        # the search decides among the new moves
        # the control's move is not allowed (or the new advice is empty): divergence here (sure), unless the new advice is none
        d=NAMES.index(pl); pd=pdie(mv(bd,d))
        wid = nm is not None and om is not None and bool(nm-om)
        exitmv = ''.join(sorted(nm-om)) if (nm is not None and om is not None) else ''
        if nm is None: kind='c-none'
        elif pd>=0.5: kind='a-dies'
        elif wid: kind='b-wider'
        else: kind='c-narrow'
        out=(k,s,pl,old,new,round(pd,2),kind,len(amb)); break
    res[g]=out if out else ('nodiv',len(amb))
C=collections.Counter()
for g,r in res.items():
    gained=F[g][1]=='0'
    kind = r[6] if r[0]!='nodiv' else 'nodiv'
    ambfirst = r[0]!='nodiv' and r[7]>0
    C[(kind,'amb before' if (ambfirst or r[0]=='nodiv' and r[1]>0) else 'clean','gained' if gained else 'lost')]+=1
for k in sorted(C): print(k, C[k])
import pickle; pickle.dump(res,open('firstdiv.pkl','wb'))
