# flip_u6.py (Lean 2026-11-27): the st11k_nd2 flip analysis on networks' existing uni6x sums1 flip replays (u6flip/rep, stack4u6 arm
# against stack4n base, own26880 seed 1; flips.txt "game base_won arm_won"). Per replayed game: the first divergence, the live and
# sums1 uni6x sets there (dropstat probe), and how each side leaves uni6x (table 3) after it: the 32768 made, the cascade (two equal
# tiles of 1024 or more, --dup 10), an open exit (by tile sum), or death on uni6x moves. Analysis of files on disk only.
import collections, subprocess, os
U='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/u6flip/'
M='/mnt/steamlibrary/g2048math/'; LIVE=M+'blk/uni6x'; NEW='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/lean_exits/uni6x_ss1b64'
F={int(l.split()[0]): ('gained' if l.split()[2]=='1' else 'lost') for l in open(U+'flips.txt')}
def src(p): return sorted((int(x[1]), int(x[2],16), int(x[3],16), int(x[4]), int(x[5])) for x in (r.split() for r in open(p)) if len(x)>=6)
def cells(b): return [(b>>(4*i))&15 for i in range(16)]
def tsum(b): return sum(1<<v for v in cells(b) if v)
def dup(b): c=collections.Counter(v for v in cells(b) if 10<=v<15); return any(n>=2 for n in c.values())
def leave(S,k):
    last=None
    for i in range(k,len(S)):
        m,b,x,c,u=S[i]
        if u==3 and c in (1,2,3): last=x; continue
        break
    else: return 'died on uni6x', None
    if last is None: return 'no uni6x move', None
    if 15 in cells(last): return '32768 made', tsum(last)
    if dup(last): return 'cascade', tsum(last)
    s=tsum(last); return ('open exit 32768+' if s>=32768 else ('open exit 31744-32767' if s>=31744 else 'open exit <31744')), s
R=[]
for g in sorted(F):
    a,b=f'{U}rep/stack4u6_{g}.src', f'{U}rep/stack4n_{g}.src'
    if not (os.path.exists(a) and os.path.exists(b) and os.path.getsize(a) and os.path.getsize(b)): continue
    A,B=src(a),src(b); k=next((i for i in range(min(len(A),len(B))) if A[i][2]!=B[i][2]),None)
    if k is None: R.append((g,None)); continue
    R.append((g,k,A[k][1],A[k][3],A[k][4],B[k][3],B[k][4],leave(A,k),leave(B,k)))
hexes=sorted({f'{r[2]:016x}' for r in R if r[1] is not None})
out=subprocess.run([M+'tgt_lean/release/dropstat','probe',LIVE,NEW,'--']+hexes,capture_output=True,text=True).stdout.splitlines()
PR={l.split()[0]:l for l in out}
C=collections.Counter(); L=[]
for r in R:
    if r[1] is None: C[('nodiv',F[r[0]])]+=1; continue
    g,k,bd,ca,ta,cb,tb,la,lb=r; p=PR[f'{bd:016x}'].split(' | '); s=int(p[0].split()[2]); live=p[1].split(': ')[1]; new=p[2].split(': ')[1]
    C[(F[g],'arm',la[0])]+=1; C[(F[g],'base',lb[0])]+=1; C[(F[g],'div table', f'arm t{ta} base t{tb}')]+=1
    L.append(f"{F[g]:6} game {g} move {k} sum {s} | live {live} sums1 {new} | arm code {ca} t{ta}, base code {cb} t{tb} | arm leaves uni6x: {la[0]} {la[1] or ''} | base: {lb[0]} {lb[1] or ''}")
print(f"{len(R)} replayed flips of {len(F)}")
for res in ('lost','gained'):
    for sd in ('arm','base'): print(res, sd, {k[2]:n for k,n in sorted(C.items()) if k[0]==res and k[1]==sd})
print({k:n for k,n in C.items() if k[1]=='div table' or k[0]=='nodiv'})
print('\n'.join(L))
