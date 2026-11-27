# casrule.py (tech A 2026-11-27, task 3): the rule behind sqX's gain. In the control (sq8y), the first board of each game, at tile sum
# 32768 or more and before the terminal, where a legal move merges two 128s or two 256s and the afterstate's arrangement is outside
# sq8y's list (so sq8y cannot play it). Does sqX hold that arrangement, what does the arm play on the same board (when both arms
# still share the game there), and how do both arms end.
import sys, collections, io, contextlib
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/sqx'); sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/free11')
with contextlib.redirect_stdout(io.StringIO()):
    from sqexit import g1, g0, cells, tsum, term, w0, w1, D, a8, aX, grid, orient, turn, name
from f11lib import mv, syms
def cls(b): x=min(syms([v if v>=8 else 0 for v in cells(b)])); return 0 if x in a8 else 1 if x in aX else 2
def pairmerge(b,a):
    cb=collections.Counter(v for v in cells(b) if v in (7,8)); ca=collections.Counter(v for v in cells(a) if v in (7,8,9))
    for e in (8,7):
        if cb[e]>=2 and ca[e]<=cb[e]-2: return e
    return 0
T=collections.defaultdict(lambda:[0,0,0]); ex=collections.defaultdict(list); n_av=0
for i,g in enumerate(g0):
    div=int(D[i][1])*2 if i in D else None
    for j in range(0,len(g)-1,2):
        b=int(g[j])
        if term(b): break
        if tsum(b)<32768: continue
        found=None
        for d in 'LRUD':
            a=mv(b,d)
            if a==b: continue
            e=pairmerge(b,a)
            if e and cls(a)!=0: found=(d,a,e,cls(a)); break
        if not found: continue
        d,a,e,c=found; n_av+=1
        played=int(g[j+1])==a
        shared = div is None or j<=div-1          # both arms hold this board (it is at or before the first divergence)
        armtakes = shared and j+1<len(g1[i]) and int(g1[i][j+1])==a
        key=(f'pair of {1<<e}', 'sqX holds it' if c==1 else 'in neither list', 'the control plays it' if played else 'the control does not', ('the arm plays it' if armtakes else 'the arm does not') if shared else 'arms already apart')
        t=T[key]; t[0]+=1; t[1]+=int(w0[i]); t[2]+=int(w1[i])
        if len(ex[key])<2: p=orient(b); ex[key].append(f'game {i} sum {tsum(b)} {name(turn(b,p),turn(a,p))} | {grid(turn(b,p))}')
        break
print(f'control games with such a merge on offer: {n_av} of {len(g0)}')
for k,t in sorted(T.items(),key=lambda x:-x[1][0]):
    print(f'   {" | ".join(k):95s} games {t[0]:4d}  control wins {t[1]:4d} ({t[1]/t[0]:.3f})  arm wins {t[2]:4d} ({t[2]/t[0]:.3f})  net {t[2]-t[1]:+d}')
    for e in ex[k]: print('         ',e)
