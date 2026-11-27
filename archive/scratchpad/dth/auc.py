# networks agent 2026-11-26: AUC (lost against won, higher score = more danger) by view and k for survd 3, f94, empty cells, the head,
# and survd 3 with the head breaking its ties. se from Hanley and McNeil.
import sys, os, numpy as np
D = sys.argv[1]; R = [l.split() for l in open(f'{D}/rows.txt')]
v94 = np.fromfile(f'{D}/v94.f32', np.float32); hd = np.fromfile(f'{D}/head.f32', np.float32) if os.path.exists(f'{D}/head.f32') else None
def auc(s, y):
    s = np.asarray(s, float); y = np.asarray(y); pos, neg = s[y == 1], s[y == 0]
    a = ((pos[:, None] > neg[None, :]).sum() + 0.5 * (pos[:, None] == neg[None, :]).sum()) / (len(pos) * len(neg))
    q1, q2 = a / (2 - a), 2 * a * a / (1 + a); n1, n0 = len(pos), len(neg)
    se = np.sqrt((a * (1 - a) + (n1 - 1) * (q1 - a * a) + (n0 - 1) * (q2 - a * a)) / (n1 * n0)); return a, se
for view in 'ABC':
    print(f'view {view}: ' + ('tech A list, lost turn minus k against won matched turn minus k' if view == 'A' else 'lost board at k against a won test-game board at the nearest tile sum' if view == 'B' else 'the same, with the same number of empty cells'))
    print('   k   survd3 best    survd3 played  f94 value      empty cells    tile sum       head           survd3 + head')
    for k in list(range(11)) + ['0-3', '4-10']:
        ks = set(range(4)) if k == '0-3' else set(range(4, 11)) if k == '4-10' else {k}
        I = [i for i, r in enumerate(R) if r[0] == view and int(r[1]) in ks]; y = [int(R[i][2]) for i in I]
        cols = [[-float(R[i][7]) for i in I], [-float(R[i][8]) for i in I], [-v94[i] for i in I], [-int(R[i][9]) for i in I], [int(R[i][10]) for i in I]]
        if hd is not None: cols += [[hd[i] for i in I], [-float(R[i][7]) + 1e-6 * np.tanh(hd[i] / 50) for i in I]]
        print(f'  {str(k):5s}' + ''.join(f' {a:.3f} +- {s:.3f} ' for a, s in (auc(c, y) for c in cols)))
