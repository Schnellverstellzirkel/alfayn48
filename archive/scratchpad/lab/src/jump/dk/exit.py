import sys, collections
sys.path.insert(0, '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/lab/src/jump/dk')
from shape import dec, slide, CORN, am
f=sys.argv[1]; ka,kb=sys.argv[2],sys.argv[3]
name={7:'build 128',6:'build 64',5:'build 32',4:'build 16'}
def cor(c): return max(range(9),key=lambda i:c[i]) in CORN
S=collections.defaultdict(lambda: collections.defaultdict(float))
for l in open(f):
    p=l.rstrip('\n').split('\t'); sg=int(p[1])
    if sg not in name: continue
    ma,mb,mo=float(p[3]),float(p[4]),float(p[5])
    mv=[None if p[6+6*d]=='NA' else [float(x) for x in p[6+6*d:12+6*d]] for d in range(4)]
    qs=[None if m is None else m[0] for m in mv]; qa=[None if m is None else m[1] for m in mv]; qb=[None if m is None else m[2] for m in mv]
    c=dec(int(p[0],16))
    if not cor(c): continue
    a1,a8,o=am(qa),am(qb),am(qs)
    if a8 is None: continue
    keeps=[d for d in range(4) if qs[d] is not None and cor(slide(c,d))]
    s=S[sg]; s['cornered']+=mb
    if cor(slide(c,a8)) or not keeps: continue
    s['exit']+=mb; s['a keeps']+=mb*(a1 in keeps); s['V* keeps']+=mb*(o in keeps)
    s['loss']+=mb*(qs[o]-qs[a8])
    kb_=max(keeps,key=lambda d:qs[d])
    s['V* gap keep-exit']+=mb*(qs[kb_]-qs[a8])
    v=lambda q:(q+1000)/2000
    s['err a exit']+=mb*(v(qa[a8])-qs[a8]); s['err a keep']+=mb*(v(qa[kb_])-qs[kb_])
    s['err b exit']+=mb*(v(qb[a8])-qs[a8]); s['err b keep']+=mb*(v(qb[kb_])-qs[kb_])
for sg in sorted(S,reverse=True):
    s=S[sg]; e=s['exit']
    if not e: continue
    print(f"{name[sg]}: cornered visits {s['cornered']:.2f}; depth-{kb} exits {e:.3f} ({e/s['cornered']:.3f}); on those, depth {ka} keeps {s['a keeps']/e:.2f}, V* keeps {s['V* keeps']/e:.2f}; loss {100*s['loss']:.3f} pts; V* best keep minus exit {s['V* gap keep-exit']/e:+.4f}")
    print(f"   value minus V* (win prob): depth {ka} exit {s['err a exit']/e:+.4f} keep {s['err a keep']/e:+.4f}; depth {kb} exit {s['err b exit']/e:+.4f} keep {s['err b keep']/e:+.4f}")
