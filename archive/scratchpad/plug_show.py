import pickle, collections, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
recs = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_recs.pkl', 'rb'))
def show(b, P):
    o = [b[i] for i in P_full(P)]
    return ' / '.join(' '.join(f"{(1<<x) if x else '.':>5}" for x in o[r*4:r*4+4]) for r in range(4))
def P_full(P): return P
# frame-relative move names: compare where the corner row slides
def fname(b, d, P):
    # put marker: in frame coordinates, LEFT means toward P[0] along row 1. Find by testing a board with one tile.
    for nm, frm, to in (('toward the corner along row 1', 1, 0), ('away along row 1', 0, 1), ('toward row 1', 4, 0), ('away from row 1', 0, 4)):
        t = [0]*16; t[P[frm]] = 1
        a = mv(tuple(t), d)
        if a[P[to]] == 1: return nm
    return '?'
cnt = collections.Counter(); pairs = collections.Counter(); ex = 0
for r in recs:
    if r['j0'] == 0 or r['aft_slot'] != 0 or r['prev_slot'] != 11: continue
    b = r['boards'][-2]; a = r['afters'][-1]; P = r['P']; d = r['move'][0]
    nm = fname(b, d, P); cnt[nm] += 1
    # what happened to the 2048: merged (count of 2048s fell) or moved
    n11b = sum(1 for x in b if x == 11); n11a = sum(1 for x in a if x == 11); n12b = sum(1 for x in b if x == 12); n12a = sum(1 for x in a if x == 12)
    pairs[(nm, 'merged into a 4096' if n12a > n12b else 'moved')] += 1
    if ex < 6:
        ex += 1; print(f"game {r['file']}/{r['game']} won {r['won']} move {nm}\n  before {show(b,P)}\n  after  {show(a,P)}")
        for dd in range(4):
            x = mv(b, dd)
            if x != b: print(f"    alt {fname(b,dd,P):32s} frame {frame_ok(x,P)} plugged-or-slot-empty {x[P[3]]} empties {sum(1 for y in x if y==0)}: {show(x,P)}")
print(cnt.most_common()); print(pairs.most_common())
