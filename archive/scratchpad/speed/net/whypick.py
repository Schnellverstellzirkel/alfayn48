# whypick.py: 200 boards where K=2 and full depth choose differently (umdiff lines of why_dump.log), spread over the tile sum,
# and the two pools of afterstates for paired rollouts (each afterstate R times, the same game index in both pools)
import sys, random, struct
N = sys.argv[1]; R = int(sys.argv[2]); random.seed(11)
L = [l.split() for l in open(f'{N}/why_dump.log') if l.startswith('umdiff ')]
bands = {}
for x in L: bands.setdefault(min(int(x[4]) >> 11, 16), []).append(x)    # bands of 2048 of the tile sum
keys = sorted(bands); pick = []; per = max(1, 200 // len(keys))
for k in keys: pick += random.sample(bands[k], min(per, len(bands[k])))
rest = [x for x in L if x not in pick]; pick += random.sample(rest, max(0, min(200 - len(pick), len(rest))))
pick = pick[:200]
with open(f'{N}/why_boards.txt', 'w') as f:
    for x in pick: f.write(' '.join(x[1:]) + '\n')
for col, name in [(10, 'full'), (11, 'k2')]:
    with open(f'{N}/why_pool_{name}.bin', 'wb') as f:
        for x in pick:
            for _ in range(R): f.write(struct.pack('<Q', int(x[col], 16)))
print(f'{len(L)} differing boards in the dump, {len(pick)} picked, {len(pick) * R} rollouts per arm; by band of 2048:', {k: len(v) for k, v in bands.items()})
