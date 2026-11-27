# agr.py (networks agent 2026-11-27, whole-frame step 2b, CPU only): what our network's search does on the frame's own boards.
#   agr.py sample: 6 random boards per game with tile sum in [25600, 30720) from macroxue d8's games (all) and from ours (live conf,
#     first 1,000 base games), with the played afterstate. Files wf/agr_SRC.txt "board after sum".
#   agr.py read: joins mvals output (f94 3-ply scores per move). Per source and 1024-band of tile sum: agreement of f94's best move
#     with the played move, and how often each one moves one of the four largest tiles (a frame-breaking move).
import numpy as np, glob, sys, re, collections
M = '/mnt/steamlibrary/g2048math'; W = sys.argv[2]; SH = [np.uint64(4 * i) for i in range(16)]
def top4(b):
    c = [(b >> (4 * i)) & 15 for i in range(16)]; return frozenset((i, c[i]) for i in sorted(range(16), key=lambda i: -c[i])[:4])
if sys.argv[1] == 'sample':
    rng = np.random.default_rng(1127)
    for src, files, cap in (('d8', sorted(glob.glob(M + '/macroxue/run/mx_d8_n*.bin') + glob.glob(M + '/macroxue/run/mx_d8_q*.bin')), 0), ('own', [M + '/traces/base/c_a81d905e0877_empty_4000_1.tr'], 1000)):
        out = []; ng = 0
        for f in files:
            w = np.memmap(f, dtype='<u8', mode='r')
            if len(w) < 4: continue
            w = np.array(w[:40_000_000] if cap else w); z = np.flatnonzero(w == 0); s0 = np.concatenate([[0], z[:-1] + 1])
            for a, e in zip(s0, z):
                if cap and ng >= cap: break
                B = w[a:e:2]; X = w[a + 1:e:2]
                if len(B) < 50: continue
                ng += 1; nb = np.stack([((B >> s) & np.uint64(15)).astype(np.int64) for s in SH]); sm = np.where(nb > 0, np.int64(1) << nb, 0).sum(0)
                k = np.flatnonzero((sm >= 25600) & (sm < 30720) & (np.arange(len(B)) < len(X)))
                for i in rng.choice(k, min(6, len(k)), replace=False): out.append(f'{int(B[i]):016x} {int(X[i]):016x} {int(sm[i])}\n')
        open(f'{W}/agr_{src}.txt', 'w').write(''.join(out)); print(src, len(out), 'boards from', ng, 'games')
else:
    def nibs(s): return sum((0 if x == '.' else int(x)) << (4 * i) for i, x in enumerate(s.replace('/', ' ').split()))
    for src in ('d8', 'own'):
        rows = [l.split() for l in open(f'{W}/agr_{src}.txt')]; mv = {}; cur = None
        for l in open(f'{W}/agr_{src}.mvals'):
            if l.startswith('board'): cur = nibs(l[6:]); mv[cur] = []
            elif l.startswith('  move') and cur is not None:
                m = re.match(r'  move (\d): \d+-ply\s+(-?[\d.]+)\s+1-ply\s+(-?[\d.]+)\s+reward\s+\d+\s+after (.*)', l); mv[cur].append((float(m[2]), nibs(m[4])))
        C = collections.defaultdict(collections.Counter)
        for bh, xh, s in rows:
            b = int(bh, 16); x = int(xh, 16); band = min((int(s) - 25600) // 1024, 4); v = mv.get(b)
            if not v or len(v) < 2: C[band]['one move'] += 1; continue
            best = max(v)[1]; t = top4(b); c = C[band]; c['n'] += 1; c['agree'] += best == x; c['played breaks'] += top4(x) != t; c['f94 breaks'] += top4(best) != t
            if best != x: c['dis'] += 1; c['dis: f94 breaks, played keeps'] += top4(best) != t and top4(x) == t; c['dis: played breaks, f94 keeps'] += top4(best) == t and top4(x) != t
        print(f'== f94 3-ply on {src} boards: band n agree% | a move that moves one of the four largest tiles: played% f94% | among disagreements: f94 breaks and played keeps%, played breaks and f94 keeps%')
        for band in sorted(C):
            c = C[band]; n = max(c['n'], 1); d = max(c['dis'], 1)
            print(f'   {25600 + 1024 * band}-{25600 + 1024 * band + 1023}: {c["n"]:5d} {100 * c["agree"] / n:5.1f} | {100 * c["played breaks"] / n:5.2f} {100 * c["f94 breaks"] / n:5.2f} | {100 * c["dis: f94 breaks, played keeps"] / d:5.1f} {100 * c["dis: played breaks, f94 keeps"] / d:5.1f}  (single-move boards {c["one move"]})')
