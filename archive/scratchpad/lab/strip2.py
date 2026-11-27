from oracle import *
import collections
L='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab'
o=Oracle(f'{L}/s24_7',2,4,7)
def c(t): return ''.join('.' if v==0 else str(v) for v in t[:4])+'/'+''.join('.' if v==0 else str(v) for v in t[4:])
rng=random.Random(7)
for g in range(40):
    won,hist,last=o.play(rng)
    if won and len(hist)>60: break
print('one game won with best play (top row is against the large tiles; exponents: 1 is the 2, 6 is the 64):')
line=''
for i,(t,d) in enumerate(hist):
    line+=f"{c(t)} {d} {o.val(t):.2f} | "
    if i%6==5: print(' ',line); line=''
print(' ',line,c(last))
# where the largest tile lives, and when best play presses up
rng=random.Random(3); top=0; tot=0; upm=collections.Counter(); upn=0; chain_top=collections.Counter()
for g in range(1500):
    won,hist,last=o.play(rng)
    for t,d in hist:
        if max(t)>=4:
            tot+=1; top+= t.index(max(t))<4
        if d=='U':
            upn+=1; a,w,mg=o.move(t,2)
            lifted=[t[i+4] for i in range(4) if t[i+4] and t[i]==0]; merged=[t[i] for i in range(4) if t[i] and t[i]==t[i+4]]
            upm['only merges into the top row' if merged and not lifted else ('only lifts into holes' if lifted and not merged else 'both')]+=1
print(f'largest tile (16 or more) is in the row against the large tiles on {100*top/tot:.1f}% of the moves')
print('what an up move does:',{k:f'{100*v/upn:.1f}%' for k,v in upm.items()})
