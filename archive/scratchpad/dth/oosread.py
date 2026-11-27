# networks agent 2026-11-26: the head tie-break arm against the base on the out-of-sample bases, per game (after tech A's dvread.py).
import sys, os, collections
D = sys.argv[1]; seeds = [int(sys.argv[2])] if len(sys.argv) > 2 else range(30010, 30026)
B = '/mnt/steamlibrary/g2048math/traces/base/c_a81d905e0877_empty_500_%d.out'; tot = collections.Counter()
for s in seeds:
    o = f'{D}/s{s}.out'
    if not os.path.exists(o): continue
    base = open(B % s).read().splitlines(); arm = open(o).read().splitlines(); fires = collections.Counter()
    for l in open(f'{D}/s{s}.src'):
        p = l.split()
        if len(p) >= 5 and p[4] == '10': fires[int(p[0])] += 1
    for g, a in enumerate(arm):
        b = base[g]; fz = fires.get(g, 0); tot['games'] += 1
        if fz == 0:
            if a != b: tot['NON-FIRED GAMES THAT DIFFER'] += 1
        else:
            tot['fired games'] += 1; tot['changed moves'] += fz; bw = b.split()[0] == '1'; aw = a.split()[0] == '1'
            tot['base wins on fired games'] += bw; tot['arm wins on fired games'] += aw; tot['gained'] += aw and not bw; tot['lost'] += bw and not aw
print(('seed %d: ' % seeds[0] if len(seeds) == 1 else 'all: ') + ' | '.join(f'{k} {v}' for k, v in tot.items()))
