# data agent 2026-11-27 03:55: squeeze entries against sq8y's exact value (repr_sqpol on blk/sq8y). Args: ENTRIES.txt VALS.txt [TRAJVALS.txt]
# Per entry: sq8y's value V when it plays its own moves (exits and death 0, win at two 1024s), its exit and death mass, and the real
# outcome (second 2048 made). Calibration by V band, the 23 losses split by V, and the entry features (oriented so 16384 sits in cell 0
# and 8192 in cell 1 where it can): snake prefix, empties, the cells of the 128, 64 and 32, and how the content tiles chain from the 256.
import sys, numpy as np, collections
E = [l.split() for l in open(sys.argv[1])]; V = {l.split()[0]: tuple(map(float, l.split()[1:])) for l in open(sys.argv[2])}
SN = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11, 15, 14, 13, 12]
def cells(b): return [(b >> (4 * i)) & 15 for i in range(16)]
def sym(t, k):
    o = [0] * 16
    for r in range(4):
        for c in range(4):
            r2, c2 = r, c
            if k & 4: r2, c2 = c2, r2
            if k & 1: c2 = 3 - c2
            if k & 2: r2 = 3 - r2
            o[4 * r2 + c2] = t[4 * r + c]
    return o
def orient(t):
    best = None
    for k in range(8):
        o = sym(t, k); sc = (o[0] == 14, o[1] == 13, o[2] == 12, o[3] == 11)
        if best is None or sc > best[0]: best = (sc, o)
    return best[1]
def adj(i, j): return abs(i // 4 - j // 4) + abs(i % 4 - j % 4) == 1
def feats(b):
    t = orient(cells(int(b, 16))); f = {}
    f['empty'] = sum(x == 0 for x in t)
    pre = 0
    for k, i in enumerate(SN):
        if t[i] == 14 - k: pre += 1
        else: break
    f['snake'] = pre   # 7 = 16384..256 on the snake from the corner
    f['top_ok'] = t[0:4] == [14, 13, 12, 11]
    pos = {v: [i for i in range(16) if t[i] == v] for v in range(1, 15)}
    i256 = pos[8][0] if pos[8] else None
    for v, n in [(7, '128'), (6, '64'), (5, '32')]: f['cell' + n] = pos[v][0] if pos[v] else -1
    # content chain from the 256: the largest content tile next to the 256, the next one next to it, and so on (strictly decreasing)
    ch, cur = 0, i256
    content = sorted(((t[i], i) for i in range(16) if 0 < t[i] < 8), reverse=True)
    used = set()
    while cur is not None:
        nxt = [(v, i) for v, i in content if i not in used and adj(i, cur) and v < t[cur] and (ch == 0 or v < t[cur])]
        if not nxt: break
        v, i = max(nxt); used.add(i); cur = i; ch += 1
    f['chain_from_256'] = ch; f['n_content'] = len(content); f['dup_content'] = len(content) - len(set(v for v, _ in content))
    f['big_content_adj_256'] = bool(content) and i256 is not None and adj(content[0][1], i256)
    return f, t
rows = []
for g, b, s, w, chs, nm in E:
    v = V[b]; f, t = feats(b); rows.append((int(g), b, int(s), int(w), v[0], v[1], v[2], f, t))
won = np.array([r[3] for r in rows]); val = np.array([r[4] for r in rows]); ex = np.array([r[5] for r in rows]); de = np.array([r[6] for r in rows])
print(f'{len(rows)} entries: sq8y value mean {val.mean():.4f} (won {val[won == 1].mean():.4f}, lost {val[won == 0].mean():.4f}); real win {won.mean():.4f}; expected losses sum(1 - V) {(1 - val).sum():.1f} against {int((won == 0).sum())} real')
print(f'exit mass mean {ex.mean():.4f}, death mass mean {de.mean():.4f}')
for lo, hi in [(0, 0.5), (0.5, 0.7), (0.7, 0.8), (0.8, 0.85), (0.85, 0.9), (0.9, 0.95), (0.95, 1.01)]:
    m = (val >= lo) & (val < hi)
    if m.any(): print(f'  V {lo:.2f} to {hi:.2f}: {m.sum()} entries, mean V {val[m].mean():.3f}, real win {won[m].mean():.3f} ({int((won[m] == 0).sum())} lost)')
o = np.argsort(val); auc = np.mean([[(a > c) + 0.5 * (a == c) for c in val[won == 0]] for a in val[won == 1]])
print(f'AUC of V for the real outcome {auc:.3f}')
print('\nthe 23 losses by value:')
for r in sorted([r for r in rows if r[3] == 0], key=lambda r: r[4]):
    f = r[7]; print(f'  game {r[0]}: V {r[4]:.3f} exit {r[5]:.3f} dead {r[6]:.3f} | snake {f["snake"]} empty {f["empty"]} cells 128/64/32 {f["cell128"]}/{f["cell64"]}/{f["cell32"]} chain from 256 {f["chain_from_256"]} of {f["n_content"]} content, pairs {f["dup_content"]} | {" ".join("%x" % x for x in r[8])}')
print('\nfeatures by value band (all entries):')
for name, m in [('V < 0.8', val < 0.8), ('0.8 to 0.9', (val >= 0.8) & (val < 0.9)), ('V >= 0.9', val >= 0.9)]:
    if not m.any(): continue
    sel = [r[7] for r, k in zip(rows, m) if k]; c = lambda key: collections.Counter(x[key] for x in sel).most_common(5)
    print(f'  {name}: {m.sum()} entries, real win {won[m].mean():.3f}; snake {c("snake")}; top row intact {np.mean([x["top_ok"] for x in sel]):.2f}; empty mean {np.mean([x["empty"] for x in sel]):.2f}; '
          f'chain from 256 mean {np.mean([x["chain_from_256"] for x in sel]):.2f}; largest content next to the 256 {np.mean([x["big_content_adj_256"] for x in sel]):.2f}; content pairs mean {np.mean([x["dup_content"] for x in sel]):.2f}; '
          f'cell of 64 {c("cell64")}; cell of 32 {c("cell32")}')
