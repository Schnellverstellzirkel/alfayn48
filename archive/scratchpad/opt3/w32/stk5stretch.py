# data agent 2026-11-27 03:00: real stack5 play after 31744 (architecture's stk5chk, 250 games from empty, --srclog arm.src: game, move, board,
# afterstate, code, table). Window: from the first board with tile sum >= 31744 and the walls 16384 8192 4096 2048, to the afterstate with
# a second 2048 (win) or the game's last move (death). u8m_CD gave the move: table 1 with code 1 to 3. Stretch lengths of the moves it did not give,
# and of search moves (code 0); share of moves by (code, table).
import sys, numpy as np, collections
f = sys.argv[1]; cur = None; seq = {}; done = set(); res = {}
def ts(b): return sum(1 << n for n in ((b >> (4 * i)) & 15 for i in range(16)) if n)
def cnt(b, v): return sum(((b >> (4 * i)) & 15) == v for i in range(16))
for l in open(f):
    p = l.split(); g = int(p[0])
    if g in done: continue
    b = int(p[2], 16)
    if g not in seq:
        if (b >> 48) == 0 and b < (1 << 40): pass
        if ts(b) < 31744 or not all(cnt(b, v) >= 1 for v in (14, 13, 12)) or cnt(b, 11) != 1: continue
        seq[g] = []
    a = int(p[3], 16); seq[g].append((int(p[4]), int(p[5]), ts(b)))
    if cnt(a, 11) >= 2: done.add(g); res[g] = 1
for g in seq: res.setdefault(g, 0)
n = len(seq); M = sum(len(v) for v in seq.values()); print(f'{n} games enter the window, second 2048 in {sum(res.values())} ({sum(res.values()) / max(n, 1):.4f}); {M} moves, {M / n:.1f} a game')
c = collections.Counter((s, t) for v in seq.values() for s, t, _ in v)
print('moves by (code, table):', ', '.join(f'({s},{t}) {k / M:.4f}' for (s, t), k in c.most_common(14)))
gave = lambda s, t: t == 1 and 1 <= s <= 3
print(f'u8m_CD gave {sum(k for (s, t), k in c.items() if gave(s, t)) / M:.4f} of moves; search (code 0) {sum(k for (s, t), k in c.items() if s == 0) / M:.4f}')
for name, pred in [('moves u8m_CD did not give', lambda s, t: not gave(s, t)), ('search moves', lambda s, t: s == 0)]:
    L, E, S0 = [], [], []
    for g, v in seq.items():
        run = 0; st = None
        for s, t, x in v:
            if pred(s, t):
                if run == 0: st = x
                run += 1
            elif run: L.append(run); E.append('back'); S0.append(st); run = 0
        if run: L.append(run); E.append('win' if res[g] else 'death'); S0.append(st)
    L = np.array(L); E = np.array(E); S0 = np.array(S0)
    if not len(L): print(name, 'none'); continue
    q = np.percentile(L, [50, 90, 99]); tot = L.sum()
    print(f'{name}: {len(L)} stretches ({len(L) / n:.1f} a game), length mean {L.mean():.2f}, median {q[0]:.0f}, p90 {q[1]:.0f}, p99 {q[2]:.0f}, max {L.max()}; '
          f'moves in stretches of 1: {L[L == 1].sum() / tot:.3f}, 2 to 4: {L[(L >= 2) & (L <= 4)].sum() / tot:.3f}, 5 to 19: {L[(L >= 5) & (L < 20)].sum() / tot:.3f}, 20+: {L[L >= 20].sum() / tot:.3f}; '
          f'ends: back {np.mean(E == "back"):.3f}, win {np.mean(E == "win"):.3f}, death {np.mean(E == "death"):.3f}')
    for lo, hi in [(31744, 32256), (32256, 32768), (32768, 40000)]:
        m = (S0 >= lo) & (S0 < hi)
        if m.any(): print(f'    starting at sums {lo} to {hi - 1}: {m.sum()} stretches, mean {L[m].mean():.2f}, p90 {np.percentile(L[m], 90):.0f}, max {L[m].max()}')
