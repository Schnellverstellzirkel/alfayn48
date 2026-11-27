# flip11_exit.py (Lean 2026-11-26): for each st11k_nd2 flip and each side (arm a, base b), how the side leaves st11k after the
# first divergence: by making the 2048 (home or away), by an exit (the first move after the divergence that is not an st11k move,
# before any 2048), or by dying on an st11k move. Exits are counted by tile sum band, with the side's game outcome.
import collections
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def pack(c): return sum(v<<(4*i) for i,v in enumerate(c))
def pat8(p):
    def rot(c): return [c[4*(3-(i%4))+i//4] for i in range(16)]
    def flip(c): return [c[4*(i//4)+3-(i%4)] for i in range(16)]
    c=cells(p); out=[]
    for k in range(8):
        q=c
        for _ in range(k%4): q=rot(q)
        if k>=4: q=flip(q)
        out.append((sum(15<<(4*i) for i in range(16) if q[i]), pack(q)))
    return out
HOME=pat8(0xbcde)
def home(b): return any(b&m==q for m,q in HOME)

D='/mnt/steamlibrary/g2048math/lean_flip11/'; T='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/drop/flip11_div.txt'
def src(p): return sorted((int(x[1]), int(x[2],16), int(x[3],16), int(x[4]), int(x[5])) for x in (r.split() for r in open(p)) if len(x)>=6)
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def tsum(b): return sum(1<<v for v in cells(b) if v)
def how(S, k):
    for i in range(k, len(S)):
        m,b,x,c,u=S[i]
        if 11 in cells(x) and 11 not in cells(b): return ('2048', 'home' if home(x) else 'away', tsum(b), i-k)
        if not (u==2 and c in (1,2,3)): return ('exit', f'code {c} t{u}', tsum(b), i-k)
    return ('died on st11k', '', tsum(S[-1][1]), len(S)-k)
def band(s): return '<30592' if s<30592 else ('30592-30719' if s<30720 else ('30720-30783' if s<30784 else '30784+'))
C=collections.Counter(); X=[]
for l in open(T):
    if not l.startswith(('gained','lost')): continue
    w=l.split(); res=w[0]; g=int(w[2]); k=int(w[4])
    for sd in 'ab':
        h=how(src(f'{D}{sd}{g}.src'), k); won=(res=='gained')==(sd=='a')
        C[(sd, h[0], h[1] if h[0]=='2048' else '', 'won' if won else 'lost')]+=1
        if h[0]=='exit': C[(sd,'exit band',band(h[2]),'won' if won else 'lost')]+=1; X.append((sd,g,res,h))
for kk in sorted(C): print(kk, C[kk])
print(collections.Counter(h[1] for sd,g,res,h in X))
for x in X[:20]: print(x)
print('== where each side goes after st11k: uni6x hand-off (t3), plain search or frames (t9), death on st11k')
K=collections.Counter()
for l in open(T):
    if not l.startswith(('gained','lost')): continue
    w=l.split(); res=w[0]; g=int(w[2]); k=int(w[4])
    for sd in 'ab':
        h=how(src(f'{D}{sd}{g}.src'), k); won=(res=='gained')==(sd=='a')
        dest='death on st11k' if h[0]!='exit' else ('uni6x' if h[1].endswith('t3') else ('search/frame' if h[1].endswith('t9') else h[1]))
        K[(res, sd, dest, 'won' if won else 'lost')]+=1
for res in ('lost','gained'):
    for sd in 'ab':
        print(res, 'games,', 'arm' if sd=='a' else 'base', {f'{d} {o}': K[(res,sd,d,o)] for d in ('uni6x','search/frame','death on st11k') for o in ('won','lost') if K[(res,sd,d,o)]})
