# cal6.py ADMIT.bin OUT N SEED: a pool of the exits a re-solved mask admits (Lean's 16-byte records: u64 board, u32 visits, u8 live set,
# u8 new set, u8 exit moves of the new set, u8 0): N (board, exit move) pairs drawn in proportion to visits, the exit afterstate plus one
# new tile each; OUT.y the exit afterstates, OUT.v the band value the solve used (bands64.txt).
import sys, numpy as np; sys.path.insert(0, "/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv"); from trmv import mv
r = np.fromfile(sys.argv[1], dtype=np.dtype([("b", "<u8"), ("n", "<u4"), ("l", "u1"), ("x", "u1"), ("e", "u1"), ("z", "u1")]))
B = [l.split() for l in open("/mnt/steamlibrary/g2048math/u6log/cal/bands64.txt") if not l.startswith("#")]
bv = lambda s: next((float(x[2]) for x in B if int(x[0]) <= s <= int(x[1])), float("nan"))
pairs = [(int(b), d, int(n)) for b, n, e in zip(r["b"], r["n"], r["e"]) for d in range(4) if e >> d & 1]
print(f"cal6: {len(r)} boards, {len(pairs)} admitted exit moves, {r['n'].sum()} visits; boards with the live set holding no exit: {((r['l'] & r['e']) == 0).mean():.4f}")
w = np.array([p[2] for p in pairs], dtype=float); rng = np.random.default_rng(int(sys.argv[4])); idx = rng.choice(len(pairs), int(sys.argv[3]), p=w / w.sum())
ts = lambda y: sum(1 << ((y >> (4 * i)) & 15) for i in range(16) if (y >> (4 * i)) & 15)
out, ys, vs = [], [], []
for i in idx:
    b, d, _ = pairs[i]; y = mv(b, d); e = [c for c in range(16) if (y >> (4 * c)) & 15 == 0]; c = e[rng.integers(len(e))]
    out.append(y | ((1 if rng.random() < 0.9 else 2) << (4 * c))); ys.append(y); vs.append(bv(ts(y)))
np.array(out, dtype="<u8").tofile(sys.argv[2]); np.array(ys, dtype="<u8").tofile(sys.argv[2] + ".y"); np.array(vs, dtype="<f4").tofile(sys.argv[2] + ".v")
print(f"cal6: pool {sys.argv[2]}: {len(out)} exits, mean band value {np.nanmean(vs):.4f}")
