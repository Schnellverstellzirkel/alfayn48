import sys,re
txt=[l.split() for l in open(sys.argv[2]) if not l.startswith('#')]
L=open(sys.argv[1]).read().split('\n'); D='LRUD'
for i,l in enumerate(L):
    m=re.match(r'board (\d+) small (\d+) goal (\d+) cap sum (\d+): (FINITE|over cap at) (\d+) layers, (\d+) states, peak layer (\d+)',l)
    if not m: continue
    k=int(m.group(1)); t=txt[k]; played=int(t[5]); rep=t[6:10]
    s=f"board {k:4d} k={t[1]:>2} {t[3]:<13} goal {m.group(3):>4} {'fits' if m.group(5)=='FINITE' else 'OVER'} {int(m.group(7))/1e6:7.2f}M peak {int(m.group(8))/1e6:6.2f}M"
    if m.group(5)=='FINITE' and i+1<len(L) and 'moves' in L[i+1]:
        mv=L[i+1].split('moves ')[1].split(); vals=[float(x) if x!='-' else None for x in mv]
        legal=[v for v in vals if v is not None]; best=max(legal)
        diff=max(legal)-min(legal)>1e-4
        bm=[D[j] for j in range(4) if vals[j] is not None and vals[j]>=best-1e-6]
        s+=f" | exact {' '.join(mv)} best {''.join(bm)} played {D[played]} ({'agree' if D[played] in bm else ('DISAGREE by %.4f'%(best-vals[played]) if vals[played] is not None else 'played move illegal in the model')}) {'differ' if diff else 'all equal'} | replay {' '.join(rep)}"
    print(s)
