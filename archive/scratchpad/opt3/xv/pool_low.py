# data agent 2026-11-27 16:05 (coordinator): the 2-against-4 pool for real afterstates at 32256..32639 (uni8q's domain), kept for the next
# uni8q-family solve: children_low.bin (all 28,000 games from empty) and probe_low_s10.bin (games 0, 10, 20, ...: one in ten).
import numpy as np
X = '/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/xv'; k = set()
for l in open(f'{X}/aft_low.txt'):
    p = l.split()
    if int(p[1]) % 10: continue
    x = int(p[0], 16)
    for j in range(16):
        if (x >> (4 * j)) & 15 == 0: k.add(x | (1 << (4 * j))); k.add(x | (2 << (4 * j)))
np.array(sorted(k), dtype='<u8').tofile(f'{X}/probe_low_s10.bin'); print(len(k), 'children in the one-in-ten sample')
