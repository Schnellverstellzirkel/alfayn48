# architecture agent 2026-11-25: free and costly store misses (coordinator's Syzygy idea). From msplay_cK.txt and both arms' traces:
# on the shared prefix of each game (before its first differing move) every miss is exact: free = the same move as the reference.
# After the first differing move only the store arm's own path exists, so INSET is the reading there (1 free, 0 costly).
import sys, collections, struct
A = sys.argv[1]; chunks = [int(x) for x in sys.argv[2:]]
def games(p):
    w = open(p, "rb").read(); v = struct.unpack(f"<{len(w) // 8}Q", w); out, cur = [], []
    for x in v:
        if x == 0: out.append(cur); cur = []
        else: cur.append(x)
    return out
band = lambda s: "30720-31743" if s < 31744 else ("31744-32511" if s < 32512 else "32512+")
C = collections.Counter(); games_with = collections.Counter()
for k in chunks:
    R, S = games(f"{A}/tr/ref_c{k}.tr"), games(f"{A}/tr/st_c{k}.tr")
    mp = collections.defaultdict(dict)
    for l in open(f"{A}/msplay_c{k}.txt"):
        f = l.split(); mp[int(f[2])][(int(f[3]), int(f[1]))] = (int(f[4]), int(f[6]), int(f[7]))
    for i in range(250):
        g = k + i; r, s = R[i], S[i]
        j = next((x for x in range(min(len(r), len(s))) if r[x] != s[x]), None); dm = None if j is None else j // 2
        for (m, tb), (sm, mask, ins) in mp[g].items():
            if tb == 3 and (m, 1) in mp[g]: C[("shadowed", tb, band(sm), "")] += 1; continue
            n1 = "set of 1" if bin(mask).count("1") == 1 else "set of 2+"
            if dm is None or m < dm: C[("prefix free", tb, band(sm), n1)] += 1
            elif m == dm: C[("prefix COSTLY", tb, band(sm), n1)] += 1; games_with[tb] += 1
            else: C[("after, INSET " + str(ins), tb, band(sm), n1)] += 1
for key in sorted(C): print(*key, C[key])
print("games whose first differing move is a miss of table 1:", games_with[1], "| of table 3:", games_with[3])
