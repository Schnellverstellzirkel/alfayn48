# boards where d8's move differs from ours: the two afterstates, R copies each, in the same order
import numpy as np, sys
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
R = 4; D = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/d8m/'
def tup(x): return tuple((int(x) >> (4 * i)) & 15 for i in range(16))
def u(b): return sum(int(v) << (4 * i) for i, v in enumerate(b))
for cl in sys.argv[1:]:
    meta = np.load(D + cl + '.npy'); lines = open(D + cl + '.d8').read().split('\n')
    lines = [l.split() for l in lines if l.strip()]
    assert len(lines) == len(meta), (len(lines), len(meta))
    same = diff = bad = 0; keep = []
    for m, l in zip(meta, lines):
        b = tup(m[4]); ours = int(m[5]); d8 = int(l[1], 16)
        assert int(l[0], 16) == int(m[4])
        legal = {u(mv(b, d)): d for d in range(4) if mv(b, d) != b}
        if d8 not in legal: bad += 1; continue
        if d8 == ours: same += 1; continue
        diff += 1; keep.append((m, legal[ours], legal[d8], d8))
    print(cl, 'same', same, 'differ', diff, 'd8 afterstate not a legal move of the board', bad)
    np.array([int(k[0][5]) for k in keep for _ in range(R)], dtype='<u8').tofile(D + cl + '_ours.bin')
    np.array([k[3] for k in keep for _ in range(R)], dtype='<u8').tofile(D + cl + '_d8.bin')
    import pickle; pickle.dump(keep, open(D + cl + '_keep.pkl', 'wb'))
