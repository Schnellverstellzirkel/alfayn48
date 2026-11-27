import sys, collections
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/dk')
from shape import dec, slide, CORN, am
name={7:'build 128',6:'build 64',5:'build 32',4:'build 16'}
def cor(c): return max(range(9),key=lambda i:c[i]) in CORN
S=collections.defaultdict(lambda: collections.defaultdict(float))
for l in open(sys.argv[1]):
    p=l.rstrip('\n').split('\t'); sg=int(p[1])
    if sg not in name: continue
    ma,mb,mo=float(p[3]),float(p[4]),float(p[5])
    mv=[None if p[6+6*d]=='NA' else [float(x) for x in p[6+6*d:12+6*d]] for d in range(4)]
    qs=[None if m is None else m[0] for m in mv]; qa=[None if m is None else m[1] for m in mv]; qb=[None if m is None else m[2] for m in mv]
    c=dec(int(p[0],16))
    if not cor(c): continue
    a4,a8,o=am(qa),am(qb),am(qs)
    keeps=[d for d in range(4) if qs[d] is not None and cor(slide(c,d))]
    if a4 is None or not keeps: continue
    s=S[sg]; s['corn4']+=ma
    if cor(slide(c,a4)): continue
    s['exit4']+=ma; s['d8 keeps']+=ma*(a8 in keeps); s['V* keeps']+=ma*(o in keeps)
    s['loss4']+=ma*(qs[o]-qs[a4]); s['loss8']+=ma*(qs[o]-qs[a8])
for sg in sorted(S,reverse=True):
    s=S[sg]; e=s['exit4']
    if e: print(f"{name[sg]}: depth-4 exits {e:.3f} of {s['corn4']:.2f} cornered visits ({e/s['corn4']:.3f}); on those depth 8 keeps {s['d8 keeps']/e:.2f}, V* keeps {s['V* keeps']/e:.2f}; V* loss of the depth-4 move {100*s['loss4']:.3f} pts, of the depth-8 move {100*s['loss8']:.3f} pts")
