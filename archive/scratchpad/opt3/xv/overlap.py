import numpy as np
S='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3'
V = {int(l[:16], 16) for l in open('/mnt/steamlibrary/g2048math/chain/sq8y_probe_vals.txt')}
k = np.fromfile(f'{S}/xv/children.bin', '<u8'); n = sum(1 for x in k if int(x) in V); print(len(k), 'children,', n, 'in the old probe values')
full = 0; tot = 0
for l in open(f'{S}/xv/aft.txt'):
    x = int(l[:16], 16); e = [j for j in range(16) if (x >> (4 * j)) & 15 == 0]; tot += 1
    if all((x | (1 << 4 * j)) in V and (x | (2 << 4 * j)) in V for j in e): full += 1
print(tot, 'afterstates,', full, 'with every child in the old probe')
