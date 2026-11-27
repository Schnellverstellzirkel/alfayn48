# tgsplit.py: the tailguard arm's fired games split by their first fire (where the arm leaves the base path):
# tail merge partner (an equal tile in the tail's row or column with only empty cells between), tile sum band,
# the feeder tile that the base move cut off (2 or 4 against 8 and up), and the tail index. Gained, lost and net per cell.
import glob, collections, sys
D='/mnt/steamlibrary/g2048math/techA/free11/tg_own2'; B='/mnt/steamlibrary/g2048math/traces/reread/own16384_2/base.out'
base=[l.split()[0]=='1' for l in open(B)]
arm={}
for o in glob.glob(D+'/s2_*.out'):
    f=int(o.split('_')[-1].split('.')[0])
    for i,l in enumerate(open(o)): arm[f+i]=l.split()[0]=='1'
first={}
for lg in glob.glob(D+'/s2_*.log'):
    for l in open(lg):
        if l.startswith('tailguard '):
            p=l.split(); g=int(p[1]); mv=int(p[2])
            if g not in first or mv<first[g][0]: first[g]=(mv,int(p[3],16),int(p[4]),int(p[5]))
def c(b,i): return (b>>(4*i))&15
def snake(b):
    mi=max(range(16),key=lambda i:(c(b,i),-i))
    mi=0
    for i in range(16):
        if c(b,i)>c(b,mi): mi=i
    r,cc=divmod(mi,4); dr=1 if r==0 else -1; dc=1 if cc==0 else -1; at=lambda x,y:x*4+y
    rows=c(b,at(r,cc+dc))>=c(b,at(r+dr,cc)); p=[]
    for k in range(4):
        line=[at(r+dr*k,cc+dc*j) if rows else at(r+dr*j,cc+dc*k) for j in range(4)]
        if k%2: line=line[::-1]
        p+=line
    return p
def partner(b,q):
    v=c(b,q); r,cc=divmod(q,4)
    for dr,dc in ((0,1),(0,-1),(1,0),(-1,0)):
        x,y=r+dr,cc+dc
        while 0<=x<4 and 0<=y<4:
            w=c(b,x*4+y)
            if w:
                if w==v: return True
                break
            x+=dr; y+=dc
    return False
def mvb(b,d):
    sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k'); import g as G; return G.mv(b,d)
def partner1(b,q):
    # within one move: some legal move (no spawn) leaves the tail tile in its cell with an equal tile in line and only empty cells between
    v=c(b,q)
    for d in range(4):
        a=mvb(b,d)
        if a!=b and c(a,q)==v and partner(a,q): return True
    return False
def anyeq(b,q): return sum(1 for i in range(16) if i!=q and c(b,i)==c(b,q))>0
def tsum(b): return sum(1<<c(b,i) for i in range(16) if c(b,i))
def band(s): return '<29800' if s<29800 else '29800-30599' if s<30600 else '30600-30699' if s<30700 else '30700+'
rows=[]
for g,(mv,b,nd,tl) in first.items():
    p=snake(b); fc=p[tl+1]; ft=c(b,fc)
    rows.append(dict(g=g,gain=arm[g] and not base[g],lose=base[g] and not arm[g],partner='partner' if partner(b,p[tl]) else 'no partner',
                     band=band(tsum(b)),feed='feeder 2/4' if ft<=2 else 'feeder 8+',p1='partner in 1 move' if partner1(b,p[tl]) else 'none in 1 move',eq='equal tile on board' if anyeq(b,p[tl]) else 'no equal tile',ft=f'feeder {1<<ft}',tail=f'tail idx {tl}'))
print(f'fired games {len(rows)}, gained {sum(r["gain"] for r in rows)}, lost {sum(r["lose"] for r in rows)}')
def show(keys):
    t=collections.defaultdict(lambda:[0,0,0])
    for r in rows:
        k=' | '.join(r[x] for x in keys); t[k][0]+=1; t[k][1]+=r['gain']; t[k][2]+=r['lose']
    print('== split by',' x '.join(keys))
    for k in sorted(t): n,a,l=t[k]; print(f'   {k:50s} games {n:5d}  +{a:3d} -{l:3d}  net {a-l:+d}')
for ks in (['p1'],['eq'],['ft'],['p1','feed'],['eq','feed'],['tail','feed']): show(ks)
