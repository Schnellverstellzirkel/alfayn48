# data agent 2026-11-27 01:00: who plays the stage after 31744 under the live policy (player_stack5bl, BLIST=1:live, u8m_CD answers table 1).
# Usage: python3 w32share.py DIR [I] [--sim COPIES] [--seed S]
#   DIR: w32pi (blist*_*.txt "blist GAME BOARD MOVE MASK INSET SRC TABLE"). MASK and INSET are uni8q's own table (architecture 01:05), so MASK != 0
#   means uni8q advises; each blistI_NNN.miss ("msmiss BOARD MASK INSET", G2048_MSMISS=1) lists the boards where uni8q advises and the u8m_CD store
#   does not hold the board. u8m_CD holds a board when MASK != 0 and the board is not in .miss; it gave the move when TABLE == 1 and SRC is 1 to 3.
#   I: read DIR/itIA_gain.bin (27-byte records, policy reach w) and give the share of reach by source and table, and by list membership.
#   --sim: play the 5,567 rung-4 roots (w32/roots31744.bin) COPIES times each on real boards under the live moves of DIR (a board's live move
#   is the afterstate key of its blist move, found again among the board's legal moves), to the second 2048 (win), death, or a board with
#   no live move (censored), and give the off-list stretch lengths (runs of moves where u8m_CD holds no entry, and runs of search moves).
import sys, glob, os, re, numpy as np
U = np.uint64
def u(x): return U(x)
def nib_mask(b):
    m = b.copy()
    for i in range(16):
        n = (b >> u(4 * i)) & u(15); m |= np.where(n >= u(11), u(15 << (4 * i)), u(0))
    return m
def fsym(b, k):
    if k & 4:
        a = (b & u(0xF0F00F0FF0F00F0F)) | ((b & u(0x0000F0F00000F0F0)) << u(12)) | ((b & u(0x0F0F00000F0F0000)) >> u(12))
        b = (a & u(0xFF00FF0000FF00FF)) | ((a & u(0x00FF00FF00000000)) >> u(24)) | ((a & u(0x00000000FF00FF00)) << u(24))
    if k & 1:
        b = ((b & u(0xF000F000F000F000)) >> u(12)) | ((b & u(0x0F000F000F000F00)) >> u(4)) | ((b & u(0x00F000F000F000F0)) << u(4)) | ((b & u(0x000F000F000F000F)) << u(12))
    if k & 2:
        b = (b >> u(48)) | ((b >> u(16)) & u(0xFFFF0000)) | ((b << u(16)) & u(0xFFFF00000000)) | (b << u(48))
    return b
def key(b):
    m = nib_mask(b); k = m.copy()
    for s in range(1, 8): k = np.minimum(k, fsym(m, s))
    return k
def _slide(r):
    t = [(r >> (4 * c)) & 15 for c in range(4)]; t = [x for x in t if x]; o = []; i = 0
    while i < len(t):
        if i + 1 < len(t) and t[i] == t[i + 1] and t[i] != 15: o.append(t[i] + 1); i += 2   # 15 (32768) never merges (as board::Tables)
        else: o.append(t[i]); i += 1
    o += [0] * (4 - len(o)); return sum(x << (4 * c) for c, x in enumerate(o))
def _rev(r): return sum(((r >> (4 * c)) & 15) << (4 * (3 - c)) for c in range(4))
LT = np.array([_slide(r) for r in range(65536)], dtype=np.uint64); RT = np.array([_rev(_slide(_rev(r))) for r in range(65536)], dtype=np.uint64)
def _rows(b, T):
    o = np.zeros_like(b)
    for r in range(4): o |= T[((b >> u(16 * r)) & u(0xFFFF)).astype(np.int64)] << u(16 * r)
    return o
def mv(b, d):   # 0 left 1 right 2 up 3 down, as trmv.mv and board::Tables::mv
    if d < 2: return _rows(b, LT if d == 0 else RT)
    return fsym(_rows(fsym(b, 4), LT if d == 2 else RT), 4)
def n11(b):
    c = np.zeros(b.shape, dtype=np.int64)
    for i in range(16): c += ((b >> u(4 * i)) & u(15)) == u(11)
    return c
def tsum(b):
    s = np.zeros(b.shape, dtype=np.int64)
    for i in range(16): n = ((b >> u(4 * i)) & u(15)).astype(np.int64); s += np.where(n > 0, 1 << n, 0)
    return s

def load_blist(D):   # per file: the tokens of one file at a time, then the keys and the live afterstate keys (bounded memory)
    fs = sorted(glob.glob(f'{D}/blist*_*.txt')); parts = []
    for f in fs:
        t = open(f, 'rb').read().split()
        if len(t) % 8: raise SystemExit(f'{f}: {len(t)} tokens, not 8 a line')
        bd = np.array([int(x, 16) for x in t[2::8]], dtype=np.uint64)
        cols = [np.array(t[j::8], dtype=np.int64).astype(np.uint8) for j in (3, 4, 5, 6, 7)]; del t
        afk = np.zeros_like(bd)
        for d in range(4):
            s = cols[0] == d; afk[s] = key(mv(bd[s], d))
        mf = f[:-4] + '.miss'; hold = np.where(cols[1] != 0, 1, 0).astype(np.uint8)   # 1 held, 0 not held, 2 unknown (no .miss file)
        if os.path.exists(mf):
            mb = np.unique(np.array([int(x, 16) for x in re.findall(rb'msmiss ([0-9a-f]{16}) ', open(mf, 'rb').read())], dtype=np.uint64))
            j = np.searchsorted(mb, bd); j[j >= len(mb)] = 0; inm = (mb[j] == bd) if len(mb) else np.zeros(len(bd), bool); hold[inm] = 0
            print(f'{mf}: {len(mb)} boards, {inm.sum()} blist lines; uni8q advises on {(cols[1] != 0).mean():.4f} of lines, of them in .miss {inm[cols[1] != 0].mean():.4f}', flush=True)
        else: hold[cols[1] != 0] = 2; print(f'{mf}: missing, the hold bit is unknown where uni8q advises', flush=True)
        parts.append((key(bd), afk) + tuple(cols) + (hold,)); print(f'{f}: {len(bd)} lines', flush=True); del bd
    k, afk, mvv, msk, ins, src, tab, hold = [np.concatenate([p[j] for p in parts]) for j in range(8)]; del parts
    o = np.argsort(k, kind='stable'); k = k[o]; first = np.ones(len(k), bool); first[1:] = k[1:] != k[:-1]
    o = o[first]; print(f'{len(k)} blist lines, {len(o)} keys; MOVE 9 (dead or unanswered) on {(mvv == 9).sum()}', flush=True)
    return dict(k=k[first], afk=afk[o], mv=mvv[o], msk=msk[o], ins=ins[o], src=src[o], tab=tab[o], hold=hold[o])

SRCN = {0: 'search', 1: 'table, one move allowed', 2: 'table changed the search move', 3: 'table kept the search move', 4: 'relabelled table', 5: 'frame',
        6: 'envelope', 7: 'other layer', 8: 'shield', 9: 'one-move mask fix', 10: 'tiebreak', 11: 'keep the 2048 in its slot', 12: 'envelope veto (ENVUM)',
        13: 'dvwin veto', 14: 'dvwin safe move', 15: 's3veto', 16: 'tgv'}

def share(B, D, I):
    g = np.fromfile(f'{D}/it{I}A_gain.bin', dtype=np.dtype([('k', '<u8'), ('alt', 'u1'), ('pl', 'u1'), ('fl', 'u1'), ('qa', '<f4'), ('ql', '<f4'), ('qu', '<f4'), ('w', '<f4')]))
    w = g['w'].astype(np.float64); W = w.sum(); i = np.searchsorted(B['k'], g['k']); i[i >= len(B['k'])] = 0; f = B['k'][i] == g['k']
    print(f'\npass A {I}: {len(g)} decision states with policy reach, reach sum {W:.2f} decisions a root game; with a live move {f.mean():.4f} of states, '
          f'{w[f].sum() / W:.4f} of reach (FREE_POLICY flag on {((g["fl"] & 1) == 1).mean():.4f} of states)')
    src = np.where(f, B['src'][i], 255); tab = np.where(f, B['tab'][i], 255); msk = np.where(f, B['msk'][i], 255)
    print('share of reach by source (table that gave the move)')
    for s in np.unique(src):
        m = src == s; name = SRCN.get(int(s), 'no live move yet (f94 stand-in)' if s == 255 else f'code {s}')
        tb = ', '.join(f'table {t}: {w[m & (tab == t)].sum() / W:.4f}' for t in np.unique(tab[m]))
        print(f'  {name:32s} {w[m].sum() / W:.4f} of reach, {m.sum()} states ({tb})')
    hold = np.where(f, B['hold'][i], 255); gave = f & (tab == 1) & (src >= 1) & (src <= 3)
    print(f'uni8q advises on {w[f & (msk != 0)].sum() / W:.4f} of reach; u8m_CD holds the board on {w[hold == 1].sum() / W:.4f} (unknown hold {w[hold == 2].sum() / W:.4f}); '
          f'u8m_CD gave the move (table 1, code 1 to 3) on {w[gave].sum() / W:.4f}; search (code 0) on {w[f & (src == 0)].sum() / W:.4f}; '
          f'other layers {w[f & ~gave & (src != 0)].sum() / W:.4f}; with a live move but u8m_CD not holding {w[f & (hold == 0)].sum() / W:.4f}; no live move yet {w[~f].sum() / W:.4f}')

def sim(B, D, copies, seed):
    roots = np.fromfile(f'{D}/../w32/roots31744.bin', dtype=np.uint64); b = np.tile(roots, copies); n = len(b); rng = np.random.default_rng(seed)
    st = np.zeros(n, np.int8)   # 0 live, 1 win, 2 dead, 3 censored (no live move), 4 censored (live move not found among the legal moves)
    on_l, se_l, moves = [], [], np.zeros(n, np.int64); hist = []
    for step in range(3000):
        a = np.flatnonzero(st == 0)
        if len(a) == 0: break
        x = b[a]; i = np.searchsorted(B['k'], key(x)); i[i >= len(B['k'])] = 0; f = B['k'][i] == key(x)
        aft = np.stack([mv(x, d) for d in range(4)]); legal = aft != x[None, :]
        dead = ~legal.any(0); st[a[dead]] = 2
        cen = ~dead & (~f | (B['mv'][i] == 9)); st[a[cen]] = 3
        go = ~dead & ~cen; ak = np.stack([key(aft[d]) for d in range(4)])
        hit = legal & (ak == B['afk'][i][None, :]); nf = go & ~hit.any(0); st[a[nf]] = 4; go &= ~nf
        d = np.argmax(hit, 0); y = aft[d, np.arange(len(a))]
        rec = np.full(n, 255, np.uint8); rec[a[go]] = np.where(B['hold'][i[go]] == 1, 1, 0) | np.where(B['src'][i[go]] == 0, 2, 0) | np.where((B['tab'][i[go]] == 1) & (B['src'][i[go]] >= 1) & (B['src'][i[go]] <= 3), 4, 0) | np.where(B['hold'][i[go]] == 2, 8, 0)
        hist.append(rec); moves[a[go]] += 1
        won = go & (n11(y) >= 2); st[a[won]] = 1
        cont = go & ~won; z = y[cont]; ac = a[cont]
        emp = np.stack([((z >> u(4 * c)) & u(15)) == u(0) for c in range(16)])   # 16 x m
        ne = emp.sum(0); r = (rng.random(len(z)) * ne).astype(np.int64); cs = np.cumsum(emp, 0); cell = np.argmax(cs > r[None, :], 0)
        t = np.where(rng.random(len(z)) < 0.9, 1, 2).astype(np.uint64); b[ac] = z | (t << (u(4) * cell.astype(np.uint64)))
    H = np.stack(hist, 1)   # games x steps, 255 after the end
    print(f'\nsimulation: {n} games ({copies} a root), seed {seed}: win {np.mean(st == 1):.4f}, dead {np.mean(st == 2):.4f}, censored no live move {np.mean(st == 3):.4f}, '
          f'live move not among the legal ones {np.mean(st == 4):.4f}; moves a game mean {moves.mean():.1f}')
    alive = H != 255; print(f'moves: u8m_CD holds the board on {((H & 1) == 1)[alive].mean():.4f} (hold unknown {((H & 8) == 8)[alive].mean():.4f}), u8m_CD gave the move on {((H & 4) == 4)[alive].mean():.4f}, search on {((H & 2) == 2)[alive].mean():.4f}')
    for name, bit, want in [('off the u8m_CD list', 1, 0), ('search moves', 2, 2)]:
        L, endk = [], []
        for g in range(n):
            h = H[g][alive[g]]; o = (h & bit) == want; run = 0
            for j, v in enumerate(o):
                if v: run += 1
                elif run: L.append(run); endk.append(0); run = 0
            if run: L.append(run); endk.append(int(st[g]))
        L = np.array(L); endk = np.array(endk)
        if len(L) == 0: print(f'{name}: no stretch'); continue
        q = np.percentile(L, [50, 90, 99]); tot = L.sum()
        print(f'{name}: {len(L)} stretches ({len(L) / n:.2f} a game), length mean {L.mean():.2f}, median {q[0]:.0f}, p90 {q[1]:.0f}, p99 {q[2]:.0f}, max {L.max()}; '
              f'moves in stretches of 1: {L[L == 1].sum() / tot:.3f}, 2 to 4: {L[(L >= 2) & (L <= 4)].sum() / tot:.3f}, 5 to 19: {L[(L >= 5) & (L < 20)].sum() / tot:.3f}, 20+: {L[L >= 20].sum() / tot:.3f}; '
              f'ends: back on {np.mean(endk == 0):.3f}, win {np.mean(endk == 1):.3f}, dead {np.mean(endk == 2):.3f}, censored {np.mean(endk >= 3):.3f}')

if __name__ == '__main__':
    a = sys.argv[1:]; D = a[0]; cp = int(a[a.index('--sim') + 1]) if '--sim' in a else 0; sd = int(a[a.index('--seed') + 1]) if '--seed' in a else 1
    I = next((x for x in a[1:] if x.isdigit() and a[a.index(x) - 1] not in ('--sim', '--seed')), None)
    B = load_blist(D)
    if I is not None: share(B, D, I)
    if cp: sim(B, D, cp, sd)
