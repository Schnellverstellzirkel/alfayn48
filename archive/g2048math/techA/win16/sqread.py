# sqread.py: st13c and st12i probe values (probe_st13c.txt, probe_st12i.txt; repr_probeu --probe, values on the turned board) of
# every move on the lost games' boards where the played move survives the next 2 spawns at least 0.1 below the best move (full_L.s3),
# mapped back to the real moves. Shows whether the table values the safe move at about 0 (out of its reach) or prefers the gamble.
import sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
exec(open('/mnt/steamlibrary/g2048math/techA/arr32k/probe_read.py').read().split('ev={}')[0])
exec('def mapped'+open('/mnt/steamlibrary/g2048math/techA/arr32k/probe_read.py').read().split('def mapped')[1].split('R={}')[0])
W={}
for l in open('full_L.s3'):
    p=l.split(); q=[float(x) for x in p[6:10]]; best=float(p[11]); d=NAMES.index(p[4])
    if best-q[d]>=0.1: W[int(p[0],16)]=(p[1],p[3],p[4],q)
for f in ('probe_st13c.txt','probe_st12i.txt'):
    try: L=open(f).read().splitlines()
    except OSError: print(f,'missing'); continue
    n=0
    for l in L:
        p=l.split(); b=int(p[0],16)
        if b not in W: continue
        g,s,pl,q=W[b]; m=mapped(b,[float(x) for x in p[2:6]],int(p[6])); n+=1
        vs=' '.join(f'{NAMES[d]} {m[d]:.4f} (S2 {q[d]:.3f})' for d in sorted(m)) if m else 'no map'
        print(f'{f[6:11]} {g:7s} {s} played {pl} | {vs} | {grid(b).replace(chr(10)," / ")}')
    print(f, n, 'boards in the table of', len(W))
