# mklate.py (tech A, coordinator 2026-11-25): our lost free12 games inside data's 562-root reach (f12_roots10.bin = the free12 entry of
# every 10th game with free12 decisions over the sorted r4 traces, as opt3/f12trace.py numbers them). For each game whose stage is lost
# (no afterstate with two 2048s), the last 40 decisions before death: every legal move's afterstate goes to a FREE_PROBE file.
# Probe line: label (gid, moves to death, move letter with * for ours) afterstate board.  Also writes games.txt (gid file game won ndec).
import numpy as np, glob
def line(l):
    t=[x for x in l if x]; o=[]; i=0
    while i<len(t):
        if i+1<len(t) and t[i]==t[i+1]: o.append(t[i]+1); i+=2
        else: o.append(t[i]); i+=1
    return o+[0]*(4-len(o))
def moves(b):
    c=[(b>>(4*i))&15 for i in range(16)]; res=[]
    for name in 'LRUD':
        n=[0]*16
        for k in range(4):
            idx=[4*k+j for j in range(4)] if name in 'LR' else [4*j+k for j in range(4)]
            if name in 'RD': idx=idx[::-1]
            for i,x in zip(idx,line([c[i] for i in idx])): n[i]=x
        a=sum(x<<(4*i) for i,x in enumerate(n))
        if a!=b: res.append((name,a))
    return res
def f12(b):
    c=sorted(((b>>(4*i))&15 for i in range(16)),reverse=True); return c[:4]==[14,13,12,11] and c[4]<11
def n11(b): return sum(1 for i in range(16) if (b>>(4*i))&15==11)
roots=[int(x) for x in np.fromfile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/f12_roots10.bin','<u8')]
gid=0; P=open('probe_late.txt','w'); G=open('games.txt','w'); nl=0; npb=0; bad=0
P.write("# gid moves_to_death move(* = ours) afterstate board\n")
for f in sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin')):
    d=np.fromfile(f,'<u8'); z=np.flatnonzero(d==0); st=np.r_[0,z+1]; en=np.r_[z,len(d)]
    for gi,(a,b) in enumerate(zip(st,en)):
        if b-a<2: continue
        g=[int(x) for x in d[a:b]]
        idx=[i for i in range(0,len(g),2) if f12(g[i])]
        if not idx: continue
        if gid%10==0:
            if g[idx[0]]!=roots[gid//10]: bad+=1
            last=idx[-1]+1; won=last<len(g) and n11(g[last])>=2
            G.write(f"{gid} {f.split('/')[-1]} {gi} {int(won)} {len(idx)}\n")
            if not won:
                nl+=1
                dec=[i for i in range(0,len(g)-1,2)]   # boards with a played afterstate
                for i in dec[-40:]:
                    if not f12(g[i]): continue
                    mtd=len(dec)-dec.index(i)
                    for name,af in moves(g[i]):
                        P.write(f"{gid} {mtd} {name}{'*' if af==g[i+1] else ''} {af:016x} {g[i]:016x}\n"); npb+=1
        gid+=1
print(gid,'games with free12 decisions;',(gid+9)//10,'root games; entry mismatches',bad,'; lost root games',nl,'; probes',npb)
