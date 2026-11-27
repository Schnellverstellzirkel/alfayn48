# boards 2 and 3 moves before the plug onset: the played afterstate and every other legal move, for a player replay
import pickle, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
recs = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_recs.pkl', 'rb')); cases = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_cases.pkl', 'rb'))
def u(b): return sum(int(x) << (4 * i) for i, x in enumerate(b))
R = 3; items = []; pool = []; hexes = {2: [], 3: []}
for (k, b1, a1, dpl, safe, won) in cases:
    r = recs[k]
    for kk in (2, 3):
        if r['j0'] < kk: continue
        b = tuple(int(x) for x in r['boards'][-1 - kk]); a = tuple(int(x) for x in r['afters'][-kk]); P = tuple(int(x) for x in r['P'])
        moves = [d for d in range(4) if mv(b, d) != b]; dp = [d for d in moves if mv(b, d) == a][0]
        ent = dict(case=k, k=kk, board=u(b), played=dp, moves={}, frame={})
        for d in [dp] + [d for d in moves if d != dp]:
            x = mv(b, d); ent['moves'][d] = len(pool); ent['frame'][d] = frame_ok(x, P)
            pool += [u(x)] * R
        items.append(ent); hexes[kk].append(format(u(b), 'x'))
np.array(pool, dtype='<u8').tofile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_leadpool.bin')
pickle.dump(items, open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_lead.pkl', 'wb'))
open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_leadhex.txt', 'w').write(' '.join(format(e['board'], 'x') for e in items))
print(len(items), 'boards', len(pool), 'games')
