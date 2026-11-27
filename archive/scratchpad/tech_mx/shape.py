# techniques agent A: what the record player's differing moves do on our boards
import re, collections
D='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_mx'
def ex(b): return [(b>>(4*i))&15 for i in range(16)]
ours=[l.split() for l in open(D+'/boards.txt')]
mx=[re.findall(r'[0-9a-f]{16}', l) for l in open(D+'/mxout.txt') if re.search(r'[0-9a-f]{16} [0-9a-f]{16}', l)]
def top4(c):
    k=sorted(range(16), key=lambda i: -c[i])[:4]; rows={i//4 for i in k}; cols={i%4 for i in k}
    if len(rows)==1 or len(cols)==1: return 'line'
    if len(rows)==2 and len(cols)==2: return 'block'
    return 'other'
def corner(c): return c.index(max(c)) in (0,3,12,15)
def dirn(b,x):
    # direction: which way the 16384's line moved: compare cells of the max tile
    return None
C=collections.Counter(); n=0
for o,m in zip(ours,mx):
    if o[4]==m[1]: continue
    n+=1; b=ex(int(o[3],16)); xo=ex(int(o[4],16)); xt=ex(int(m[1],16))
    C['ours keeps top4 '+top4(xo)]+=1; C['theirs makes top4 '+top4(xt)]+=1
    C['ours moves a chain tile (2048+)']+= any(xo[i]!=b[i] and b[i]>=11 for i in range(16))
    C['theirs moves a chain tile (2048+)']+= any(xt[i]!=b[i] and b[i]>=11 for i in range(16))
    C['theirs moves the 16384']+= xt.index(14)!=b.index(14) if 14 in xt else 0
    C['ours moves the 16384']+= xo.index(14)!=b.index(14) if 14 in xo else 0
    C['ours merges']+= sum(1 for v in xo if v)<sum(1 for v in b if v); C['theirs merges']+= sum(1 for v in xt if v)<sum(1 for v in b if v)
    C['ours empty after']+=xo.count(0); C['theirs empty after']+=xt.count(0)
print(n,'differing boards')
for k in sorted(C): print(f"  {k}: {C[k] if 'empty' not in k else round(C[k]/n,2)}{'' if 'empty' in k else f' ({100*C[k]/n:.0f}%)'}")
