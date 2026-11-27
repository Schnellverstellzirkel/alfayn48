"""The trained 8x6 n-tuple network, read from the weights file: per-lookup indices and weights, the value, a TD step."""
import os
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
PATS = ["012456", "456789", "012345", "234569", "01259a", "345678", "134567", "01489a"]
W = np.memmap(os.path.join(HERE, "..", "weights", "fine8.bin"), dtype=np.float32, mode="r")
def grid(b): return [[(b >> (4 * (4 * r + c))) & 0xF for c in range(4)] for r in range(4)]
def syms(b):
    g = np.array(grid(b))
    out = []
    for t in (False, True):
        x = g.T if t else g
        for k in (x, x[:, ::-1], x[::-1, :], x[::-1, ::-1]):
            out.append(k)
    return out
def lookups(b):
    """list of (pattern p, symmetry s, index, weight)"""
    res = []
    for s, g in enumerate(syms(b)):
        flat = g.reshape(-1)
        for p, pat in enumerate(PATS):
            idx = 0
            for j, ch in enumerate(pat): idx |= int(flat[int(ch, 16)]) << (4 * j)
            res.append((p, s, idx, float(W[(p << 24) | idx])))
    return res
def value(b): return sum(l[3] for l in lookups(b))
if __name__ == "__main__":
    import sys
    sys.path.insert(0, HERE)
    from viz import load_replay
    R = load_replay(os.path.join(HERE, "..", "out", "replays_fine4", "game0162.txt"))
    for k in (100, 1800, 6000):
        b, d, a, nb = R[k]
        print(k, "V(afterstate) %.0f" % value(a), "nweights", len(lookups(a)))
