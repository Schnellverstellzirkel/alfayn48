"""lamread.py: rms of V_d - V_(d+2) per L, over all boards and per tile-sum band (THEORY 9.64's rule: the L of lowest rms)."""
import math, os
N = os.path.dirname(os.path.abspath(__file__))
bands = [(0, 24000, '16384-24000'), (24000, 28000, '24576'), (28000, 30000, '28672'), (30000, 31000, '30720'), (31000, 99999, '31744 on')]
for p in ('24', '35'):
    rows = []
    for L in ('0', '0.03', '0.06', '0.1', '0.15'):
        f = f'{N}/lam_{p}_{L}.txt'
        if not os.path.exists(f): continue
        r = [l.split() for l in open(f)]
        r = [(int(x[1]), float(x[2]), float(x[3])) for x in r if x[2] != 'NaN' and x[3] != 'NaN' and x[2] != 'nan' and x[3] != 'nan']
        def st(sel):
            d = [a - b for s, a, b in r if sel(s)]
            if not d: return (float('nan'), float('nan'), 0)
            m = sum(d) / len(d); return (math.sqrt(sum(x * x for x in d) / len(d)), m, len(d))
        rows.append((L, st(lambda s: True), [st(lambda s, lo=lo, hi=hi: lo <= s < hi) for lo, hi, _ in bands]))
    if not rows: continue
    print(f'plies {p[0]} against {p[1]}: rms (mean) of V_{p[0]} - V_{p[1]}')
    print('  L      all              ' + '  '.join(f'{b[2]:>18}' for b in bands))
    for L, a, bs in rows:
        print(f'  {L:<5} {a[0]:9.1f} ({a[1]:8.1f})  ' + '  '.join(f'{x[0]:9.1f} ({x[1]:7.1f})' for x in bs))
