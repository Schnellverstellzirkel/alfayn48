# oracle mining: the record search's move against ours on our late boards. Writes or_labels.txt for the networks agent:
# board (hex, our encoding, to move), tile sum, our game won, our move, record move, record scores L R U D, depth, source, class
# class: same / tie (record gap under max(8, 0.5%)) / clear / big (record gap over 1000: our move loses structure in its horizon)
import numpy as np, sys, collections
X=sys.argv[1]; P=np.fromfile(X+'/or.bin','<u8'); I=np.loadtxt(X+'/or.idx',dtype=np.int64); D='LRUD'
out=open(X+'/or_labels.txt','w'); C=collections.defaultdict(collections.Counter); W=collections.defaultdict(list)
for l in open(X+'/or.out'):
    l=l.split(); k=int(l[0]); our,th=l[1],l[2]; sc=[int(x) for x in l[8:12]]
    if our not in D: continue
    so=sc[D.index(our)]; st=sc[D.index(th)] if th in D else so; gap=st-so
    cl='same' if our==th else ('tie' if gap<=max(8,abs(st)*0.005) else ('big' if gap>1000 else 'clear'))
    s=I[k,0]; band=28672 if s<30720 else (30720 if s<31744 else (31744 if s<32512 else 32512))
    C[band][cl]+=1; C[band]['n']+=1; W[(band,cl)].append(I[k,1])
    out.write(f"{int(P[k]):016x} {s} {I[k,1]} {our} {th} {' '.join(map(str,sc))} {l[4]} {l[3]} {cl}\n")
for b in sorted(C):
    c=C[b]; n=c['n']; print(f"band {b}: {n} | same {100*c['same']/n:.1f}% tie {100*c['tie']/n:.1f}% clear {100*c['clear']/n:.1f}% big {100*c['big']/n:.2f}% | our win on big boards {np.mean(W[(b,'big')]) if W[(b,'big')] else float('nan'):.2f}, on same boards {np.mean(W[(b,'same')]):.3f}")
