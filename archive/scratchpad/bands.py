import sys
files=sys.argv[1:]
def load(f):
    out=[]
    for l in open(f):
        p=l.split()
        if not p or not p[0].isdigit() or len(p)<30: continue
        won=int(p[0]); v=[float(x) for x in p[4:37]]
        last=max([i for i,x in enumerate(v) if x!=0.0],default=-1)
        out.append((won,last))
    return out
names=[]; cols=[]
for f in files:
    g=load(f); n=len(g); c={}
    for won,last in g:
        if won: continue
        c[last]=c.get(last,0)+1
    cols.append((n,c)); names.append(f.split('luck_')[-1][:-4])
print('%-14s'%'band'+''.join('%18s'%x[:17] for x in names))
print('%-14s'%'games'+''.join('%18d'%n for n,_ in cols))
ks=sorted(set(k for _,c in cols for k in c))
for k in ks: print('%-14s'%('%d-%d'%(1024*k,1024*k+1023))+''.join('%17.2f%%'%(100*c.get(k,0)/n) for n,c in cols))
grp=[('16384-23551',range(16,23)),('23552-25599 (24576)',range(23,25)),('25600-27647',range(25,27)),('27648-29695 (28672)',range(27,29)),('29696-31743 (30720)',range(29,31)),('31744-32767',range(31,32)),('32768+',range(32,99))]
print()
for nm,r in grp: print('%-22s'%nm+''.join('%10.2f%%'%(100*sum(c.get(k,0) for k in r)/n) for n,c in cols))
print('%-22s'%'lost'+''.join('%10.2f%%'%(100*sum(c.values())/n) for n,c in cols))
