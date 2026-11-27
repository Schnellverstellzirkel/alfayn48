import numpy as np, collections
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/'; C=S+'tech_casc/'; D=S+'tech_wide/'
npool=6189; nb2=int(open(C+'p2_split.txt').read())
def rd(fs,off=0):
    v={}
    for f in fs:
        try:
            for l in open(f): k,x=l.split(); v[int(k)-off]=float(x)
        except FileNotFoundError: pass
    return v
nar_c=rd([C+'v7.txt',C+'v8.txt']); nar_2=rd([C+'w_f94c_g7_14_13_12_11_10_9_8.txt',C+'w_f94c_g7_14_13_12_11_10_9_8_7.txt'])
wide_all=rd([D+'x7.txt',D+'x8.txt'])
wide_c={k:v for k,v in wide_all.items() if k<npool}; wide_2={k-npool:v for k,v in wide_all.items() if k>=npool}
def rep(name, meta, nar, wide, sel):
    rows=[(nar.get(int(m[0])), wide.get(int(m[0]))) for m in meta if sel(m)]
    both=[(a,b) for a,b in rows if a is not None and b is not None]; onlyw=[b for a,b in rows if a is None and b is not None]
    if both:
        a=np.array(both); print(f"{name}: {len(rows)} boards, in both {len(both)}: narrow {a[:,0].mean():.4f}, wide {a[:,1].mean():.4f}, gain {np.mean(a[:,1]-a[:,0]):+.4f} (median {np.median(a[:,1]-a[:,0]):+.4f}, over 0.05 on {100*np.mean(a[:,1]-a[:,0]>0.05):.1f}%); only in the wide frame {len(onlyw)}, mean {np.mean(onlyw) if onlyw else float('nan'):.4f}")
    else: print(name, len(rows), 'boards, none in both; only wide', len(onlyw))
mc=[l.split() for l in open(C+'pool_meta.txt')]
rep('cascade entry, won', mc, nar_c, wide_c, lambda m: m[3]=='win' and m[4]=='0')
rep('cascade entry, lost', mc, nar_c, wide_c, lambda m: m[3]=='loss' and m[4]=='0')
rep('cascade, all lost-game boards', mc, nar_c, wide_c, lambda m: m[3]=='loss')
m2=[l.split() for l in open(C+'p2_meta.txt')]
rep('128 step (32512-32639), lost-game boards', m2, nar_2, wide_2, lambda m: m[3]=='loss' and int(m[6])>=32512)
