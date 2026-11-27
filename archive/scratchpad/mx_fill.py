# fill of macroxue's saved tuple table: share of valid entries in the stored chunks, at chunk sizes 512, 64, 16, 4
import sys, numpy as np
f = sys.argv[1]; NUM = int(sys.argv[2])            # array size (entries)
K = 512; nch = (NUM + K - 1) // K; bm = ((nch + 7) // 8 + 4095) // 4096 * 4096
hdr = np.fromfile(f, dtype='<u8', count=4)
print("header element_size, array_size, num_chunks, num_used:", hdr)
m = np.memmap(f, dtype='<u2', mode='r', offset=4096 + bm)
used = hdr[3]; tot = 0; valid = 0; pos = 0; sub = {64: [0, 0], 16: [0, 0], 4: [0, 0]}; hist = np.zeros(17, np.int64)
step = 1 << 16   # chunks per block
for a in range(0, used, step):
    b = min(used, a + step)
    x = np.asarray(m[a * K:b * K]).reshape(-1, K)
    v = (x >> 2) <= 16000
    tot += v.size; valid += v.sum()
    for s in sub:
        g = v.reshape(len(x), K // s, s).any(axis=2)
        sub[s][0] += g.sum(); sub[s][1] += g.size
    hist += np.bincount((v.mean(axis=1) * 16).astype(int), minlength=17)
print(f"stored chunks {used}, entries {tot}, valid {valid} ({100*valid/tot:.1f}%)")
for s, (u, n) in sub.items(): print(f"  sub-chunks of {s}: {u} of {n} hold a valid entry ({100*u/n:.1f}%); memory at that granularity {u*s*2/2**30:.2f} GiB")
print("  chunks by valid share (sixteenths):", hist.tolist())
