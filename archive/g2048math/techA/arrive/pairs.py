# pairs.py: matched arrival pairs for Lean's row-against-square solve. For each record arrival (square frames mostly), our row
# arrivals (EDCB on one edge) whose small tiles are the same multiset; one match per record board (the first unused, in trace order).
# pairs.txt: pair rec_src rec_geom rec_won(source) rec_replay(-1 = none) rec_board our_src our_won our_board small_multiset
from collections import defaultdict
A=[l.split() for l in open('arr.txt')]
def ms(h):
    h=int(h,16); return tuple(sorted(((h>>(4*i))&15) for i in range(16) if 0<(h>>(4*i))&15<11))
ours=defaultdict(list)
for x in A:
    if x[0]=='ours' and x[4]=='EDCB/..../..../....': ours[ms(x[11])].append(x)
used=defaultdict(int); out=open('pairs.txt','w'); n=0; geo=defaultdict(int)
for x in A:
    if x[0]=='ours': continue
    m=ms(x[11]); L=ours.get(m,[])
    if used[m]>=len(L): continue
    o=L[used[m]]; used[m]+=1; n+=1; geo[x[4]]+=1
    out.write(f"{n} {x[1]} {x[4]} {x[2]} {x[3]} {x[11]} {o[1]} {o[2]} {o[11]} {'.'.join(str(1<<v) for v in m)}\n")
rec=sum(1 for x in A if x[0]!='ours')
print(n,'pairs of',rec,'record arrivals;',dict(sorted(geo.items(),key=lambda x:-x[1])[:5]))
