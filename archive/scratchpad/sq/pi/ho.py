import sys, math, collections
G = 28000
rows = [list(map(int, l.split())) for l in open(sys.argv[1])]
names = {0: 'st11k to uni6x at 30720', 1: 'uni6x to uni8q at 31744', 2: 'uni8q to sq8y at 32640', 3: 'uni8q to the store u8m_CD at 31744'}
srcn = ['sq8y', 'uni8q', 'st11k', 'uni6x', 'st13c', 'st12i', 'none']
B = 32
for h in range(4):
    R = [r for r in rows if r[2] == h]
    n = len(R); w = sum(r[1] for r in R)
    print(f"== {names[h]}: {n} arrivals ({n / G:.3f} a game), win {w / n:.4f}")
    # outside at arrival, against in-list arrivals at the same arrival sum
    ins = collections.defaultdict(lambda: [0, 0])
    for r in R:
        if r[4] == 1: ins[r[3]][0] += 1; ins[r[3]][1] += r[1]
    for hm in (1, 0):
        O = [r for r in R if r[4] == 0 and r[5] == hm]
        if not O: print(f"   outside at arrival, largest tile {'in' if hm else 'off'} a corner: 0"); continue
        a = sum(r[1] for r in O) / len(O); e = sum(ins[r[3]][1] / ins[r[3]][0] for r in O if ins[r[3]][0]) / len(O)
        se = math.sqrt(max(a * (1 - a), 1e-9) / len(O))
        print(f"   outside at arrival, largest tile {'in' if hm else 'off'} a corner: {len(O)} ({len(O) / n:.4f} of arrivals); win {a:.4f} against {e:.4f}; lost {100 * len(O) / G * (e - a):+.3f} +- {100 * len(O) / G * se:.3f} points a game")
    # exits during the stage: first board outside after an in-list arrival
    I = [r for r in R if r[4] == 1]
    def ref(x):
        # in-list arrivals still in the stage at sum x with no exit before x
        s = [r for r in I if (r[6] == 0 or r[6] > x) and (r[16] == 1 or r[17] >= x)]
        return sum(r[1] for r in s) / len(s) if s else float('nan'), len(s)
    cache = {}
    for hm in (1, 0):
        X = [r for r in I if r[6] > 0 and r[7] == hm]
        if not X: print(f"   exits during the stage, largest tile {'in' if hm else 'off'} a corner: 0"); continue
        a = sum(r[1] for r in X) / len(X); es = 0.0
        for r in X:
            x = r[6] // B * B
            if x not in cache: cache[x] = ref(x)[0]
            es += cache[x]
        e = es / len(X); se = math.sqrt(max(a * (1 - a), 1e-9) / len(X))
        ss = sorted(r[6] for r in X)
        print(f"   exits during the stage, largest tile {'in' if hm else 'off'} a corner: {len(X)} ({len(X) / n:.4f} of arrivals), exit sums {ss[0]} / {ss[len(ss) // 2]} / {ss[-1]}; win {a:.4f} against {e:.4f} for games still inside at that sum; lost {100 * len(X) / G * (e - a):+.3f} +- {100 * len(X) / G * se:.3f} points a game")
    sc = [sum(r[9 + i] for r in R) for i in range(7)]; tot = sum(sc)
    if tot: print("   who plays the boards outside the list: " + ", ".join(f"{srcn[i]} {sc[i] / tot:.3f}" for i in range(7) if sc[i]) + f" ({tot} boards, {tot / n:.2f} per arrival)")
    if h == 3:
        adv, ha, an, hn = (sum(r[18 + i] for r in R) for i in range(4))
        print(f"   over the stage: uni8q advises on {adv} boards ({adv / n:.1f} per arrival); the store holds {ha / adv:.5f} of them; lost advice {an} boards ({an / n:.3f} per arrival); held where uni8q gives none: {hn}")
