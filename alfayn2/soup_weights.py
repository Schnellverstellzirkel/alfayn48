#!/usr/bin/env python3
"""Zero-Cost Linear Weight-Space Model Soup for Alfayn 16x6 / 16x6+4x8r checkpoints.

Because 16x6+4x8r is 100% linear in weights W:
  sum_i alpha_i * V(s; W_i) == V(s; sum_i alpha_i * W_i)
with 0.00 ms extra inference cost! Streams chunk-by-chunk with < 256 MB RAM.
"""
import argparse
import os
import numpy as np


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out", help="Output FP32 .bin path")
    ap.add_argument("--in", dest="inputs", action="append", required=True,
                    help="Input spec PATH:WEIGHT (e.g. a.bin:0.5)")
    ap.add_argument("--chunk-mb", type=int, default=64)
    args = ap.parse_args()

    pairs = []
    for spec in args.inputs:
        p, w = spec.rsplit(":", 1)
        pairs.append((p, float(w)))
    wsum = sum(w for _, w in pairs)
    assert abs(wsum) > 1e-9, "Weights sum to 0"
    pairs = [(p, w / wsum) for p, w in pairs]

    sz = os.path.getsize(pairs[0][0])
    assert sz % 4 == 0
    for p, _ in pairs[1:]:
        assert os.path.getsize(p) == sz, f"Size mismatch: {p} ({os.path.getsize(p)} vs {sz})"
    n = sz // 4
    chunk = (args.chunk_mb * 1024 * 1024) // 4

    ins = [(np.memmap(p, dtype=np.float32, mode="r", shape=(n,)), w) for p, w in pairs]
    out = np.memmap(args.out, dtype=np.float32, mode="w+", shape=(n,))

    for off in range(0, n, chunk):
        end = min(off + chunk, n)
        acc = np.zeros(end - off, dtype=np.float32)
        for mm, w in ins:
            acc += np.float32(w) * mm[off:end]
        assert np.isfinite(acc).all(), f"Non-finite weights in Model Soup at offset {off}!"
        out[off:end] = acc
    out.flush()
    print(f"Created Model Soup {args.out} ({sz/1e9:.2f} GB) from "
          + " + ".join(f"{w:.3f}*{os.path.basename(p)}" for p, w in pairs))


if __name__ == "__main__":
    main()
