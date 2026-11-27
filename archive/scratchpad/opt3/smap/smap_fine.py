# data agent 2026-11-27 14:25: trace slopes per extra 4 on the final loss in fine top windows (ours, 28,000 from empty), by landing
# class as in the exact check (feed cell by the chain end's size, elsewhere), to set beside the exact 2-against-4 drops.
import numpy as np, sys
S = sys.argv[1]
exec(open(f'{S}/smap/smap.py').read().split('def window')[0])
for f, base, width, ws in (('ours128.txt', 32256, 128, range(4)), ('ours28.txt', 32740, 28, range(1))):
    won, last, W = load(f'{S}/smap/{f}')
    for w in ws:
        s0, s1 = base + width * w, base + width * (w + 1); r = W[:, w, 0] == 1; c = W[r][:, w, 1:]
        n2, n4 = c[:, 0::2], c[:, 1::2]; nsp = (n2 + n4).sum(1); x = n4.sum(1) - 0.1 * nsp; xc = [n4[:, k] - 0.1 * (n2[:, k] + n4[:, k]) for k in range(3)]
        lf = (won[r] == 0).astype(float); bf, sf = ols(lf, [x]); bc, sc = ols(lf, xc)
        print(f"{s0}-{s1}: reach {r.mean():.3f} | losses in the window {int(((won == 0) & (last >= s0) & (last < s1)).sum())} | final-loss slope per extra 4 {100 * bf[1]:+.3f} ({100 * sf[1]:.3f}) | "
              f"spawn share feed 64+ {(n2[:, 0] + n4[:, 0]).sum() / nsp.sum():.3f}, feed under 64 {(n2[:, 1] + n4[:, 1]).sum() / nsp.sum():.3f} | per 4: feed 64+ {100 * bc[1]:+.3f} ({100 * sc[1]:.3f}), feed under 64 {100 * bc[2]:+.3f} ({100 * sc[2]:.3f}), elsewhere {100 * bc[3]:+.3f} ({100 * sc[3]:.3f})")
