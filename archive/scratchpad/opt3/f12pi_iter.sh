#!/bin/bash
# data agent 2026-11-25 23:15: free12 policy iteration from the live player, iteration I (args: I [OPEN0]). Live moves of all batches so
# far (f12pi/blist*_*.txt) -> f12pi/live.bin; repr_freesolve8 FREE_PI: closure on the live moves from the 562 roots at 2^-25, stop at
# 31744 valued by the layout fit (f12stopfit.txt), cut children (0, 1), deviations at OPEN0 (default 1/1024) following the live policy.
# New boards without a live move -> f12pi/poolI_NNN.bin. Override stores (f12pol format: key, best, best; rank naming) on live-move
# states only: certified (Q_L alt > Q_U live) and loose (Q_L alt > Q_L live + 1e-2), with counts at 1e-3 for reference.
S=/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3; D=$S/f12pi; I=$1; O=${2:-0.0009765625}; T=$D/it${I}_o$O
cd /home/amipo/workspace/Glass-of-water/g2048
export G2048_SUMSPLIT=24576,28672,30720,31744,32256,32512,32768 G2048_TIGHT=3 G2048_TMAP=5,5,5,6,7,8,9,10,2,3,4,6,7,8,9,10 CLOS_NET=/mnt/steamlibrary/g2048math/nets/j11_ema_f94.bin
ls $D/blist*_*.txt | wc -l; target/release/repr_blistpol $D/live.bin $D/blist*_*.txt
FREE_PI=1 FREE_STOPFIT=$S/f12stopfit.txt FREE_POLICY=$D/live.bin FREE_OPEN0=$O FREE_STOP=31744 FREE_BORDER=$S/f12_border.txt FREE_UNKNOWN=${T}_unk.bin FREE_GAINDUMP=${T}_gain.bin CLOS_FLOOR=25 FREE_ROUNDS=1 FREE_RMAX=90000000 FREE_LMAX=12000000 /usr/bin/time -f "%e s %M KB" target/release/repr_freesolve8 $S/f12pol/roots562.bin 100000 2>&1 | grep -v "^  round" | cut -c1-420
python3 - <<PY
import numpy as np
T = '$T'; D = '$D'; I = '$I'
b = np.fromfile(T + '_unk.bin', dtype='<u8'); print(len(b), 'boards without a live move')
if '$O' == '0.0009765625':
    for i in range(0, len(b), 2000000): b[i:i + 2000000].tofile(f'{D}/pool{I}_%03d.bin' % (i // 2000000))
    print('written as', (len(b) + 1999999) // 2000000, f'pool files pool{I}_NNN.bin')
g = np.fromfile(T + '_gain.bin', dtype=np.dtype([('k','<u8'),('a','u1'),('p','u1'),('f','u1'),('qa','<f4'),('ql','<f4'),('qu','<f4')]))
lv = (g['f'] & 1) == 1; has = lv & (g['a'] != 0); w = g['qu'] - g['ql']
print(len(g), 'states with policy weight,', int(lv.sum()), 'with a live move; played width quantiles 10/50/90 %:', np.percentile(w[lv], [10, 50, 90]).round(4) if lv.any() else '-')
def store(sel, name):
    r = np.zeros(int(sel.sum()), dtype=np.dtype([('k','<u8'),('best','u1'),('near','u1')])); r['k'] = g['k'][sel]; r['best'] = g['a'][sel]; r['near'] = g['a'][sel]
    r = r[np.argsort(r['k'], kind='stable')]; assert (np.diff(r['k'].astype(np.int64)) != 0).all() if len(r) > 1 else True; r.tofile(f'{T}_{name}.bin'); return len(r)
c = has & (g['qa'] > g['qu']); l2 = has & (g['qa'] > g['ql'] + 1e-2); l3 = has & (g['qa'] > g['ql'] + 1e-3)
print(f'certified overrides (Q_L alt > Q_U live): {store(c, "cert")}; loose 1e-2 (Q_L alt > Q_L live + 1e-2): {store(l2, "loose2")}; loose 1e-3: {int(l3.sum())}')
for nm, s in [('certified', c), ('loose 1e-2', l2)]:
    if s.any(): print(f'  {nm}: mean Q_L alt - Q_U live {(g["qa"][s] - g["qu"][s]).mean():+.4f}, mean Q_L alt - Q_L live {(g["qa"][s] - g["ql"][s]).mean():+.4f}')
PY
