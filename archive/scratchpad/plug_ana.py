import pickle, collections, numpy as np, sys
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
recs = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_recs.pkl', 'rb'))
N = len(recs); W = np.mean([r['won'] for r in recs]); print(f"{N} games, won {100*W:.1f}%")
print("onset tile sum: before 31744", sum(r['sum0'] < 31744 for r in recs), "| from 31744", sum(r['sum0'] >= 31744 for r in recs))
print("moves from onset to the first plug board at 31744+: median", np.median([r['dur'] for r in recs]))
cat = collections.Counter(); won = collections.defaultdict(list)
for r in recs:
    if r['j0'] == 0: k = 'at the game start'
    elif r['aft_slot'] == 0:
        k = 'spawn into the slot' + (', forced (1 empty)' if r['aft_emp'] == 1 else f", {min(r['aft_emp'],4)}{'+' if r['aft_emp']>=4 else ''} empties") + (', slot open before the move' if r['prev_slot'] == 0 else ', the move opened the slot')
    elif r['prev_slot'] in (1, 2) and not r['prev_frame']: k = 'small tile already there, row 1 became the three largest'
    elif r['prev_slot'] in (1, 2): k = 'small tile already there (other)'
    else: k = 'the move pushed a small tile in'
    r['cat'] = k; cat[k] += 1; won[k].append(r['won'])
for k, v in sorted(cat.items(), key=lambda x: -x[1]): print(f"  {k:75s} {v:4d} ({100*v/N:4.1f}%) won {100*np.mean(won[k]):5.1f}%")
# what the slot held before the opening move, and what the opening move did with it
op = [r for r in recs if r['j0'] > 0 and r['aft_slot'] == 0 and r['prev_slot'] != 0]
print("slot opened by the move: value in the slot before", collections.Counter(r['prev_slot'] for r in op).most_common())
def fdir(r):   # the move in frame terms: row 1 runs from P[0] to P[3]
    P = r['P']; b = r['boards'][-2]; a = r['afters'][-1]
    out = []
    for dd in r['move']:
        # which way did the corner tile's row slide: test on a marker board
        pass
    return r['move']
# exact avoidance before the onset
print("\nAVOIDANCE: probability of a plug within k moves under the best frame-keeping play, from the board k moves before the onset")
for k in (1, 2, 3):
    vals = []; chosen = []
    for r in recs:
        if r['j0'] < k or len(r['boards']) < k + 1: continue
        b = r['boards'][-1 - k]; P = tuple(r['P'])
        if not frame_ok(b, P): vals.append(None); continue
        vals.append(avoid(b, P, k)[0])
    v = [x for x in vals if x is not None]
    nz = sum(1 for x in v if x < 1e-12)
    print(f"  k = {k}: {len(vals)} boards, frame already broken on {sum(x is None for x in vals)}, avoidable for sure {nz} ({100*nz/max(len(v),1):.1f}%), mean best probability {np.mean(v):.3f}, unavoidable (prob 1) {sum(1 for x in v if x > 0.999)}")
# one move before: the chosen move's probability against the best
print("\nONE MOVE BEFORE THE ONSET: plug probability of the chosen move against the best frame-keeping move")
rows = []
for r in recs:
    if r['j0'] < 1: continue
    b = r['boards'][-2]; a = r['afters'][-1]; P = tuple(r['P'])
    def q1(a):
        emp = [i for i in range(16) if a[i] == 0]
        if plugged(a, P): return 1.0
        return sum(pv / len(emp) for i in emp for v, pv in ((1, .9), (2, .1)) if plugged(tuple(a[:i]) + (v,) + tuple(a[i+1:]), P))
    qc = q1(a); legal = [mv(b, d) for d in range(4) if mv(b, d) != b]
    qk = [q1(x) for x in legal if frame_ok(x, P)]; qall = [q1(x) for x in legal]
    rows.append((qc, min(qk) if qk else None, len(legal), len(qk), r['won']))
qc = np.array([x[0] for x in rows]); qb = np.array([np.nan if x[1] is None else x[1] for x in rows])
print(f"  {len(rows)} onsets | chosen move: mean plug probability {qc.mean():.3f}, certain (1.0) {np.sum(qc>0.999)} | a frame-keeping move with probability 0 existed on {np.sum(qb<1e-12)} | only one legal move {sum(1 for x in rows if x[2]==1)} | no frame-keeping move {np.sum(np.isnan(qb))}")
for lo, hi in ((0, .3), (.3, .7), (.7, 1.01)):
    m = (qc >= lo) & (qc < hi); print(f"    chosen probability {lo:.1f} to {hi:.1f}: {m.sum()} onsets, a safe move existed on {np.sum(m & (qb<1e-12))}")
pickle.dump(rows, open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rows.pkl', 'wb'))
