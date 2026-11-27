import numpy as np
src = open('mono_test.py').read().splitlines()[:-1]
exec('\n'.join(src))
def refined(R, C, K):
    D, pw, V, codes = solve(R, C, K); n = R*C
    cnt = np.stack([(D == d).sum(1) for d in range(K)], 1)
    print(f"--- board {R}x{C}, target {1<<K}: remove a tile that has no equal tile on the board, value at most target/8, other tiles remain")
    for d in range(1, K-2):
        tot = worse = better = 0; worst = 0.0; ex = None
        for i in range(n):
            m = (D[:, i] == d) & (cnt[:, d] == 1) & (cnt[:, 0] < n-1)
            s = codes[m]; r = s - d*pw[i]; diff = V[r] - V[s]
            tot += len(s); worse += int((diff < -1e-9).sum()); better += int((diff > 1e-9).sum())
            if len(s) and diff.min() < worst:
                k = int(diff.argmin()); worst = float(diff[k]); ex = (int(s[k]), int(r[k]))
        line = f"  remove lone {1<<d}-tile: pairs {tot}, lowers value in {worse} ({100*worse/max(tot,1):.2f}%), raises in {better} ({100*better/max(tot,1):.2f}%), worst drop {worst:.4f}"
        if ex: line += f" | [{show(ex[0],R,C,K)}] V={V[ex[0]]:.4f} -> [{show(ex[1],R,C,K)}] V={V[ex[1]]:.4f}"
        print(line)
refined(2, 3, 6); refined(3, 3, 5); refined(2, 4, 6)
