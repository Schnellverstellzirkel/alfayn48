import numpy as np, sys
sys.argv = ['x', 'o', '1', 'f']; exec(open(sys.path[0] + '/fit3.py').read().split('P = 12001')[0])
z = np.load(sys.path[0] + '/fit_states.npz'); Sv, R = z['S'], z['R']; vs, m = R[:, 1], R[:, 3]
rng = np.random.default_rng(5); te = rng.choice(len(Sv), size=100000, p=m / m.sum()); Ft = feats(Sv[te])
import glob
for nm in ['opt_1e3', 'opt_1e4', 'opt_1e5', '8_1e4', '8_1e5', '4_1e5']:
    x = np.fromfile(f"{sys.path[0]}/src/fw_{nm}.bin"); p = np.clip(x[0] + x[Ft].sum(1), 0, 1); e = p - vs[te]
    lo = vs[te] < 0.3
    print(f"{nm}: mean error {e.mean():+.3f}; on boards with V* < 0.3 ({lo.mean():.2f} of visits) {e[lo].mean():+.3f}; on V* >= 0.3 {e[~lo].mean():+.3f}")
