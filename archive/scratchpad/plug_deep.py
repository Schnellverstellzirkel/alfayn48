# boards 4 to 12 moves before the plug onset: the played afterstate and the frame-keeping move with more empty cells
# than the played one that f94 3-ply ranks best (chosen after mvals; here all such moves go to the pool)
import pickle, numpy as np, glob
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
recs = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_recs.pkl', 'rb')); cases = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_cases.pkl', 'rb'))
def u(b): return sum(int(x) << (4 * i) for i, x in enumerate(b))
files = sorted(glob.glob('/mnt/steamlibrary/g2048math/traces/r4_s300*.bin'))
want = {}
for (k, *_r) in cases: r = recs[k]; want.setdefault(r['file'], {})[r['game']] = k
R = 3; items = []; pool = []
for fi, f in enumerate(files):
    if fi not in want: continue
    d = np.fromfile(f, '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
    for gi, (a0, e0) in enumerate(zip(st, z)):
        if gi not in want[fi]: continue
        k = want[fi][gi]; r = recs[k]; g = d[a0:e0]
        c = ((g[:, None] >> sh) & np.uint64(15)).astype(np.int64); B = c[0::2]; A = c[1::2]; P = tuple(int(x) for x in r['P'])
        for kk in range(4, 13):
            j = r['j0'] - kk
            if j < 0: continue
            b = tuple(int(x) for x in B[j]); a = tuple(int(x) for x in A[j])
            ea = sum(1 for x in a if x == 0)
            alts = []
            for dd in range(4):
                x = mv(b, dd)
                if x == b or x == a or not frame_ok(x, P): continue
                if sum(1 for y in x if y == 0) > ea: alts.append(dd)
            dp = [dd for dd in range(4) if mv(b, dd) == a][0]
            ent = dict(case=k, k=kk, board=u(b), played=dp, alts=alts, pos={}, emp_played=ea, emp_board=sum(1 for x in b if x == 0))
            if alts:
                for dd in [dp] + alts:
                    ent['pos'][dd] = len(pool); pool += [u(mv(b, dd))] * R
            items.append(ent)
np.array(pool, dtype='<u8').tofile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_deeppool.bin')
pickle.dump(items, open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_deep.pkl', 'wb'))
open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_deephex.txt', 'w').write(' '.join(format(e['board'], 'x') for e in items if e['alts']))
print(len(items), 'boards,', sum(1 for e in items if e['alts']), 'with a non-filling frame-keeping alternative,', len(pool), 'games')
import collections
print('per offset: boards with an alternative', sorted(collections.Counter(e['k'] for e in items if e['alts']).items()))
print('empty cells of the played afterstate, quartiles by offset:', {kk: list(np.percentile([e['emp_played'] for e in items if e['k']==kk], [25,50,75])) for kk in (4,8,12)})
