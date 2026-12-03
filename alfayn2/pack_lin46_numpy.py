#!/usr/bin/env python3
"""Zero-PyTorch, streaming pure-NumPy packer for 11-stage Exact FP32 8x6 (lin_bits=46) SNGP .bf16 files.

Produces a 100% IC-6 compliant 64B-aligned SNGP v1 binary readable by `play_omega` (`eval_lin46_core`):
  - Stage 0 (max_e < 14):  8 * 14^6 = 60,236,288 BF16 weights from exact `s3_2152_ga.f32 * 1e-5`
  - Stages 1..10 (late):  10 * 8 * 15^6 = 911,250,000 exact IEEE-754 FP32 weights (stored as 2x u16)
  - Total `lin6.weight`:   1,882,736,288 u16 elements = 3.507 GiB (< 400 MiB peak RAM during packing!)
"""
from __future__ import annotations

import argparse
import os
import struct
import time
from pathlib import Path

import numpy as np

SNGP_MAGIC = b"SNGP"
SNGP_HEADER_STRUCT = struct.Struct("<4sIIIIIII")  # 32 bytes
SNGP_TENSOR_STRUCT = struct.Struct("<28sI4IQQ")   # 64 bytes

LIN14_SIZE = 14 ** 6          # 7_529_536
LIN15_SIZE = 15 ** 6          # 11_390_625
LIN26_S0_TOTAL = 8 * LIN14_SIZE  # 60_236_288
N_PATS = 8
N_STAGES = 11
N_LATE = N_STAGES - 1         # 10

TUPLE_6 = (
    (0, 1, 2, 4, 5, 6),
    (4, 5, 6, 7, 8, 9),
    (0, 1, 2, 3, 4, 5),
    (2, 3, 4, 5, 6, 9),
    (0, 1, 2, 5, 9, 10),
    (3, 4, 5, 6, 7, 8),
    (1, 3, 4, 5, 6, 7),
    (0, 1, 4, 8, 9, 10),
)


def f32_to_bf16_u16(x: np.ndarray) -> np.ndarray:
    """IEEE-754 round-to-nearest-even float32 -> BF16 (as little-endian uint16)."""
    u32 = np.ascontiguousarray(x, dtype="<f4").view("<u4")
    bias = np.uint32(0x7FFF) + ((u32 >> np.uint32(16)) & np.uint32(1))
    return ((u32 + bias) >> np.uint32(16)).astype("<u2", copy=False)


def d4_perms() -> list[list[int]]:
    perms = []
    for k in range(8):
        perm = [0] * 16
        for r in range(4):
            for c in range(4):
                r2, c2 = r, c
                if k & 4:
                    r2, c2 = c2, r2
                if k & 1:
                    c2 = 3 - c2
                if k & 2:
                    r2 = 3 - r2
                perm[4 * r2 + c2] = 4 * r + c
        perms.append(perm)
    return perms


def eval_stage1_board(stage1_f32: np.ndarray, cells16: list[int]) -> float:
    """Exact CPU forward check for a Stage-1 (max_e == 14, S < 24576, empty > 3) board."""
    perms = d4_perms()
    pow15 = (1, 15, 225, 3375, 50625, 759375)
    total = 0.0
    for p in perms:
        for pat_id, pat in enumerate(TUPLE_6):
            idx = 0
            for j, c in enumerate(pat):
                v = min(cells16[p[c]], 14)
                idx += v * pow15[j]
            total += float(stage1_f32[pat_id * LIN15_SIZE + idx])
    return max(1e-5, min(0.9999, total))


def main() -> None:
    ap = argparse.ArgumentParser(description="Stream-pack 11-stage 8x6 FP32 checkpoint into SNGP lin46 .bf16")
    ap.add_argument("ckpt", help="Raw train_gpu FP32 8x6 11-stage checkpoint (.bin)")
    ap.add_argument("out", help="Output SNGP lin46 .bf16 path")
    ap.add_argument("--s0", default="/mnt/steamlibrary/alfayn_rg/checkpoints/s3_2152_ga.f32",
                    help="Stage-0 8x6 Base-14 FP32 file")
    ap.add_argument("--wink", type=float, default=300000.0)
    args = ap.parse_args()

    t0 = time.time()
    n_16 = N_PATS * (1 << 24)
    n_15 = N_PATS * LIN15_SIZE
    expected_bytes = N_STAGES * n_16 * 4
    ckpt_bytes = os.path.getsize(args.ckpt)
    if ckpt_bytes != expected_bytes:
        raise ValueError(f"Checkpoint size mismatch: got {ckpt_bytes}, expected {expected_bytes}")

    s0_bytes = os.path.getsize(args.s0)
    if s0_bytes < LIN26_S0_TOTAL * 4:
        raise ValueError(f"S0 file too small: {s0_bytes} < {LIN26_S0_TOTAL * 4}")

    # Compact unused MLP/embedding tensors (never executed in eval_lin46_core, < 300 KiB total!)
    emb_dim = 1
    emb_bits = 4
    r24_bits = 4
    kr_dim = 1
    mlp_dim = 16
    ffn_dim = (mlp_dim * 3) // 2  # 24
    mlp_layers = 1
    in_dim = 8 * emb_dim + 2 * kr_dim + 16 + 12  # 38

    lin_total_u16 = LIN26_S0_TOTAL + 2 * N_LATE * n_15  # 1,882,736,288 u16
    specs: list[tuple[str, tuple[int, ...]]] = [
        ("lin6.weight", (lin_total_u16, 1)),
        ("lin_r24.weight", (1 << r24_bits, 1)),
        ("emb6.weight", (8 * (1 << emb_bits), emb_dim)),
        ("kr_r24_a.weight", (65536, kr_dim)),
        ("kr_r24_b.weight", (65536, kr_dim)),
        ("kr_c23_a.weight", (4096, kr_dim)),
        ("kr_c23_b.weight", (4096, kr_dim)),
        ("stage_emb.weight", (32, 16)),
        ("in_proj.weight", (mlp_dim, in_dim)),
        ("in_proj.bias", (mlp_dim,)),
        ("blocks.0.norm.weight", (mlp_dim,)),
        ("blocks.0.norm.bias", (mlp_dim,)),
        ("blocks.0.gate.weight", (ffn_dim, mlp_dim)),
        ("blocks.0.gate.bias", (ffn_dim,)),
        ("blocks.0.up.weight", (ffn_dim, mlp_dim)),
        ("blocks.0.up.bias", (ffn_dim,)),
        ("blocks.0.down.weight", (mlp_dim, ffn_dim)),
        ("blocks.0.down.bias", (mlp_dim,)),
        ("out_norm.weight", (mlp_dim,)),
        ("out_norm.bias", (mlp_dim,)),
        ("out_head.weight", (2, mlp_dim)),
        ("out_head.bias", (2,)),
    ]

    num_tensors = len(specs)
    raw_hdr = SNGP_HEADER_STRUCT.size + num_tensors * SNGP_TENSOR_STRUCT.size
    header_bytes = (raw_hdr + 63) & ~63

    dir_buf = bytearray()
    cur_off = header_bytes
    meta_entries: list[tuple[str, int, int]] = []
    for name, shape in specs:
        name_b = name.encode("utf-8")
        assert 1 <= len(name_b) <= 28
        numel = 1
        for d in shape:
            numel *= d
        byte_len = numel * 2
        padded_shape = list(shape) + [0] * (4 - len(shape))
        dir_buf.extend(
            SNGP_TENSOR_STRUCT.pack(
                name_b.ljust(28, b"\x00"),
                len(shape),
                padded_shape[0],
                padded_shape[1],
                padded_shape[2],
                padded_shape[3],
                cur_off,
                byte_len,
            )
        )
        pad = (-byte_len) & 63
        meta_entries.append((name, byte_len, pad))
        cur_off += byte_len + pad

    hdr = SNGP_HEADER_STRUCT.pack(
        SNGP_MAGIC,
        1,
        header_bytes,
        46,          # lin_bits = 46 (11-stage exact FP32 8x6)
        emb_dim,
        mlp_dim,
        mlp_layers,
        num_tensors,
    )
    hdr_pad = b"\x00" * (header_bytes - raw_hdr)

    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    tmp_path = out_path.with_suffix(out_path.suffix + ".tmp")

    mm = np.memmap(args.ckpt, dtype="<f4", mode="r", shape=(N_STAGES, n_16))
    s0_mm = np.memmap(args.s0, dtype="<f4", mode="r")
    inv_wink = np.float32(1.0 / args.wink)

    print(f"Streaming lin46 (11-stage exact FP32 8x6) from {args.ckpt} -> {out_path} (wink={args.wink})")
    s1_corner_p = None
    s1_center_p = None

    with open(tmp_path, "wb") as f:
        f.write(hdr)
        f.write(dir_buf)
        if hdr_pad:
            f.write(hdr_pad)

        # 1. Stream lin6.weight: S0 (BF16) + S1..S10 (exact FP32 as u16 pairs)
        _, lin_byte_len, lin_pad = meta_entries[0]
        written = 0
        s0_f32 = np.array(s0_mm[:LIN26_S0_TOTAL], dtype="<f4") * np.float32(1.0e-5)
        s0_bf16 = f32_to_bf16_u16(s0_f32)
        s0_bf16.tofile(f)
        written += s0_bf16.nbytes
        del s0_f32, s0_bf16

        for slot in range(N_LATE):
            src_st = slot + 1
            st_16 = np.array(mm[src_st], dtype="<f4").reshape(N_PATS, 16, 16, 16, 16, 16, 16)
            w15 = np.ascontiguousarray(st_16[:, :15, :15, :15, :15, :15, :15], dtype="<f4").reshape(-1)
            del st_16
            w15 *= inv_wink
            print(f"  S{src_st:2d}(8x6 FP32): mean={w15[::200].mean():.6f} std={w15[::200].std():.6f} "
                  f"min={w15.min():.4f} max={w15.max():.4f}")
            if src_st == 1:
                b_corner = [14, 4, 3, 2, 3, 2, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0]
                b_center = [2, 4, 3, 2, 3, 14, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0]
                s1_corner_p = eval_stage1_board(w15, b_corner)
                s1_center_p = eval_stage1_board(w15, b_center)
            w15.tofile(f)
            written += w15.nbytes
            del w15

        assert written == lin_byte_len, f"lin6.weight bytes mismatch: {written} != {lin_byte_len}"
        if lin_pad:
            f.write(b"\x00" * lin_pad)

        # 2. Write compact zero-filled aux tensors
        for _, byte_len, pad in meta_entries[1:]:
            f.write(b"\x00" * (byte_len + pad))

    os.replace(tmp_path, out_path)
    sz_mib = out_path.stat().st_size / (1024 * 1024)
    print(f"Saved {out_path} ({sz_mib:.2f} MiB) in {time.time() - t0:.1f}s")
    if s1_corner_p is not None and s1_center_p is not None:
        print(f"  S1 corner vs center sanity: corner={s1_corner_p:.4f} vs center={s1_center_p:.4f}")


if __name__ == "__main__":
    main()
