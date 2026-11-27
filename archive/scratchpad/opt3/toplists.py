# data agent 2026-11-24: top-N advised boards of the weighted closure as sorted u64 key lists (canonical boards: min over the 8 fsym turns)
import sys, numpy as np
src, pref = sys.argv[1], sys.argv[2]; cuts = [(float(x.split(':')[0]), x.split(':')[1]) for x in sys.argv[3:]]  # "23.0625:999" = keep w >= 2^-23.0625, name tag
r = np.memmap(src, dtype=[('b', '<u8'), ('w', '<f8')], mode='r'); keep = {t: [] for _, t in cuts}; tot = 0.0; mk = {t: 0.0 for _, t in cuts}
for i in range(0, len(r), 1 << 22):
    c = r[i:i + (1 << 22)]; tot += c['w'].sum()
    for e, t in cuts: m = c['w'] >= 2.0 ** -e; keep[t].append(np.array(c['b'][m])); mk[t] += c['w'][m].sum()
for e, t in cuts:
    k = np.sort(np.concatenate(keep[t])); assert (np.diff(k.astype(np.int64)) != 0).all() if len(k) > 1 else True
    k.astype('<u8').tofile(f'{pref}_{t}.u64'); print(f'{t}: w >= 2^-{e}: {len(k)} boards, mass {mk[t]:.5f} of {tot:.5f} ({100*mk[t]/tot:.4f}%), outside {tot-mk[t]:.5f} visits a game -> {pref}_{t}.u64')
