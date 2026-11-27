# gameloss.py DIR PN OUT1,OUT2 TRACE1 TRACE2...: per-game exact value lost in the st14 band (tech A, 2026-11-24, coordinator 22:52).
# DIR/orig.bin (gapfam, boards to move in trace order) and DIR/vals_PN.bin (gapread: image value of the played and the best move).
# Each original line is matched to its game by walking the traces' boards to move in order (orig is a subsequence of them).
import sys, numpy as np
D,PN=sys.argv[1],sys.argv[2]; outs=sys.argv[3].split(','); trs=sys.argv[4:]
o=np.fromfile(f"{D}/orig.bin",dtype='<u8'); v=np.fromfile(f"{D}/vals_{PN}.bin",dtype='<f4').reshape(-1,2); assert len(v)==len(o)
won=[[l.startswith('1') for l in open(f)] for f in outs]
gid=np.full(len(o),-1,dtype=np.int64); wl=np.zeros(len(o),dtype=bool); ol=o.tolist(); i=0; base=0
for ti,tf in enumerate(trs):
    w=np.fromfile(tf,dtype='<u8'); z=np.flatnonzero(w==0); st=0
    for g,e in enumerate(z):
        if i>=len(ol): break
        for b in w[st:e:2].tolist():
            if i<len(ol) and b==ol[i]: gid[i]=base+g; wl[i]=won[ti][g]; i+=1
        st=e+1
    base+=len(z)
print(f"matched {i} of {len(o)} original lines to games")
rd=~np.isnan(v[:,0]); loss=v[:,1]-v[:,0]; off=rd&(v[:,0]<=1e-6); inl=rd&~off&(v[:,1]>1e-6)
G=np.unique(gid[rd]); per={}
for g in G: per[g]=[]
for k in np.flatnonzero(rd): per[gid[k]].append(k)
for lab,W in (("won",True),("lost",False)):
    gs=[g for g in G if g>=0 and wl[per[g][0]]==W]
    nr=np.array([len(per[g]) for g in gs]); sl=np.array([loss[per[g]][inl[per[g]]].sum() for g in gs]); so=np.array([off[per[g]].sum() for g in gs])
    big=np.array([(loss[per[g]][inl[per[g]]]>0.01).sum() for g in gs])
    print(f"{lab}: {len(gs)} games with read moves; read moves a game {nr.mean():.1f}; in-list value lost a game {sl.mean():.4f} (median {np.median(sl):.4f}); per read move {sl.sum()/max(nr.sum(),1):.5f}; in-list losses over 0.01 a game {big.mean():.3f}; played moves off the list a game {so.mean():.3f}")
for lo in (0.5,0.8):
    cl=inl&(v[:,0]>=lo)
    for lab,W in (("won",True),("lost",False)):
        m=cl&(wl==W)&(gid>=0); ng=len(np.unique(gid[m])); L=loss[m]
        print(f"clean (played child valued {lo} or more) {lab}: {m.sum()} moves in {ng} games, {m.sum()/max(ng,1):.1f} a game; mean loss a move {L.mean():.5f}; a game {L.sum()/max(ng,1):.4f}; share over 2e-4 {(L>2e-4).mean():.4f}, over 0.01 {(L>0.01).mean():.4f}")
k=np.flatnonzero(inl); k=k[np.argsort(-loss[k])][:15]
print("largest in-list losses:")
for j in k: print(f"  game {gid[j]} {'won ' if wl[j] else 'lost'} loss {loss[j]:.4f} played {v[j,0]:.4f} best {v[j,1]:.4f} board {int(o[j]):016x}")
