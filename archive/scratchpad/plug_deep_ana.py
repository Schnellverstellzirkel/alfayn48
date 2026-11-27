import pickle, re, numpy as np
items = [e for e in pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_deep.pkl', 'rb')) if e['alts']]; R = 3
w = np.loadtxt('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_rep_D.out', usecols=0)
blocks = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_deepmvals.txt').read().split('board ')[1:]; assert len(blocks) == len(items)
rows = []
for e, blk in zip(items, blocks):
    sc = {int(m.group(1)): float(m.group(2)) for m in re.finditer(r'move (\d): 3-ply\s+(\S+)', blk)}
    wr = {d: w[i:i + R].mean() for d, i in e['pos'].items()}
    bf = max(e['alts'], key=lambda d: sc[d])
    rows.append((e['k'], e['case'], wr[e['played']], wr[bf], max(wr[d] for d in e['alts']), sc[bf] - sc[e['played']]))
a = np.array(rows)
print(f"{len(a)} boards with a non-filling frame-keeping move, {len(set(a[:,1]))} games")
for lo, hi in ((4, 6), (7, 9), (10, 12), (4, 12)):
    m = (a[:, 0] >= lo) & (a[:, 0] <= hi); d = a[m, 3] - a[m, 2]; d2 = a[m, 4] - a[m, 2]
    print(f"  {lo:2d} to {hi:2d} moves before: {m.sum():4d} boards | played {100*a[m,2].mean():5.1f}% | f94's best non-filling move {100*a[m,3].mean():5.1f}%, minus played {100*d.mean():+6.2f} +- {100*d.std(ddof=1)/np.sqrt(m.sum()):.2f} | replay's best (biased up) {100*d2.mean():+6.2f}")
# per game: the first (latest-onset-nearest is k=4) board, counted from the onset outward, where f94's best non-filling move replays within 3 points (one game of three is 33 points, so this is by the 3-game mean)
m = (a[:, 3] - a[:, 2]) >= -0.03
print(f"  boards where f94's best non-filling move replays at least as well as the played move (3-game means): {m.sum()} of {len(a)}")
f94pref = a[:, 5] > 0
print(f"  f94 3-ply prefers the non-filling move on {f94pref.sum()} boards (the player's other layers or deeper search played the filling move): diff {100*(a[f94pref,3]-a[f94pref,2]).mean():+.2f} +- {100*(a[f94pref,3]-a[f94pref,2]).std(ddof=1)/np.sqrt(max(f94pref.sum(),2)):.2f}")
