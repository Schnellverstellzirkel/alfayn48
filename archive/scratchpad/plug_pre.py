import pickle, collections, numpy as np
exec(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_origin.py').read().split('recs = []')[0])
recs = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_recs.pkl', 'rb')); cases = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_cases.pkl', 'rb'))
pe = collections.Counter(); col = collections.Counter(); mer = collections.Counter(); sums = []
for (k, b1, a1, dpl, safe, won) in cases:
    r = recs[k]; b = tuple(int(x) for x in r['boards'][-2]); a = tuple(int(x) for x in r['afters'][-1]); P = [int(x) for x in r['P']]
    e = [i for i in range(16) if b[i] == 0]; pe[len(e)] += 1
    # frame coordinates of the empty cells: P maps frame index -> raw cell
    inv = {P[j]: j for j in range(16)}
    col[tuple(sorted(inv[i] for i in e))] += 1
    mer[sum(1 for x in a if x) - sum(1 for x in b if x)] += 1
    sums.append(r['sum0'])
print('empties on the board before the onset', sorted(pe.items()))
print('frame cells of those empties (0..3 row 1 from the corner, 4..7 row 2, ...):', col.most_common(6))
print('tiles removed by merges in the plug move', sorted(mer.items()))
print('tile sum at the onset: quartiles', np.percentile(sums, [25, 50, 75]))
