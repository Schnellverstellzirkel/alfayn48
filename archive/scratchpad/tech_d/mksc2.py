# techniques agent D: score input for the build-step checkpoints (row index of steps.npz, tag, board)
import numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad'
d = np.fromfile(S+'/tech_trace_empty_s3.bin', dtype='<u8'); z = np.flatnonzero(d == 0); st = np.concatenate(([0], z[:-1] + 1))
L = dict(np.load('steps.npz'))
pos = np.where(L['t'] >= 0, st[L['g']] + 2 * L['t'], z[L['g']] - 1); B = d[pos]
rows = {}
for s in (0, 1):
    ix = np.flatnonzero(L['step'] == s); g = L['g'][ix]
    first = np.flatnonzero(np.r_[True, np.diff(g) != 0]); ends = np.r_[first[1:], len(ix)]
    for a, b in zip(first, ends):
        n = b - a
        for fr in (0.0, 0.1, 0.25, 0.5, 0.75): rows.setdefault(ix[a + min(int(fr * n), n - 1)], []).append(f"f{int(fr*100)}")
        q = np.flatnonzero(L['sum'][ix[a:b]] >= (29696 if s == 0 else 31232))
        if len(q): rows.setdefault(ix[a + q[0]], []).append('sx')
with open('sc3_in.txt', 'w') as f:
    for r in sorted(rows): f.write(f"{r} {','.join(rows[r])} {int(B[r]):016x}\n")
print(len(rows))
