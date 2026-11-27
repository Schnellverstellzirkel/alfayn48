import sys, subprocess, collections, math
# data agent: entropy of the 4-bit masks of masked-table layers against their zstd size (zn)
for f in sys.argv[1:]:
    raw = subprocess.run(['zstd', '-dc', f], capture_output=True).stdout
    c = collections.Counter(raw)   # byte = two masks
    n = collections.Counter()
    for b, k in c.items(): n[b & 15] += k; n[b >> 4] += k
    n.pop(0, None)   # the padding nibble of an odd count
    tot = sum(n.values()); h = -sum(k / tot * math.log2(k / tot) for k in n.values())
    hb = -sum(k / len(raw) * math.log2(k / len(raw)) for k in c.values())   # order-0 entropy of the byte pairs
    import os; z = os.path.getsize(f)
    print(f"{f}: {tot} masks, {len(set(n))} distinct, H0 {h:.3f} bits, pair H0 {hb/2:.3f} bits per mask, zstd-3 now {8*z/tot:.3f} bits per mask, top {[(m, round(k/tot,3)) for m,k in n.most_common(4)]}")
