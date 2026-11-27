from oracle import *
import collections
L='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab'
o=Oracle(f'{L}/s24_7',2,4,7); rng=random.Random(9); cnt=collections.Counter()
for g in range(1500):
    won,hist,last=o.play(rng)
    for t,d in hist:
        mv=o.moves(t); val,a,w,mg=mv[d]
        if w: continue
        if all(a[:4]) and a[:4]==sorted(a[:4]) and a[3]>=5 and sum(1 for v in a[4:] if v)==2: cnt[tuple(a)]+=1
print('the three most frequent boards of best play with a full sorted register and two tiles in the feeder, before the new tile lands:')
for a,n in cnt.most_common(3):
    a=list(a); print('  ',o.fmt(a),f'({n} times) value before the landing {o.after(a):.3f}')
    for j in range(8):
        if a[j]: continue
        b2=a[:j]+[1]+a[j+1:]; b4=a[:j]+[2]+a[j+1:]
        print(f"       new tile on feeder cell {j-4+1} (from the left): a 2 gives {o.val(b2):.3f}, a 4 gives {o.val(b4):.3f}")
