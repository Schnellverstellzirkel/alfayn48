# architecture agent 2026-11-25: share of each mask value in a .mask9 file (9-byte records: u64 key, u8 mask), streamed by memmap
import sys, numpy as np
r = np.memmap(sys.argv[1], dtype=[("k", "<u8"), ("m", "u1")], mode="r"); n = len(r); c = np.zeros(16, np.int64)
for i in range(0, n, 1 << 24): c += np.bincount(r["m"][i:i + (1 << 24)], minlength=16)
pc = [bin(v).count("1") for v in range(16)]
print(n, "boards |", " ".join(f"m{v}:{c[v]}" for v in range(16) if c[v]), "| one allowed move %.2f%%, two %.2f%%, three %.2f%%" % tuple(100 * sum(c[v] for v in range(16) if pc[v] == j) / n for j in (1, 2, 3)))
