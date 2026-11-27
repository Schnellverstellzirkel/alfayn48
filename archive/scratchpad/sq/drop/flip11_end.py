# flip11_end.py (Lean 2026-11-26): after the first divergence of each st11k_nd2 flip, how each side ends: moves to the end,
# st11k moves (table 2) after the divergence, the last st11k move, whether the 2048 was made, the sum at the end and its largest tiles.
import re, collections
D='/mnt/steamlibrary/g2048math/lean_flip11/'; T='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/drop/flip11_div.txt'
def src(p): return sorted((int(x[1]), int(x[2],16), int(x[3],16), int(x[4]), int(x[5])) for x in (r.split() for r in open(p)) if len(x)>=6)
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def tsum(b): return sum(1<<v for v in cells(b) if v)
def side(S, k):
    t2=[i for i in range(k, len(S)) if S[i][4]==2 and S[i][3] in (1,2,3)]
    m2048=next((i for i in range(k, len(S)) if 11 in cells(S[i][2]) and 11 not in cells(S[i][1])), None)
    last=S[-1]; return dict(n=len(S)-k, t2=len(t2), lastt2=(t2[-1]-k if t2 else -1), m2048=(m2048-k if m2048 is not None else -1),
        endsum=tsum(last[2]), top=sorted((v for v in cells(last[2]) if v>=10), reverse=True), left=(len(S)-1-t2[-1] if t2 else -1))
C=collections.Counter(); rows=[]
for l in open(T):
    if not l.startswith(('gained','lost')): continue
    w=l.split(); res=w[0]; g=int(w[2]); k=int(w[4])
    A=side(src(f'{D}a{g}.src'),k); B=side(src(f'{D}b{g}.src'),k)
    loser=A if res=='lost' else B; winner=B if res=='lost' else A
    where='died in st11k range' if loser['m2048']<0 and loser['endsum']<=31232 else ('died after its 2048' if loser['m2048']>=0 else 'died above 31232 without a 2048')
    C[(res, where)]+=1
    rows.append(f"{res:6} g{g} loser: {loser['n']} moves to the end, {loser['t2']} st11k moves, {loser['left']} moves after its last st11k move, 2048 at {loser['m2048']}, end sum {loser['endsum']} top {loser['top']} | winner: 2048 at {winner['m2048']}, st11k moves {winner['t2']}")
for k in sorted(C): print(k, C[k])
L=[r for r in rows]; print('\n'.join(L[:12]))
import statistics as st
for res in ('gained','lost'):
    v=[int(re.search(r'(\d+) moves to the end',r).group(1)) for r in rows if r.startswith(res)]
    a=[int(re.search(r'(\d+) moves after its last',r).group(1)) for r in rows if r.startswith(res)]
    print(res, 'loser moves to the end median', st.median(v), '; moves after its last st11k move median', st.median(a))
