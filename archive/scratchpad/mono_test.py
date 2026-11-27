import numpy as np, sys
def solve(R, C, K):
    n = R*C; N = K**n
    codes = np.arange(N, dtype=np.int64)
    D = np.empty((N, n), dtype=np.int8); t = codes.copy()
    for i in range(n):
        D[:, i] = t % K; t //= K
    pw = K ** np.arange(n, dtype=np.int64)
    S = np.zeros(N, dtype=np.int64)
    for i in range(n):
        d = D[:, i].astype(np.int64); S += np.where(d > 0, 1 << d, 0)
    def line_table(L):
        M = K**L; new = np.zeros(M, dtype=np.int64); win = np.zeros(M, dtype=bool)
        for c in range(M):
            ds = [(c // K**j) % K for j in range(L)]; tiles = [d for d in ds if d]
            out = []; j = 0; w = False
            while j < len(tiles):
                if j+1 < len(tiles) and tiles[j] == tiles[j+1]:
                    v = tiles[j]+1
                    if v >= K: w = True; v = 0
                    out.append(v); j += 2
                else:
                    out.append(tiles[j]); j += 1
            out += [0]*(L-len(out))
            new[c] = sum(d * K**j for j, d in enumerate(out)); win[c] = w
        return new, win
    tabs = {L: line_table(L) for L in {R, C}}
    moves = [[[r*C+c for c in range(C)] for r in range(R)],
             [[r*C+c for c in reversed(range(C))] for r in range(R)],
             [[r*C+c for r in range(R)] for c in range(C)],
             [[r*C+c for r in reversed(range(R))] for c in range(C)]]
    A = []; WIN = []
    for lines in moves:
        a = np.zeros(N, dtype=np.int64); w = np.zeros(N, dtype=bool)
        for cells in lines:
            L = len(cells); new, wt = tabs[L]
            lc = np.zeros(N, dtype=np.int64)
            for j, cidx in enumerate(cells): lc += D[:, cidx].astype(np.int64) * K**j
            nl = new[lc]; w |= wt[lc]
            for j, cidx in enumerate(cells):
                a += (nl % K) * pw[cidx]; nl //= K
        A.append(a); WIN.append(w)
    V = np.zeros(N); W = np.zeros(N)
    order = np.argsort(S, kind='stable'); Ss = S[order]
    bounds = np.flatnonzero(np.diff(Ss)) + 1
    starts = np.concatenate(([0], bounds)); ends = np.concatenate((bounds, [N]))
    for st, en in zip(starts[::-1], ends[::-1]):
        idx = order[st:en]
        acc = np.zeros(len(idx)); ne = np.zeros(len(idx))
        for i in range(n):
            e = D[idx, i] == 0
            ii = idx[e]
            acc[e] += 0.9*V[ii + pw[i]] + 0.1*V[ii + 2*pw[i]]; ne += e
        W[idx] = np.where(ne > 0, acc/np.maximum(ne, 1), 0.0)
        best = np.zeros(len(idx))
        for a, w in zip(A, WIN):
            am = a[idx]; legal = am != idx
            val = np.where(w[idx], 1.0, np.where(legal, W[am], 0.0))
            best = np.maximum(best, val)
        V[idx] = best
    return D, pw, V, codes
def show(code, R, C, K):
    ds = [(int(code) // K**j) % K for j in range(R*C)]
    return ' / '.join(' '.join(str(1 << d) if d else '.' for d in ds[r*C:(r+1)*C]) for r in range(R))
def tests(R, C, K):
    D, pw, V, codes = solve(R, C, K); n = R*C
    print(f"--- board {R}x{C}, target {1<<K}, states {K**n}")
    s2 = pw[0] + pw[1]; print("  V(two 2-tiles adjacent in a corner) =", round(float(V[s2]), 6))
    for d in range(1, K):
        tot = worse = better = 0; worst = 0.0; ex = None
        for i in range(n):
            m = D[:, i] == d; s = codes[m]; r = s - d*pw[i]
            diff = V[r] - V[s]; tot += len(s); worse += int((diff < -1e-9).sum()); better += int((diff > 1e-9).sum())
            if len(s) and diff.min() < worst:
                k = int(diff.argmin()); worst = float(diff[k]); ex = (int(s[k]), int(r[k]))
        line = f"  remove one {1<<d}-tile: pairs {tot}, removal lowers value in {worse} ({100*worse/tot:.2f}%), raises in {better} ({100*better/tot:.2f}%), worst drop {worst:.4f}"
        if ex: line += f" | example [{show(ex[0],R,C,K)}] V={V[ex[0]]:.4f} -> [{show(ex[1],R,C,K)}] V={V[ex[1]]:.4f}"
        print(line)
    for d in range(2, K):
        tot = worse = better = 0
        for i in range(n):
            m = D[:, i] == d; s = codes[m]; r = s - pw[i]
            diff = V[r] - V[s]; tot += len(s); worse += int((diff < -1e-9).sum()); better += int((diff > 1e-9).sum())
        print(f"  halve one {1<<d}-tile: pairs {tot}, lowers value in {worse} ({100*worse/tot:.2f}%), raises in {better} ({100*better/tot:.2f}%)")
tests(2, 2, 4); tests(2, 2, 5); tests(2, 3, 6); tests(3, 3, 5); tests(2, 4, 6)
