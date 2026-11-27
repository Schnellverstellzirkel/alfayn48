# probe 3: forced exits (no legal move stays in the list): the latest earlier board of the stage with two or more list-keeping moves
import collections, statistics
L = '/mnt/steamlibrary/g2048math/lean_sq'
tab = {0: 'sq8y', 1: 'uni8q', 2: 'st11k', 3: 'uni6x', 4: 'st13c', 5: 'st12i', 6: 'no table'}
rows = [l.split() for l in open(f'{L}/hoprobe.txt')]
for h, nm, nx in ((0, 'uni6x', 3), (1, 'uni8q', 1)):
    F = [r for r in rows if r[2] == str(h) and r[8] == '0']
    for hm in ('0', '1'):
        G = [r for r in F if r[4] == hm]
        if not G: continue
        J = [r for r in G if r[14] != '99']
        print(f"== {nm} stage, forced exits with the largest tile {'off' if hm == '0' else 'in'} a corner: {len(G)} games, win {sum(int(r[1]) for r in G) / len(G):.3f}; a choice board found in {len(J)}")
        if not J: continue
        bk = sorted(int(r[14]) for r in J); print(f"   boards back from the forced board: median {bk[len(bk) // 2]}, 1 back {sum(b == 1 for b in bk)}, 2 to 5 back {sum(2 <= b <= 5 for b in bk)}, more {sum(b > 5 for b in bk)}")
        c = collections.Counter()
        for r in J:
            s, adv, pd = int(r[15]), int(r[16]), int(r[17])
            who = tab[s]; kind = 'no advice' if adv == 16 else ('in the table\'s set' if adv >> pd & 1 else 'outside the table\'s set')
            c[(who, kind)] += 1
        for k, n in c.most_common(): print(f"   chosen by {k[0]:9s} ({nm}'s view: {k[1]}): {n}")
        dp = [float(r[19]) for r in J]; da = [float(r[20]) for r in J]
        better = sum(a < p - 1e-9 for p, a in zip(dp, da)); same = sum(abs(a - p) < 1e-9 for p, a in zip(dp, da))
        print(f"   chance the next board has no list-keeping move: played {statistics.mean(dp):.3f}, best other keeping move {statistics.mean(da):.3f}; the other is safer in {better}, equal in {same}, worse in {len(J) - better - same}")
        print(f"   the played move keeps the largest tile in a corner in {sum(r[21] == '1' for r in J)}, the safer alternative in {sum(r[22] == '1' for r in J)}")
        W = [r for r in J if float(r[20]) < float(r[19]) - 1e-9]
        if W: print(f"   games where a safer keeping move existed: {len(W)}, win {sum(int(r[1]) for r in W) / len(W):.3f}; others win {sum(int(r[1]) for r in J if r not in W) / max(1, len(J) - len(W)):.3f}")
