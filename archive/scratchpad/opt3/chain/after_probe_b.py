# data agent 2026-11-27 10:05 (coordinator, part b of the joint report): sq8y's exact value on Lean's 887 uni8q list exits with the top
# row broken (lean_sq/u8x_entries.txt), against uni8q's 0 and the real win. Entry board = the board sq8y sees after the spawn (one spawn's
# luck); afterstate = the off-list move itself, valued by sq8y over all its spawns (children sq8y does not hold count 0, a lower bound,
# and the located mass is printed). Writes chain/u8x_sq8y.txt for Lean.
import numpy as np, sys
S = sys.argv[1]; P = {}
for l in open(f'{S}/chain/sq8y_probe_vals.txt'):
    p = l.split()
    if len(p) >= 2: P[int(p[0], 16)] = float(p[1])
L = [l.split() for l in open('/mnt/steamlibrary/g2048math/lean_sq/u8x_entries.txt') if l.strip() and not l.startswith('#')]
won = np.array([int(x[1]) for x in L]); ent = [int(x[3], 16) for x in L]; aft = [int(x[4], 16) for x in L]
ve = np.array([P.get(b, np.nan) for b in ent])
va = []; vm = []
for a in aft:
    e = [c for c in range(16) if (a >> (4 * c)) & 15 == 0]; v = 0.0; m = 0.0
    for c in e:
        for t, p in ((1, 0.9), (2, 0.1)):
            y = a | (t << (4 * c)); w = p / len(e)
            if y in P: v += w * P[y]; m += w
    va.append(v); vm.append(m)
va = np.array(va); vm = np.array(vm)
def auc(s, y):
    s = np.asarray(s); y = np.asarray(y); ok = ~np.isnan(s); s = s[ok]; y = y[ok]; pos = s[y == 1]; neg = s[y == 0]
    if len(pos) == 0 or len(neg) == 0: return float('nan')
    d = pos[:, None] - neg[None, :]
    return float((d > 0).mean() + 0.5 * (d == 0).mean())
k = ~np.isnan(ve)
print(f'{len(L)} exits ({len(set(aft))} distinct afterstates), real win {won.mean():.4f} +- {won.std() / np.sqrt(len(won)):.4f}; uni8q values all 0')
print(f'entry board in sq8y: {k.sum()} of {len(L)}; sq8y exact value there {np.nanmean(ve):.4f} (real win of those {won[k].mean():.4f}); AUC against the outcome {auc(ve, won):.3f}')
print(f'afterstate by sq8y over all spawns: {va.mean():.4f} (spawn mass located by sq8y {vm.mean():.4f}; on afterstates fully located, {va[vm > 0.9999].mean() if (vm > 0.9999).any() else float("nan"):.4f} over {(vm > 0.9999).sum()})')
q = np.nanpercentile(ve, [10, 25, 50, 75, 90]); print('entry value deciles 10/25/50/75/90:', ' '.join(f'{x:.3f}' for x in q))
with open(f'{S}/chain/u8x_sq8y.txt', 'w') as f:
    f.write('# data agent 2026-11-27: sq8y exact values on lean_sq/u8x_entries.txt, same order. Columns: game won exit_sum entry_board afterstate V_entry (nan: not in sq8y) V_afterstate (over all spawns, children outside sq8y count 0) located_spawn_mass\n')
    for x, a, b, m in zip(L, ve, va, vm): f.write(f'{x[0]} {x[1]} {x[2]} {x[3]} {x[4]} {a:.6f} {b:.6f} {m:.4f}\n')
print('wrote', f'{S}/chain/u8x_sq8y.txt')
