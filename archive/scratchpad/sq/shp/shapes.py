# shapes.py: the three arrival shapes of tech A's failure study (c6.txt on the base trace c_a81d905e0877_empty_4000_1).
# For each game from the six-tile arrival: oriented boards (16384 on cell 0, 8192 on cell 1), the fate of the row-end cell 3,
# the moves that move row 0 (a row-0 change not made by an Up merge into it), the sum at death, the first board at 32512
# and more with its exact value in the union (keep9999v_L0, canonical keys), and the large-tile layout there.
import sys, numpy as np
from collections import Counter, defaultdict
sys.path.insert(0, '/mnt/steamlibrary/g2048math/techA/loss/tup'); from orient import MAPS, apply, cells
S = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/sq/'
d = np.fromfile('/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_4000_1.tr', '<u8'); z = np.flatnonzero(d == 0); st = np.r_[0, z[:-1] + 1]
k = np.fromfile(S + 'keep9999v_L0.bin', [('k', '<u8'), ('v', '<f4'), ('m', '<f4')]); KK = k['k']
P = []
for t in range(4):
    m = np.rot90(np.arange(16).reshape(4, 4), t); P += [m.flatten().tolist(), m.T.flatten().tolist()]
def canon(c): return min(sum(int(c[pm[i]]) << (4 * i) for i in range(16)) for pm in P)
def kv(c):
    x = canon(c); i = np.searchsorted(KK, np.uint64(x))
    return float(k['v'][i]) if i < len(KK) and int(KK[i]) == x else None
sh = np.arange(16, dtype=np.uint64) * np.uint64(4)
def show(c): return ' / '.join(' '.join(('%d' % (1 << int(v)) if v else '.') for v in c[4 * r:4 * r + 4]) for r in range(4))
NAME = {'2_3_4_5': 'shape 1 (1024 512 on r1c0 r1c1)', '2_6_5_3': 'shape 2 (512 on r0c3, 1024 2048 on r1c1 r1c2)', '2_11_4_5': 'shape 3 (2048 on r2c3)'}
R = defaultdict(list)
for l in open('/mnt/steamlibrary/g2048math/techA/loss/free/c6.txt'):
    l = l.split()
    if l[5] not in NAME: continue
    gi = int(l[0]); won = l[1] == '1'; g = d[st[gi]:z[gi]]; G = g[0::2]; ka = len(G) - 1 - int(l[2])
    ab = int(G[ka]); mp = [m for m in MAPS if cells(apply(m, ab))[0] == 14 and cells(apply(m, ab))[1] == 13][0]
    C = ((G[ka:, None] >> sh) & np.uint64(15)).astype(np.int64); O = np.zeros_like(C)
    for i in range(16): O[:, mp[i]] = C[:, i]
    s = (np.where(O > 0, 1 << O, 0)).sum(1); emp = (O == 0).sum(1)
    # row 0 moved: some row-0 cell changes and the change is not explained by an Up merge (cell value +1 with the cell below emptied or changed)
    r0 = O[:, :4]; ch = np.flatnonzero((r0[1:] != r0[:-1]).any(1))
    big_moves = [t for t in ch if any(r0[t + 1, c] != r0[t, c] and not (r0[t + 1, c] == r0[t, c] + 1) for c in range(4))]
    cell3 = O[:, 3]; first3 = next((t for t in range(1, len(O)) if cell3[t] != cell3[0]), None)
    i5 = next((t for t in range(len(O)) if s[t] >= 32512), None)
    rec = dict(gi=gi, won=won, n=len(O), sdeath=int(s[-1]), emp_mean=float(emp.mean()), full=float((emp <= 1).mean()),
               moved0=len(big_moves), first_move0=(big_moves[0] if big_moves else None), c3_0=int(cell3[0]), c3_end=int(cell3[-1]),
               first3=first3, c3_next=(int(cell3[first3]) if first3 is not None else None), end=show(O[-1]), arr=show(O[0]))
    if i5 is not None:
        rec['v5'] = kv(O[i5].tolist()); rec['lay5'] = ' '.join(f'{c}:{1 << int(O[i5][c])}' for c in range(16) if O[i5][c] >= 8); rec['t5'] = i5
    R[l[5]].append(rec)
for sname in ('2_3_4_5', '2_6_5_3', '2_11_4_5'):
    rs = R[sname]; w = np.array([r['won'] for r in rs]); print(f'== {NAME[sname]}: {len(rs)} games, win {w.mean():.3f}')
    for lab, sel in (('won', w), ('lost', ~w)):
        q = [r for r, x in zip(rs, sel) if x]
        if not q: continue
        print(f'  {lab}: {len(q)}; moves after arrival {np.mean([r["n"] for r in q]):.0f}; mean empty cells {np.mean([r["emp_mean"] for r in q]):.2f};'
              f' share of boards with at most 1 empty {np.mean([r["full"] for r in q]):.3f}; games where row 0 moved (not by an Up merge) {np.mean([r["moved0"] > 0 for r in q]):.3f}')
    lost = [r for r in rs if not r['won']]
    if lost:
        sd = np.array([r['sdeath'] for r in lost]); print('  sum at death (lost): quartiles', np.percentile(sd, [10, 25, 50, 75, 90]).astype(int).tolist())
    reach = [r for r in rs if 'v5' in r]; hit = [r for r in reach if r['v5'] is not None]
    print(f'  reach 32512: {len(reach)} of {len(rs)} ({np.mean([r["won"] for r in reach]) if reach else 0:.3f} of them win); in the union table {len(hit)};'
          f' exact union value there {np.mean([r["v5"] for r in hit]) if hit else float("nan"):.4f}, win among those {np.mean([r["won"] for r in hit]) if hit else float("nan"):.3f}')
    lay = Counter(r['lay5'] for r in reach)
    for a, c in lay.most_common(5):
        q = [r for r in reach if r['lay5'] == a]; hv = [r['v5'] for r in q if r['v5'] is not None]
        print(f'    at 32512 layout {a}: {c} games, win {np.mean([r["won"] for r in q]):.3f}, exact {np.mean(hv) if hv else float("nan"):.4f} ({len(hv)} in table)')
    print('  row-end cell 3 at arrival -> first change:', Counter((r['c3_0'], r['c3_next']) for r in rs).most_common(8))
    print('  row-end cell 3 at the end, lost games:', Counter(r['c3_end'] for r in lost).most_common(6))
    for r in lost[:4]: print('    lost game', r['gi'], 'arrival', r['arr'], '| end', r['end'], '| sum', r['sdeath'])
