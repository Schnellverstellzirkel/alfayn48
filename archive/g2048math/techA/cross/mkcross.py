# mkcross.py: cross-play pools for the 30720 stage. A = our r4 games (traces/r4_s300*.bin), B = the record's own standalone games
# (tech_x30 rerd = README settings, all 24; reree, 76 drawn). Start = the first afterstate holding 16384 8192 4096 2048 once each
# (nothing bigger). Each start comes with the line that followed it in the source game (A0 B1 A1 B2 ... our cell order, 0 at the
# end) so the replay can follow the source spawns while the record's moves agree with the source moves.
# Writes lines_w0.bin / lines_w1.bin (games interleaved A B B A A B ...), meta_w*.txt (side source game won startsum).
import numpy as np, glob
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/tech_x30'
sh=np.arange(16,dtype=np.uint64)*np.uint64(4)
def starts(files, wonf):
    rows=[]; gi=0
    for f in files:
        d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z[:-1]+1]
        for a0,e0 in zip(st,z):
            g=d[a0:e0]; w=wonf(g,gi); gi+=1
            if len(g)<6: continue
            A=g[1::2]; c=((A[:,None]>>sh)&np.uint64(15)).astype(np.int64)
            ok=(c.max(1)<15)
            for e in (14,13,12,11): ok&=(c==e).sum(1)==1
            k=np.flatnonzero(ok)
            if len(k)==0: continue
            j=2*k[0]+1   # index of that afterstate in g
            s=int(np.where(c[k[0]]>0,1<<c[k[0]],0).sum())
            rows.append((f.split('/')[-1]+':'+str(gi-1), w, s, g[j:].astype('<u8')))
    return rows
A=starts(sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')), lambda g,i:int((((g[-1]>>sh)&np.uint64(15)).max())>=15))
won_rerd=[int(l.split()[1]) for w in (0,1) for l in open(f'/mnt/steamlibrary/g2048math/techA/recdisp/rerd_{w}.out')]   # the snapshot that matches the traces
won_reree=[int(l.split()[1]) for w in (0,1,2,3) for l in open(f'/mnt/steamlibrary/g2048math/techA/recdisp/reree_{w}.out')]
Br=starts([f'/mnt/steamlibrary/g2048math/techA/recdisp/rerd_{w}.trace' for w in (0,1)], lambda g,i:won_rerd[i])
Be=starts([f'/mnt/steamlibrary/g2048math/techA/recdisp/reree_{w}.trace' for w in (0,1,2,3)], lambda g,i:won_reree[i])
rng=np.random.default_rng(30720)
Asel=[A[i] for i in rng.choice(len(A),100,replace=False)]
Bsel=Br+[Be[i] for i in rng.choice(len(Be),100-len(Br),replace=False)]
rng.shuffle(Bsel)
print(f"ours: {len(A)} games reach the 30720 chain, our win from it {np.mean([r[1] for r in A]):.3f}; sample {np.mean([r[1] for r in Asel]):.3f}")
print(f"record: rerd {len(Br)} (win {np.mean([r[1] for r in Br]):.3f}), reree {len(Be)} (win {np.mean([r[1] for r in Be]):.3f}); sample {np.mean([r[1] for r in Bsel]):.3f}")
order=[]
for i in range(100): order+= [('A',Asel[i]),('B',Bsel[i])] if i%2==0 else [('B',Bsel[i]),('A',Asel[i])]
for w in (0,1):
    L=order[w::2]; buf=[]; m=open(f'meta_w{w}.txt','w')
    for side,(src,won,s,line) in L:
        buf.append(np.append(line,np.uint64(0)).astype('<u8')); m.write(f"{side} {src} {won} {s}\n")
    np.concatenate(buf).tofile(f'lines_w{w}.bin')
    print("worker",w,len(L),"games:",sum(1 for x in L if x[0]=='A'),"ours,",sum(1 for x in L if x[0]=='B'),"record")
