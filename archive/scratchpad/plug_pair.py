import numpy as np, pickle, re
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_pick.py').read().split('R = 3')[0])
wa = np.loadtxt('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rep_A.out', usecols=0); wb = np.loadtxt('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rep_B.out', usecols=0)
R = 3; n = len(cases); assert len(wa) == len(wb) == R * n
a = wa.reshape(n, R).mean(1); b = wb.reshape(n, R).mean(1); d = b - a
se = d.std(ddof=1) / np.sqrt(n)
print(f"{n} onsets x {R} games | plug move (played) won {100*a.mean():.1f}% | safe move won {100*b.mean():.1f}% | safe minus played {100*d.mean():+.2f} +- {100*se:.2f}")
print(f"  over the 6,229 games that reach 28672: {d.sum():.1f} games = {100*d.sum()/6229:+.2f} points of P(32768)")
for nm, m in (('f94 3-ply prefers the plug move', gap3 > 0), ('f94 3-ply prefers a safe move (other layers chose the plug)', gap3 <= 0)):
    print(f"  {nm:62s} {m.sum():4d} onsets | played {100*a[m].mean():5.1f} safe {100*b[m].mean():5.1f} | diff {100*d[m].mean():+6.2f} +- {100*d[m].std(ddof=1)/np.sqrt(m.sum()):.2f}")
h = np.arange(n) % 2
for k in (0, 1): print(f"  half {k}: diff {100*d[h==k].mean():+.2f}")
