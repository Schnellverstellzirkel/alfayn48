# parse mvals: played move against the best safe move at 3-ply and 1-ply; write the two afterstate pools
import pickle, re, numpy as np
cases = pickle.load(open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_cases.pkl', 'rb'))
blocks = open('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_mvals.txt').read().split('board ')[1:]
assert len(blocks) == len(cases), (len(blocks), len(cases))
gap3 = []; gap1 = []; A = []; Bp = []; prefer_played3 = 0; prefer_played1 = 0
for (k, b, a, dplayed, safe, won), blk in zip(cases, blocks):
    sc = {int(m.group(1)): (float(m.group(2)), float(m.group(3))) for m in re.finditer(r'move (\d): 3-ply\s+(\S+)\s+1-ply\s+(\S+)', blk)}
    best = max(safe, key=lambda x: sc[x[0]][0])
    g3 = sc[dplayed][0] - sc[best[0]][0]; g1 = sc[dplayed][1] - max(sc[d][1] for d, _ in safe)
    gap3.append(g3); gap1.append(g1); prefer_played3 += g3 > 0; prefer_played1 += g1 > 0
    A.append(a); Bp.append(best[1])
gap3 = np.array(gap3); gap1 = np.array(gap1)
print(f"{len(cases)} boards | f94 3-ply prefers the plug move over every safe move on {prefer_played3} ({100*prefer_played3/len(cases):.1f}%), 1-ply on {prefer_played1} ({100*prefer_played1/len(cases):.1f}%)")
print(f"  played minus best safe, 3-ply: median {np.median(gap3):.0f} points, quartiles {np.percentile(gap3,25):.0f} {np.percentile(gap3,75):.0f}; 1-ply median {np.median(gap1):.0f}")
R = 3
np.array([x for x in A for _ in range(R)], dtype='<u8').tofile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_poolA.bin')
np.array([x for x in Bp for _ in range(R)], dtype='<u8').tofile('/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/plug_poolB.bin')
print("pools", R * len(A))
