"""Alfayn-Omega SymNGP-v2: Zero-Collision Base-15 8x6 + Kronecker 2x4/2x3 + 4-Layer SwiGLU Residual Net.

Outputs `(log_survival, aux_score)`:
  - `log_survival` in `[-30.0, 0.0]` via exact `log_sigmoid` (additive hazard alignment)
  - `aux_score` (auxiliary expected remaining score in scaled units)

Zero-Collision Base-15 `lin6` (`8 * 15^6 = 91,125,000` BF16 = 173.81 MiB):
  - Every 6-tuple `(e0..e5)` with `e_j in 0..14` (`0..16384`) maps bijectively via base-15
    (`e0 + 15*e1 + 225*e2 + 3375*e3 + 50625*e4 + 759375*e5`) -> 100% ZERO hash collisions!
  - `e == 15` (`32768`) clamps to 14 inside `lin6`, while `emb6`, `kr_r24`, `kr_c23`, `stage_emb`,
    and global features observe exact `e == 15` (`log_survival -> 0.0`).
  - Total SNGP `.bf16` footprint: ~188.1 MiB (strictly within `[16 MiB, 256 MiB]`!).

Binary container (`SNGP` `.bf16`, IC-6):
  - 32B header `<4sIIIIIII` (`b"SNGP"`, version=1, header_bytes, lin_bits, emb_dim, mlp_dim, mlp_layers, num_tensors)
  - `num_tensors * 64B` directory `<28sI4IQQ` (name[28], ndim, s0..s3, byte_offset, byte_len)
  - 64B-aligned raw IEEE-754 bfloat16 payloads.
  - Every tensor key matches `state_dict()` keys 1-to-1 (all <= 20 ASCII bytes).
"""

from __future__ import annotations

import struct
from pathlib import Path
from typing import Union

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

SNGP_MAGIC = b"SNGP"
SNGP_HEADER_STRUCT = struct.Struct("<4sIIIIIII")   # 32 bytes
SNGP_TENSOR_STRUCT = struct.Struct("<28sI4IQQ")    # 64 bytes

# Exact / multi-stage 6-tuple table sizes:
#   lin_bits == 23: 1-stage Base-15 (8 * 15^6 = 91,125,000 -> 173.81 MiB BF16)
#   lin_bits == 24: 2-stage exact Base-13 (max_e < 13: 8 * 13^6 = 38,614,472)
#                   + Base-15 (max_e >= 13: 8 * 15^6 = 91,125,000) -> 247.46 MiB BF16!
#   lin_bits == 25: 11-stage L2-resident HASHBITS=20 (11 * 8 * 2^20 = 92,274,688 -> 176.00 MiB BF16!)
#                   matching train_gpu STAGES=11, SUMSPLIT=24576..32512, TIGHT=3, TMAP=1..10,4..7
#   lin_bits == 26: Hybrid Zero-Collision Base-14 Stage 0 (max_e < 14: 8 * 14^6 = 60,236,288 -> 114.89 MiB)
#                   + 8-Stage L2-Resident HASHBITS=20 Late (max_e >= 14: 8 * 8 * 2^20 = 67,108,864 -> 128.00 MiB)
#                   Total lin6 = 127,345,152 BF16 = 242.89 MiB (+ 9.3 MiB default-emb MLP = 252.2 MiB <= 256 MiB!)
LIN13_SIZE = 13 ** 6  # 4_826_809
LIN14_SIZE = 14 ** 6  # 7_529_536
LIN15_SIZE = 15 ** 6  # 11_390_625
LIN24_S0_TOTAL = 8 * LIN13_SIZE  # 38_614_472
LIN24_TOTAL = 8 * (LIN13_SIZE + LIN15_SIZE)  # 129_739_472
LIN25_STAGE_SIZE = 1 << 20  # 1_048_576
LIN25_STAGES = 11
LIN25_TOTAL = LIN25_STAGES * 8 * LIN25_STAGE_SIZE  # 92_274_688
LIN25_TMAP = (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 4, 5, 6, 7)
LIN25_HASH_MUL = 2654435761
LIN26_S0_TOTAL = 8 * LIN14_SIZE  # 60_236_288
LIN26_LATE_STAGES = 8
LIN26_TOTAL = LIN26_S0_TOTAL + LIN26_LATE_STAGES * 8 * LIN25_STAGE_SIZE  # 127_345_152
LIN26_TMAP = (1, 2, 3, 4, 5, 6, 7, 7, 8, 4, 5, 6)
# lin_bits == 28 (Z6): 100% Zero-Collision 4x6 Base-14 Stage 0 (max_e < 14: 4*14^6 = 57.45 MiB)
#                      + 8x6 Base-15 Stage 1 (max_e >= 14: 8*15^6 = 173.81 MiB) + exact FP32 Phi(b)*1e-5!
#                      Total lin6 = 121,243,144 BF16 = 231.25 MiB (+ full default MLP = 245.8 MiB <= 256 MiB!)
LIN28_S0_TOTAL = 4 * LIN14_SIZE  # 30_118_144
LIN28_TOTAL = LIN28_S0_TOTAL + 8 * LIN15_SIZE  # 121_243_144
# lin_bits == 29: 100% Zero-Collision 4x6 3-Stage (SUMSPLIT=28672) + exact FP32 Phi(b)*2e-5!
#   Stage 0 (max_e < 14):                4 * 14^6 = 30,118,144 (57.45 MiB)
#   Stage 1 (max_e > 14 or sum < 28672): 4 * 15^6 = 45,562,500 (86.90 MiB)
#   Stage 2 (max_e == 14 & sum >= 28672):4 * 15^6 = 45,562,500 (86.90 MiB)
#   Total lin6 = 121,243,144 BF16 = 231.25 MiB (+ full default MLP = 246.3 MiB <= 256 MiB!)
LIN29_S1_OFF = 4 * LIN14_SIZE                       # 30_118_144
LIN29_S2_OFF = LIN29_S1_OFF + 4 * LIN15_SIZE        # 75_680_644
LIN29_TOTAL  = LIN29_S2_OFF + 4 * LIN15_SIZE        # 121_243_144
# lin_bits == 33: Frequency-balanced 8x6 HASHBITS=22 Stage 0 (max_e < 14: 8*2^22 = 64.00 MiB)
#               + Zero-Collision 8x6 Base-15 Stage 1 (max_e >= 14: 8*15^6 = 173.81 MiB)
#               + Exact FP32 Phi(b)*1e-5 + C^1 VHT2-aligned 33-knot calibration (ceiling 0.860 < VHT2 0.870..0.881!)
#               Total lin6 = 124,679,432 BF16 = 237.81 MiB (+ compact MLP = 242.65 MiB <= 256 MiB!)
LIN33_S0_SIZE  = 1 << 22                            # 4_194_304
LIN33_S1_OFF   = 8 * LIN33_S0_SIZE                  # 33_554_432
LIN33_TOTAL    = LIN33_S1_OFF + 8 * LIN15_SIZE      # 124_679_432
# lin_bits == 35 (VAR2 Zero-Collision Exact Split, 129,739,472 BF16 = 247.46 MiB <= 256 MiB):
#   Region 0 [0, 60,236,288):           8 * 14^6 exact S0 (max_e < 14 AND S1 tuples with max == 13)
#   Region 1 [60,236,288, 129,739,472): 8 * (13^6 + (15^6 - 14^6)) exact S1_no13 + exact S1_has14!
LIN35_S1_OFF   = 8 * LIN14_SIZE                     # 60_236_288
LIN35_N14_15   = LIN15_SIZE - LIN14_SIZE            # 3_861_089
LIN35_S1_PAT   = LIN13_SIZE + LIN35_N14_15          # 8_687_898
LIN35_TOTAL    = LIN35_S1_OFF + 8 * LIN35_S1_PAT    # 129_739_472 (== LIN24_TOTAL = 247.46 MiB!)
LIN35_HAS14_OFF = (0, 759375, 1468125, 2129625, 2747025, 3323265)
LIN35_POW15_REV = (759375, 50625, 3375, 225, 15, 1)
# lin_bits == 36 (VAR2-S1-EXACT + S0_has13_H18, 131,836,624 BF16 = 251.46 MiB <= 256 MiB):
#   Region 0 [0, 38,614,472):           8 * 13^6 exact S0_no13 (max_e < 14 && mx <= 12)
#   Region 1 [38,614,472, 40,711,624):  8 * 2^18 hashed S0_has13 (max_e == 13 && mx == 13)
#   Region 2 [40,711,624, 131,836,624): 8 * 15^6 100% EXACT S1 (max_e >= 14)
LIN36_H13_SIZE = 1 << 18                            # 262_144
LIN36_H13_OFF  = 8 * LIN13_SIZE                     # 38_614_472
LIN36_S1_OFF   = LIN36_H13_OFF + 8 * LIN36_H13_SIZE # 40_711_624
LIN36_TOTAL    = LIN36_S1_OFF + 8 * LIN15_SIZE      # 131_836_624
BASE13_POW = (1, 13, 169, 2197, 28561, 371293)
BASE14_POW = (1, 14, 196, 2744, 38416, 537824)
BASE15_POW = (1, 15, 225, 3375, 50625, 759375)

# Classic 4x6 TDL2048 patterns (matches train_gpu G2048_NET=4x6 bit-for-bit!)
TUPLE_4X6 = (
    (0, 1, 2, 3, 4, 5),
    (4, 5, 6, 7, 8, 9),
    (0, 1, 2, 4, 5, 6),
    (4, 5, 6, 8, 9, 10),
)

# Classic 8x6 TDL2048 patterns covering all corners, edges, rows, cols, and 2x3/2x4 local geometry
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

TUPLE_16X6 = TUPLE_6 + (
    (0, 1, 2, 3, 4, 7),
    (0, 1, 2, 3, 5, 6),
    (0, 1, 2, 4, 5, 8),
    (4, 5, 6, 7, 9, 10),
    (0, 1, 2, 5, 6, 9),
    (0, 1, 2, 4, 8, 9),
    (0, 1, 5, 6, 9, 10),
    (1, 2, 5, 6, 9, 10),
)

TUPLE_REL8 = (
    (0, 1, 2, 3, 4, 5, 6, 7),
    (0, 1, 2, 3, 4, 5, 6, 7),
    (4, 5, 6, 7, 8, 9, 10, 11),
    (0, 1, 2, 3, 4, 5, 8, 9),
)
TUPLE_REL8_SHIFTS = (0, 3, 3, 0)
LIN49_R8_OFF = LIN26_S0_TOTAL + 2 * 10 * 16 * LIN15_SIZE  # 3,705,236,288

# 31-bit odd primes (< 2^31) so (key * prime) NEVER overflows signed int64 in PyTorch -> bit-identical to CUDA u64!
PRIMES_8 = (
    1654435761,
    1246822519,
    1166489917,
    668265263,
    374761393,
    1597334677,
    1971215073,
    982451653,
)
PRIME_R24 = 1794246731


def _d4_cell_perms() -> list[list[int]]:
    """Precompute all 8 D4 cell permutations matching src/blkt.rs::fsym."""
    perms: list[list[int]] = []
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


def _build_all64_indices() -> list[list[int]]:
    perms = _d4_cell_perms()
    out: list[list[int]] = []
    for p in perms:
        for pat in TUPLE_6:
            out.append([p[c] for c in pat])
    return out


def _build_all32_4x6_indices() -> list[list[int]]:
    perms = _d4_cell_perms()
    out: list[list[int]] = []
    for p in perms:
        for pat in TUPLE_4X6:
            out.append([p[c] for c in pat])
    return out


class SwiGLUBlock(nn.Module):
    """Pre-LayerNorm SwiGLU residual block with compact state_dict names (<= 20 chars)."""

    def __init__(self, dim: int, ffn_dim: int) -> None:
        super().__init__()
        self.norm = nn.LayerNorm(dim)
        self.gate = nn.Linear(dim, ffn_dim)
        self.up = nn.Linear(dim, ffn_dim)
        self.down = nn.Linear(ffn_dim, dim)
        nn.init.normal_(self.down.weight, std=0.02)
        nn.init.zeros_(self.down.bias)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        h = self.norm(x)
        return x + self.down(F.silu(self.gate(h)) * self.up(h))


class SymNGPv2(nn.Module):
    """Full D4-Invariant SymNGP-v2 (~188.1 MiB BF16, zero-collision 8x15^6) outputting `(log_survival, aux_score)`."""

    def __init__(
        self,
        lin_bits: int = 23,
        emb_dim: int = 8,
        mlp_dim: int = 256,
        mlp_layers: int = 4,
        emb_bits: int | None = None,
        r24_bits: int | None = None,
        kr_dim: int | None = None,
    ) -> None:
        super().__init__()
        self.lin_bits = int(lin_bits)
        self.emb_dim = int(emb_dim)
        self.mlp_dim = int(mlp_dim)
        self.mlp_layers = int(mlp_layers)
        # lin_bits == 24 uses 247.46 MiB for zero-collision 2-stage lin6 (8*13^6 + 8*15^6);
        # compact default aux dims keep total SNGP .bf16 strictly <= 256 MiB even when
        # constructed with only (lin_bits, emb_dim, mlp_dim, mlp_layers).
        if emb_bits is None:
            emb_bits = 12 if self.lin_bits in (36, 38) else (14 if self.lin_bits in (24, 27, 32, 33, 34, 35, 39, 40) else 16)
        if r24_bits is None:
            r24_bits = 15 if self.lin_bits in (36, 38) else (16 if self.lin_bits in (24, 27, 32, 33, 34, 35, 39, 40) else 18)
        if kr_dim is None:
            kr_dim = 4 if self.lin_bits in (36, 38) else (8 if self.lin_bits in (24, 27, 32, 33, 34, 35, 39, 40) else 16)
        self.emb_bits = int(emb_bits)
        self.r24_bits = int(r24_bits)
        self.kr_dim = int(kr_dim)
        self.ffn_dim = (mlp_dim * 3) // 2

        # Exact / multi-stage lin6 modes:
        #   lin_bits == 35: VAR2 Zero-Collision Exact Split (8*14^6 S0 + 8*(13^6 + (15^6-14^6)) S1 = 247.46 MiB)
        #   lin_bits == 33: 8x6 H22 S0 (64M) + 8x6 Base-15 S1 (173.8M) + Sparse hi+lo BF16 (8M) + 33-knot cal prob_to_log_s
        #   lin_bits == 32: 2-stage exact Base-13 (max_e < 13) + Base-15 (max_e >= 13) + exact FP32 Phi(b)*1e-5
        #                   + exact 33-knot sum-calibrated linear prob_to_log_s (zero drift, zero sigmoid distortion!)
        #   lin_bits == 31: Z6 100% Zero-Collision 4x6 Base-14 S0 + 8x6 Base-15 S1 pure linear P(32768) (NO Phi, exact prob_to_log_s!)
        #   lin_bits == 30: 100% Zero-Collision 4x6 3-Stage (SUMSPLIT=28672) pure linear P(32768) (NO Phi, exact prob_to_log_s!)
        #   lin_bits == 29: 100% Zero-Collision 4x6 3-Stage (SUMSPLIT=28672) + exact FP32 Phi(b)*2e-5!
        #   lin_bits == 28: Z6 100% Zero-Collision 4x6 Base-14 Stage 0 (max_e < 14) + 8x6 Base-15 Stage 1 (max_e >= 14) + exact FP32 Phi(b)*1e-5!
        #   lin_bits == 27: 2-stage exact Base-13 (max_e < 13) + Base-15 (max_e >= 13) + exact FP32 Phi(b)*1e-5!
        #   lin_bits == 26: Hybrid Zero-Collision Base-14 Stage 0 (8*14^6) + 8-stage HASHBITS=20 Late (8*8*2^20)
        #   lin_bits == 25: 11-stage L2-resident HASHBITS=20 (11 * 8 * 2^20 = 92.27M BF16 = 176.0 MiB)
        #   lin_bits == 24: 2-stage (max_e < 13: 8*13^6, max_e >= 13: 8*15^6)
        #   lin_bits == 23: 1-stage (8*15^6)
        #   lin_bits <= 22: hashed fallback (8 * 2^lin_bits)
        self.use_11s_16x6_4x8r_49 = (self.lin_bits == 49)
        self.use_11s_16x6_48 = (self.lin_bits == 48)
        self.use_11s_16x6_47 = (self.lin_bits == 47)
        self.use_11s_tight_46 = (self.lin_bits == 46)
        self.use_7s_tight_45 = (self.lin_bits == 45)
        self.use_6s_fp32_44 = (self.lin_bits == 44)
        self.use_6s_exact_43 = (self.lin_bits == 43)
        self.use_7s_h21_42 = (self.lin_bits == 42)
        self.use_3s_exact_41 = (self.lin_bits == 41)
        self.use_s3_38 = (self.lin_bits == 38)
        self.use_s3_37 = (self.lin_bits == 37)
        self.use_var2_36 = (self.lin_bits == 36)
        self.use_var2_35 = (self.lin_bits == 35)
        self.use_cal33_hilo = (self.lin_bits == 33)
        self.use_4x6_s3 = (self.lin_bits in (29, 30))
        self.use_z6_s14 = (self.lin_bits in (28, 31))
        self.use_prob_linear = (self.lin_bits in (30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49))
        self.use_sum_cal_lin = (self.lin_bits == 32)
        self.use_hybrid_b14_8s = (self.lin_bits in (26, 39, 40))
        self.use_11stage_h20 = (self.lin_bits == 25)
        self.use_exact_2stage = (self.lin_bits in (24, 27, 32, 34))
        self.use_exact_2stage_phi = (self.lin_bits in (27, 32))
        self.use_exact_base15 = (self.lin_bits == 23)
        if self.use_11s_16x6_4x8r_49:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN49_R8_OFF + 10 * 4 * (1 << 24)  # 60.24M BF16 S0 + 10*16x6 FP32 + 10*4x8r BF16 = 8.15 GiB!
        elif self.use_11s_16x6_48:
            self.lin_size = LIN15_SIZE
            self.lin_total = 2 * 16 * LIN14_SIZE + 2 * 10 * 16 * LIN15_SIZE  # 16x6 FP32 S0 (459.6 MiB) + 10 * 16x6 FP32 Late = 7.24 GiB, ZERO cliff!
        elif self.use_11s_16x6_47:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN26_S0_TOTAL + 2 * 10 * 16 * LIN15_SIZE  # 60.24M BF16 S0 + 10 * 182.25M FP32 (16x6, TIGHT=3) = 6.90 GiB!
        elif self.use_11s_tight_46:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN26_S0_TOTAL + 2 * 10 * 8 * LIN15_SIZE  # 60.24M BF16 S0 + 10 * 91.125M FP32 (8x6, TIGHT=3) = 3.51 GiB!
        elif self.use_7s_tight_45:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN26_S0_TOTAL + 2 * 6 * 8 * LIN15_SIZE  # 60.24M BF16 S0 + 6 * 91.125M FP32 (TIGHT=3, TMAP=1..6) = 2.15 GiB!
        elif self.use_6s_fp32_44:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN26_S0_TOTAL + 2 * 5 * 8 * LIN15_SIZE  # 60.24M BF16 S0 + 5 * 91.125M IEEE-754 FP32 (as u16 pairs) = 1.85 GiB, ZERO quantization!
        elif self.use_6s_exact_43:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN26_S0_TOTAL + 5 * 8 * LIN15_SIZE  # 60.24M (Exact B14 S0) + 5 * 91.125M (Exact B15 S1..S5) = 515.86M BF16 (983.9 MiB, ZERO collisions!)
        elif self.use_7s_h21_42:
            self.lin_size = 1 << 21
            self.lin_total = LIN26_S0_TOTAL + 4 * 8 * (1 << 21)  # 60,236,288 (Exact B14 S0) + 67,108,864 (4x H21 Late) = 242.89 MiB (+ 4.41 MiB MLP = 247.30 MiB <= 256 MiB!)
        elif self.use_3s_exact_41:
            self.lin_size = LIN15_SIZE
            self.lin_total = 121_243_176  # 30,118,144 (S0:B14) + 45,562,500 (S1:B15) + 45,562,500 (S2:B15) + 32 meta
        elif self.use_s3_38:
            self.lin_size = LIN15_SIZE
            self.lin_total = 133_033_548
        elif self.use_s3_37:
            self.lin_size = LIN33_S0_SIZE
            self.lin_total = 3 * 8 * LIN33_S0_SIZE
        elif self.use_var2_36:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN36_TOTAL
        elif self.use_var2_35:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN35_TOTAL
        elif self.use_cal33_hilo:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN33_TOTAL
        elif self.use_4x6_s3:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN29_TOTAL
        elif self.use_z6_s14:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN28_TOTAL
        elif self.use_hybrid_b14_8s:
            self.lin_size = LIN25_STAGE_SIZE
            self.lin_total = LIN26_TOTAL
        elif self.use_11stage_h20:
            self.lin_size = LIN25_STAGE_SIZE
            self.lin_total = LIN25_TOTAL
        elif self.use_exact_2stage:
            self.lin_size = LIN15_SIZE
            self.lin_total = LIN24_TOTAL
        elif self.use_exact_base15:
            self.lin_size = LIN15_SIZE
            self.lin_total = 8 * LIN15_SIZE
        else:
            self.lin_size = 1 << self.lin_bits
            self.lin_total = 8 * self.lin_size
        self.lin_mask = self.lin_size - 1
        self.emb_size = 1 << self.emb_bits
        self.emb_mask = self.emb_size - 1
        self.r24_size = 1 << self.r24_bits
        self.r24_mask = self.r24_size - 1

        perms = _d4_cell_perms()
        self.register_buffer("d4_perms", torch.tensor(perms, dtype=torch.int64), persistent=False)  # (8, 16)
        self.register_buffer("idx64", torch.tensor(_build_all64_indices(), dtype=torch.int64), persistent=False)  # (64, 6)
        self.register_buffer("idx128_16x6", torch.tensor([[perms[s][c] for c in pat] for s in range(8) for pat in TUPLE_16X6], dtype=torch.int64), persistent=False)  # (128, 6)
        self.register_buffer("idx32_rel8", torch.tensor([[perms[s][c] for c in pat] for pat in TUPLE_REL8 for s in range(8)], dtype=torch.int64), persistent=False)  # (32, 8)
        self.register_buffer("sh8_3b", torch.tensor([0, 3, 6, 9, 12, 15, 18, 21], dtype=torch.int64), persistent=False)
        self.register_buffer("idx32_4x6", torch.tensor(_build_all32_4x6_indices(), dtype=torch.int64), persistent=False)  # (32, 6)
        self.register_buffer("sh6", torch.tensor([0, 4, 8, 12, 16, 20], dtype=torch.int64), persistent=False)
        self.register_buffer("pow13", torch.tensor(BASE13_POW, dtype=torch.int64), persistent=False)
        self.register_buffer("pow14", torch.tensor(BASE14_POW, dtype=torch.int64), persistent=False)
        self.register_buffer("pow15", torch.tensor(BASE15_POW, dtype=torch.int64), persistent=False)
        self.register_buffer("sh4", torch.tensor([0, 4, 8, 12], dtype=torch.int64), persistent=False)
        self.register_buffer("sh3", torch.tensor([0, 4, 8], dtype=torch.int64), persistent=False)

        pat_ids = [p for _ in range(8) for p in range(8)]
        pat_ids4 = [p for _ in range(8) for p in range(4)]
        self.register_buffer("primes64", torch.tensor([PRIMES_8[p] for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin64", torch.tensor([p * self.lin_size for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin13_64", torch.tensor([p * LIN13_SIZE for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin14_64", torch.tensor([p * LIN14_SIZE for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin15_s1_64", torch.tensor([LIN24_S0_TOTAL + p * LIN15_SIZE for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin28_s0_32", torch.tensor([p * LIN14_SIZE for p in pat_ids4], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin28_s1_64", torch.tensor([LIN28_S0_TOTAL + p * LIN15_SIZE for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin29_s1_32", torch.tensor([LIN29_S1_OFF + p * LIN15_SIZE for p in pat_ids4], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin29_s2_32", torch.tensor([LIN29_S2_OFF + p * LIN15_SIZE for p in pat_ids4], dtype=torch.int64), persistent=False)
        self.register_buffer("off_lin25_64", torch.tensor([p * LIN25_STAGE_SIZE for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer("tmap11", torch.tensor(LIN25_TMAP, dtype=torch.int64), persistent=False)
        self.register_buffer("tmap8", torch.tensor(LIN26_TMAP, dtype=torch.int64), persistent=False)
        self.register_buffer("off_emb64", torch.tensor([p * self.emb_size for p in pat_ids], dtype=torch.int64), persistent=False)
        self.register_buffer(
            "tile_vals",
            torch.tensor([0.0] + [float(1 << i) for i in range(1, 16)], dtype=torch.float32),
            persistent=False,
        )
        self.register_buffer(
            "phi_vals",
            torch.tensor([0.0, 0.0] + [float((i - 1) * (1 << i)) for i in range(2, 16)], dtype=torch.float32),
            persistent=False,
        )
        self.register_buffer(
            "cal32_w",
            torch.tensor(
                [
                    3.790, 3.816, 3.845, 3.880, 3.916, 3.949, 3.982, 4.020,
                    4.072, 4.119, 4.153, 4.192, 4.236, 4.277, 4.320, 4.391,
                    4.700, 4.942, 4.961, 4.985, 5.024, 5.059, 5.088, 5.134,
                    5.204, 5.256, 5.281, 5.321, 5.387, 5.463, 5.580, 5.755, 6.260,
                ],
                dtype=torch.float32,
            ),
            persistent=False,
        )
        self.register_buffer(
            "cal32_d",
            torch.tensor(
                [
                    4.30, 4.25, 4.17, 4.09, 3.99, 3.89, 3.81, 3.73,
                    3.60, 3.48, 3.40, 3.32, 3.24, 3.14, 3.07, 3.03,
                    3.10, 3.12, 3.03, 2.94, 2.84, 2.74, 2.65, 2.58,
                    2.48, 2.36, 2.27, 2.19, 2.12, 2.06, 2.07, 2.15, 2.55,
                ],
                dtype=torch.float32,
            ),
            persistent=False,
        )
        self.register_buffer(
            "cal33_w",
            torch.tensor(
                [
                    # Exact Q90(V+Phi) * 1e-5 - 3.20 (since mode=5000 -> 64*5000*1e-5 = 3.20 subtracted from W!)
                    0.6267, 0.6411, 0.6761, 0.7085, 0.7467, 0.7748, 0.8117, 0.8509,
                    0.9058, 0.9391, 0.9767, 1.0144, 1.0609, 1.0965, 1.1503, 1.2065,
                    1.0130, 0.6126, 0.2804, 0.3607, 1.2103, 1.2406, 1.2768, 1.3039,
                    1.4445, 1.4738, 1.5094, 1.5347, 1.6608, 1.6968, 1.8642, 2.0839, 2.7796,
                ],
                dtype=torch.float32,
            ),
            persistent=False,
        )
        self.register_buffer(
            "cal33_d",
            torch.tensor(
                [
                    4.6807, 4.6254, 4.5552, 4.4569, 4.2846, 4.2367, 4.1685, 4.0784,
                    4.0326, 3.7849, 3.7176, 3.6256, 3.5695, 3.4249, 3.3778, 3.3088,
                    2.4798, 1.9296, 1.4211, 1.4065, 2.2895, 2.1420, 2.0748, 1.9725,
                    2.0303, 1.7835, 1.7157, 1.6112, 1.6517, 1.5111, 1.6014, 1.7305, 2.4602,
                ],
                dtype=torch.float32,
            ),
            persistent=False,
        )
        self.register_buffer(
            "off_lin33_s0_64",
            torch.tensor([p * LIN33_S0_SIZE for _ in range(8) for p in range(8)], dtype=torch.int64),
            persistent=False,
        )
        self.register_buffer(
            "off_lin33_s1_64",
            torch.tensor([p * LIN15_SIZE for _ in range(8) for p in range(8)], dtype=torch.int64),
            persistent=False,
        )
        self.register_buffer(
            "off_lin35_s1_64",
            torch.tensor([LIN35_S1_OFF + p * LIN35_S1_PAT for _ in range(8) for p in range(8)], dtype=torch.int64),
            persistent=False,
        )
        self.register_buffer(
            "off_lin36_h13_64",
            torch.tensor([LIN36_H13_OFF + p * LIN36_H13_SIZE for _ in range(8) for p in range(8)], dtype=torch.int64),
            persistent=False,
        )
        self.register_buffer(
            "off_lin36_s1_64",
            torch.tensor([LIN36_S1_OFF + p * LIN15_SIZE for _ in range(8) for p in range(8)], dtype=torch.int64),
            persistent=False,
        )

        # 1. 8 D4-symmetric 6-tuple additive linear table
        self.lin6 = nn.Embedding(self.lin_total, 1)
        # 2. Hashed 2x4 Row-Pair additive 8-tuple linear table (0.50 MiB BF16 at r24_bits=18)
        self.lin_r24 = nn.Embedding(self.r24_size, 1)
        # 3. 8 D4-symmetric 6-tuple nonlinear embeddings (8.00 MiB BF16 at emb_bits=16, emb_dim=8)
        self.emb6 = nn.Embedding(8 * self.emb_size, self.emb_dim)
        # 4. Exact collision-free Kronecker 2x4 Row-Pair (65536 x kr_dim x 2 = 4.00 MiB BF16)
        self.kr_r24_a = nn.Embedding(65536, self.kr_dim)
        self.kr_r24_b = nn.Embedding(65536, self.kr_dim)
        # 5. Exact collision-free Kronecker 2x3 Corner-Block (4096 x kr_dim x 2 = 0.25 MiB BF16)
        self.kr_c23_a = nn.Embedding(4096, self.kr_dim)
        self.kr_c23_b = nn.Embedding(4096, self.kr_dim)
        # 6. Learned stage embedding (32 buckets -> 16 dims)
        self.stage_emb = nn.Embedding(32, 16)

        nn.init.zeros_(self.lin6.weight)
        nn.init.zeros_(self.lin_r24.weight)
        nn.init.uniform_(self.emb6.weight, -2e-3, 2e-3)
        nn.init.uniform_(self.kr_r24_a.weight, -5e-2, 5e-2)
        nn.init.uniform_(self.kr_r24_b.weight, -5e-2, 5e-2)
        nn.init.uniform_(self.kr_c23_a.weight, -5e-2, 5e-2)
        nn.init.uniform_(self.kr_c23_b.weight, -5e-2, 5e-2)
        nn.init.uniform_(self.stage_emb.weight, -2e-2, 2e-2)

        # Global D4-invariant scalar features (12 dims)
        in_dim = 8 * self.emb_dim + self.kr_dim + self.kr_dim + 16 + 12
        self.in_proj = nn.Linear(in_dim, self.mlp_dim)
        self.blocks = nn.ModuleList([SwiGLUBlock(self.mlp_dim, self.ffn_dim) for _ in range(self.mlp_layers)])
        self.out_norm = nn.LayerNorm(self.mlp_dim)
        self.out_head = nn.Linear(self.mlp_dim, 2)
        nn.init.normal_(self.out_head.weight, std=0.02)
        with torch.no_grad():
            self.out_head.bias[0] = 2.0
            self.out_head.bias[1] = 35.0

    def _compute_features(self, flat: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        B = flat.shape[0]
        grid = flat.view(B, 4, 4)

        # Stage bucket: 8 tile-sum bands x 4 empty bands = 32 buckets (100% D4-invariant)
        tsum_raw = self.tile_vals[flat].sum(dim=-1)  # (B,)
        empty_cnt = (flat == 0).sum(dim=-1)          # (B,)
        sum_band = (
            (tsum_raw >= 2048).to(torch.int64)
            + (tsum_raw >= 8192).to(torch.int64)
            + (tsum_raw >= 16384).to(torch.int64)
            + (tsum_raw >= 24576).to(torch.int64)
            + (tsum_raw >= 28672).to(torch.int64)
            + (tsum_raw >= 30720).to(torch.int64)
            + (tsum_raw >= 31744).to(torch.int64)
        )  # 0..7
        emp_band = (
            (empty_cnt <= 4).to(torch.int64)
            + (empty_cnt <= 2).to(torch.int64)
            + (empty_cnt <= 1).to(torch.int64)
        )  # 0..3
        stage_b = (sum_band * 4 + emp_band).clamp(0, 31)

        # 1. All 64 (8 D4 syms x 8 patterns) 6-tuples
        max_e_int = flat.amax(dim=-1)
        v64 = flat[:, self.idx64]  # (B, 64, 6)
        k64 = (v64 << self.sh6).sum(dim=-1)  # (B, 64), 0..2^24-1
        h64 = (k64 * self.primes64) ^ (k64 >> 11)  # strictly >= 0, identical in CUDA u64!

        if self.use_11s_16x6_48:
            v128 = flat[:, self.idx128_16x6]
            pat128 = torch.arange(16, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k14_idx = (v128.clamp(max=13) * self.pow14).sum(dim=-1) + pat128 * LIN14_SIZE
            k15_idx = (v128.clamp(max=14) * self.pow15).sum(dim=-1) + pat128 * LIN15_SIZE
            tsum_i = tsum_raw.to(torch.int64)
            emp_i = (flat == 0).sum(dim=-1).to(torch.int64)
            k_sum = (tsum_i >= 24576).to(torch.int64) + (tsum_i >= 28672).to(torch.int64) + (tsum_i >= 30720).to(torch.int64) + (tsum_i >= 31744).to(torch.int64)
            st_late = torch.where(max_e_int > 14, torch.zeros_like(max_e_int), torch.where(emp_i <= 3, k_sum + 5, k_sum))
            raw_u16 = self.lin6.weight.detach().to(torch.bfloat16).view(torch.int16).squeeze(-1)
            s0_u16 = 2 * 16 * LIN14_SIZE
            fp32_s0 = raw_u16[:s0_u16].contiguous().view(torch.float32)
            fp32_late = raw_u16[s0_u16:].contiguous().view(torch.float32)
            w_s0 = fp32_s0[k14_idx].sum(dim=-1)
            late_f32_idx = (st_late.unsqueeze(1) * (16 * LIN15_SIZE)) + k15_idx
            w_late = fp32_late[late_f32_idx].sum(dim=-1)
            lin6_sum = torch.where(max_e_int < 14, w_s0, w_late).clamp(min=1e-5, max=0.9999)
        elif self.use_11s_16x6_47 or self.use_11s_16x6_4x8r_49:
            # 11-stage Exact FP32 16x6 (+ optional 4x8r Zero-Collision 3-Bit Relative 8-Tuples in BF16 for lin49!)
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k14_idx = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE
            v128 = flat[:, self.idx128_16x6]
            pat128 = torch.arange(16, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k15_idx = (v128.clamp(max=14) * self.pow15).sum(dim=-1) + pat128 * LIN15_SIZE
            tsum_i = tsum_raw.to(torch.int64)
            emp_i = (flat == 0).sum(dim=-1).to(torch.int64)
            k_sum = (tsum_i >= 24576).to(torch.int64) + (tsum_i >= 28672).to(torch.int64) + (tsum_i >= 30720).to(torch.int64) + (tsum_i >= 31744).to(torch.int64)
            st_late = torch.where(max_e_int > 14, torch.zeros_like(max_e_int), torch.where(emp_i <= 3, k_sum + 5, k_sum))
            w_s0 = self.lin6(k14_idx).squeeze(-1).to(torch.bfloat16).float().sum(dim=-1)
            raw_u16 = self.lin6.weight.detach().to(torch.bfloat16).view(torch.int16).squeeze(-1)
            fp32_tbl = raw_u16[LIN26_S0_TOTAL:LIN49_R8_OFF].contiguous().view(torch.float32)
            late_f32_idx = (st_late.unsqueeze(1) * (16 * LIN15_SIZE)) + k15_idx
            w_late = fp32_tbl[late_f32_idx].sum(dim=-1)
            if self.use_11s_16x6_4x8r_49:
                mx = max_e_int.clamp(min=6, max=14)
                r8_bf16 = self.lin6.weight.detach()[LIN49_R8_OFF:, 0]
                for r in range(4):
                    ref = (mx - TUPLE_REL8_SHIFTS[r]).clamp(min=6).unsqueeze(1).unsqueeze(2)
                    vr = flat[:, self.idx32_rel8[r * 8 : (r + 1) * 8]].clamp(max=14)  # (B, 8, 8)
                    d = ref - vr
                    b3 = torch.where(vr == 0, torch.zeros_like(vr), torch.where(vr >= ref, torch.full_like(vr, 7), torch.where(d >= 6, torch.ones_like(vr), 7 - d)))
                    idx_r = (b3 << self.sh8_3b).sum(dim=-1)  # (B, 8)
                    gidx = (st_late * 4 + r).unsqueeze(1) * (1 << 24) + idx_r
                    w_late = w_late + r8_bf16[gidx].float().sum(dim=-1)
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            s0_p = ((w_s0 + phi_fp32 + 3.20) * 0.05).clamp(min=1e-5, max=0.25)
            s1_p = w_late.clamp(min=1e-5, max=0.9999)
            lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
        elif self.use_11s_tight_46:
            # 11-stage Exact FP32 8x6 with TIGHT=3 (SUMSPLIT=24576,28672,30720,31744, TMAP=1..10):
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k14_idx = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE
            k15_idx = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + pat64 * LIN15_SIZE
            tsum_i = tsum_raw.to(torch.int64)
            emp_i = (flat == 0).sum(dim=-1).to(torch.int64)
            k_sum = (tsum_i >= 24576).to(torch.int64) + (tsum_i >= 28672).to(torch.int64) + (tsum_i >= 30720).to(torch.int64) + (tsum_i >= 31744).to(torch.int64)
            st_late = torch.where(max_e_int > 14, torch.zeros_like(max_e_int), torch.where(emp_i <= 3, k_sum + 5, k_sum))
            w_s0 = self.lin6(k14_idx).squeeze(-1).to(torch.bfloat16).float().sum(dim=-1)
            raw_u16 = self.lin6.weight.detach().to(torch.bfloat16).view(torch.int16).squeeze(-1)
            fp32_tbl = raw_u16[LIN26_S0_TOTAL:].contiguous().view(torch.float32)
            late_f32_idx = (st_late.unsqueeze(1) * (8 * LIN15_SIZE)) + k15_idx
            w_late = fp32_tbl[late_f32_idx].sum(dim=-1)
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            s0_p = ((w_s0 + phi_fp32 + 3.20) * 0.05).clamp(min=1e-5, max=0.25)
            s1_p = w_late.clamp(min=1e-5, max=0.9999)
            lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
        elif self.use_7s_tight_45:
            # 7-stage Exact FP32 with TIGHT=3 (SUMSPLIT=28672,30720, TMAP=1,2,3,4,5,6):
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k14_idx = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE
            k15_idx = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + pat64 * LIN15_SIZE
            tsum_i = tsum_raw.to(torch.int64)
            emp_i = (flat == 0).sum(dim=-1).to(torch.int64)
            k_sum = (tsum_i >= 28672).to(torch.int64) + (tsum_i >= 30720).to(torch.int64)
            st_late = torch.where(max_e_int > 14, torch.zeros_like(max_e_int), torch.where(emp_i <= 3, k_sum + 3, k_sum))
            w_s0 = self.lin6(k14_idx).squeeze(-1).to(torch.bfloat16).float().sum(dim=-1)
            raw_u16 = self.lin6.weight.detach().to(torch.bfloat16).view(torch.int16).squeeze(-1)
            fp32_tbl = raw_u16[LIN26_S0_TOTAL:].contiguous().view(torch.float32)
            late_f32_idx = (st_late.unsqueeze(1) * (8 * LIN15_SIZE)) + k15_idx
            w_late = fp32_tbl[late_f32_idx].sum(dim=-1)
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            s0_p = ((w_s0 + phi_fp32 + 3.20) * 0.05).clamp(min=1e-5, max=0.25)
            s1_p = w_late.clamp(min=1e-5, max=0.9999)
            lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
        elif self.use_6s_fp32_44:
            # Unconstrained 6-stage 100% Exact 8x6 with FULL IEEE-754 FP32 S1..S5 (stored as u16 pairs in lin6.weight):
            #   S0 (max_e < 14): Exact Base-14 8*14^6 BF16 (scaled * 1e-5, + phi_sum * 1e-5, mapped via (wt + 3.20)*0.05)
            #   S1..S5 (max_e >= 14): 5x Exact Base-15 8*15^6 FP32 (SUMSPLIT=24576,28672,30720,31744), stored directly as P(32k) in [0,1]
            is_late = (max_e_int >= 14).unsqueeze(1)
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k14_idx = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE
            k15_idx = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + pat64 * LIN15_SIZE
            tsum_i = tsum_raw.to(torch.int64)
            k_sum = (
                (tsum_i >= 24576).to(torch.int64)
                + (tsum_i >= 28672).to(torch.int64)
                + (tsum_i >= 30720).to(torch.int64)
                + (tsum_i >= 31744).to(torch.int64)
            )
            st_late = torch.where(max_e_int > 14, torch.zeros_like(max_e_int), k_sum)
            w_s0 = self.lin6(k14_idx).squeeze(-1).to(torch.bfloat16).float().sum(dim=-1)
            raw_u16 = self.lin6.weight.detach().to(torch.bfloat16).view(torch.int16).squeeze(-1)
            fp32_tbl = raw_u16[LIN26_S0_TOTAL:].contiguous().view(torch.float32)
            late_f32_idx = (st_late.unsqueeze(1) * (8 * LIN15_SIZE)) + k15_idx
            w_late = fp32_tbl[late_f32_idx].sum(dim=-1)
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            s0_p = ((w_s0 + phi_fp32 + 3.20) * 0.05).clamp(min=1e-5, max=0.25)
            s1_p = w_late.clamp(min=1e-5, max=0.9999)
            lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
        elif self.use_6s_exact_43:
            # Unconstrained 6-stage 100% Exact 8x6 (ZERO hash collisions, ZERO quantization):
            #   S0 (max_e < 14): Exact Base-14 8*14^6 (scaled * 1e-5, + phi_sum * 1e-5, mapped via (wt + 3.20)*0.05)
            #   S1..S5 (max_e >= 14): 5x Exact Base-15 8*15^6 (SUMSPLIT=24576,28672,30720,31744), stored directly as P(32k) in [0,1] (NO phi_sum!)
            is_late = (max_e_int >= 14).unsqueeze(1)
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k14_idx = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE
            k15_idx = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + pat64 * LIN15_SIZE
            tsum_i = tsum_raw.to(torch.int64)
            k_sum = (
                (tsum_i >= 24576).to(torch.int64)
                + (tsum_i >= 28672).to(torch.int64)
                + (tsum_i >= 30720).to(torch.int64)
                + (tsum_i >= 31744).to(torch.int64)
            )  # 0..4
            st_late = torch.where(max_e_int > 14, torch.zeros_like(max_e_int), k_sum)  # 0..4
            late_idx = LIN26_S0_TOTAL + (st_late.unsqueeze(1) * (8 * LIN15_SIZE)) + k15_idx
            lin_idx = torch.where(is_late, late_idx, k14_idx)
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            w_q = w_raw.to(torch.bfloat16).float()
            w_sum = w_q.sum(dim=-1)
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            s0_p = ((w_sum + phi_fp32 + 3.20) * 0.05).clamp(min=1e-5, max=0.25)
            s1_p = w_sum.clamp(min=1e-5, max=0.9999)
            lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
        elif self.use_7s_h21_42:
            # Exact Base-14 S0 (8*14^6 = 60.24M BF16) + 4 Full H21 Late Stages (4*8*2^21 = 67.11M BF16) = 247.30 MiB <= 256 MiB!
            # Matches train_gpu HASHBITS=21, STAGES=5, SUMSPLIT=28672,30720,31744 bit-for-bit on max_e >= 14!
            is_late = (max_e_int >= 14).unsqueeze(1)
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)
            k14_idx = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE
            tsum_i = tsum_raw.to(torch.int64)
            k_sum = (
                (tsum_i >= 28672).to(torch.int64)
                + (tsum_i >= 30720).to(torch.int64)
                + (tsum_i >= 31744).to(torch.int64)
            )  # 0..3
            st_late = torch.where(max_e_int > 14, torch.zeros_like(max_e_int), k_sum)  # 0..3
            h21 = (((k64 * LIN25_HASH_MUL) & 0xFFFFFFFF) ^ (k64 >> 11)) & ((1 << 21) - 1)
            late_idx = LIN26_S0_TOTAL + (st_late.unsqueeze(1) * (8 * (1 << 21))) + (pat64 * (1 << 21)) + h21
            lin_idx = torch.where(is_late, late_idx, k14_idx)
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            w_q = w_raw.to(torch.bfloat16).float()
            w_sum = w_q.sum(dim=-1)
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            s0_p = ((w_sum + phi_fp32 + 3.20) * 0.05).clamp(min=1e-5, max=0.25)
            s1_p = (w_sum * 0.33333334).clamp(min=1e-5, max=0.9999)
            lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
        elif self.use_3s_exact_41:
            # 3-Stage 100% Zero-Collision 8x6 Q7-sinh packed in finite bf16 (235.66 MiB <= 256 MiB):
            #   Stage 0 (max_e < 14): Base-14 8*14^6 = 60,236,288 weights -> 30,118,144 bf16 pairs
            #   Stage 1 (max_e >= 14, sum < 28672): Base-15 8*15^6 = 91,125,000 weights -> 45,562,500 bf16 pairs
            #   Stage 2 (max_e >= 14, sum >= 28672): Base-15 8*15^6 = 91,125,000 weights -> 45,562,500 bf16 pairs
            #   Meta [121,243,144..+32]: BF16 [A0, B0, scale0, bias0, A1, B1, scale1, bias1, A2, B2, scale2, bias2, phi0, phi1, phi2, ...]
            META_OFF = 121_243_144
            S1_PAIR_OFF = 30_118_144
            S2_PAIR_OFF = 75_680_644
            raw_u16 = self.lin6.weight.detach().to(torch.bfloat16).view(torch.int16).squeeze(-1).to(torch.int64) & 0xFFFF
            meta = self.lin6.weight.detach().to(torch.bfloat16)[META_OFF : META_OFF + 16, 0].float()
            tsum_c14 = self.tile_vals[flat.clamp(max=14)].sum(dim=-1)
            st3 = torch.where(
                max_e_int < 14,
                torch.zeros_like(max_e_int),
                torch.where(tsum_c14 >= 28672.0, torch.full_like(max_e_int, 2), torch.ones_like(max_e_int)),
            )
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)  # (1, 64)
            k14 = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE
            k15 = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + pat64 * LIN15_SIZE
            is_s0 = (st3 == 0).unsqueeze(1)
            idx_w = torch.where(is_s0, k14, k15)
            pair_base = torch.where(
                st3 == 0,
                torch.zeros_like(st3),
                torch.where(st3 == 1, torch.full_like(st3, S1_PAIR_OFF), torch.full_like(st3, S2_PAIR_OFF)),
            ).unsqueeze(1)
            raw = raw_u16[pair_base + (idx_w >> 1)]
            u = torch.where((idx_w & 1) != 0, (raw >> 7) & 0x7F, raw & 0x7F)
            q = (u - 64).float()
            A_st = torch.where(st3 == 0, meta[0], torch.where(st3 == 1, meta[4], meta[8])).unsqueeze(1)
            B_st = torch.where(st3 == 0, meta[1], torch.where(st3 == 1, meta[5], meta[9])).unsqueeze(1)
            w_q = 0.5 * A_st * (torch.exp(B_st * q) - torch.exp(-B_st * q))
            phi_m = torch.where(st3 == 0, meta[12], torch.where(st3 == 1, meta[13], meta[14]))
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5 * phi_m
            w_tot = w_q.sum(dim=-1) + phi_fp32
            sc_st = torch.where(st3 == 0, meta[2], torch.where(st3 == 1, meta[6], meta[10]))
            bi_st = torch.where(st3 == 0, meta[3], torch.where(st3 == 1, meta[7], meta[11]))
            p_max = torch.where(st3 == 0, torch.full_like(w_tot, 0.35), torch.where(st3 == 1, torch.full_like(w_tot, 0.999), torch.full_like(w_tot, 0.9999)))
            lin6_sum = (w_tot * sc_st + bi_st).clamp(min=1e-5).minimum(p_max)
        elif self.use_s3_38:
            # 3-Stage 100% Zero-Collision Q9(S0:B14, S1:B14[14->13]) + Q10(S2:B15) packed in finite bf16!
            has13 = (flat == 13).any(dim=-1)  # (B,)
            st3 = torch.where(max_e_int >= 14, torch.where(has13, torch.full_like(max_e_int, 2), torch.ones_like(max_e_int)), torch.zeros_like(max_e_int))
            raw_u16 = self.lin6.weight.detach().to(torch.bfloat16).view(torch.int16).squeeze(-1).to(torch.int64) & 0xFFFF
            # Unpack 15 bits: bit 15 -> bit 14, bits 13..0 -> bits 13..0
            pat64 = torch.arange(8, device=flat.device, dtype=torch.int64).repeat(8).unsqueeze(0)  # (1, 64)
            is_s1 = (st3 == 1).unsqueeze(1).unsqueeze(2)
            is_s2 = (st3 == 2).unsqueeze(1)
            # Q9 lookup (st3 in {0, 1}): Base-14 (for st3==1: e>=14 -> 13; for st3==0: clamp max 13)
            v_q9 = torch.where(is_s1, torch.where(v64 >= 14, torch.full_like(v64, 13), v64), v64.clamp(max=13))
            k14 = (v_q9 * self.pow14).sum(dim=-1) + pat64 * LIN14_SIZE  # (B, 64)
            g9 = k14 // 5
            r9 = k14 % 5
            base9 = torch.where(st3 == 1, torch.full_like(st3, 36_141_774), torch.zeros_like(st3)).unsqueeze(1)
            u0_9 = raw_u16[base9 + g9 * 3]
            u1_9 = raw_u16[base9 + g9 * 3 + 1]
            u2_9 = raw_u16[base9 + g9 * 3 + 2]
            w0_9 = ((u0_9 & 0x8000) >> 1) | (u0_9 & 0x3FFF)
            w1_9 = ((u1_9 & 0x8000) >> 1) | (u1_9 & 0x3FFF)
            w2_9 = ((u2_9 & 0x8000) >> 1) | (u2_9 & 0x3FFF)
            acc9 = w0_9 | (w1_9 << 15) | (w2_9 << 30)
            q9 = ((acc9 >> (9 * r9)) & 0x1FF) - 255
            val9 = torch.sign(q9.float()) * 0.005779347933568 * (torch.exp(q9.abs().float() / 42.0) - 1.0)
            # Q10 lookup (st3 == 2): Base-15
            k15 = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + pat64 * LIN15_SIZE  # (B, 64)
            g10 = k15 // 3
            r10 = k15 % 3
            u0_10 = raw_u16[72_283_548 + g10 * 2]
            u1_10 = raw_u16[72_283_548 + g10 * 2 + 1]
            w0_10 = ((u0_10 & 0x8000) >> 1) | (u0_10 & 0x3FFF)
            w1_10 = ((u1_10 & 0x8000) >> 1) | (u1_10 & 0x3FFF)
            acc10 = w0_10 | (w1_10 << 15)
            q10 = ((acc10 >> (10 * r10)) & 0x3FF) - 511
            val10 = torch.sign(q10.float()) * 0.003406650938606 * (torch.exp(q10.abs().float() / 64.0) - 1.0)
            w_q = torch.where(is_s2, val10, val9)
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            w_tot = w_q.sum(dim=-1) + phi_fp32
            lin6_sum = ((w_tot + 3.20) * 0.10).clamp(min=1e-5, max=0.999)
        elif self.use_s3_37:
            # 3-Stage 8x6 HASHBITS=22 (3 * 8 * 2^22 = 100,663,296 BF16 = 192.00 MiB <= 256 MiB):
            has13 = (flat == 13).any(dim=-1)  # (B,)
            st3 = torch.where(max_e_int >= 14, torch.where(has13, torch.full_like(max_e_int, 2), torch.ones_like(max_e_int)), torch.zeros_like(max_e_int))
            h22 = (((k64 * LIN25_HASH_MUL) & 0xFFFFFFFF) ^ (k64 >> 11)) & (LIN33_S0_SIZE - 1)
            lin_idx = h22 + self.off_lin33_s0_64 + (st3.unsqueeze(1) * (8 * LIN33_S0_SIZE))
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            w_tot = w_q.sum(dim=-1) + phi_fp32
            lin6_sum = (w_tot * 0.10).clamp(min=1e-5, max=0.999)
        elif self.use_var2_36:
            # VAR2-S1-EXACT + S0_has13_H18 (131,836,624 BF16 = 251.46 MiB <= 256 MiB):
            is_late = max_e_int >= 14  # (B,)
            vc = v64.clamp(max=14)  # (B, 64, 6)
            tup_max = vc.amax(dim=-1)  # (B, 64)
            k13 = (vc.clamp(max=12) * self.pow13).sum(dim=-1) + self.off_lin13_64  # (B, 64)
            is_m13 = (max_e_int == 13).unsqueeze(1).unsqueeze(2)  # (B, 1, 1)
            is_e13 = (vc == 13)
            first_e13 = is_e13 & (is_e13.cumsum(dim=-1) == 1)
            vc15 = torch.where(is_m13 & first_e13, torch.full_like(vc, 14), vc)
            k15 = (vc15 * self.pow15).sum(dim=-1) + self.off_lin36_s1_64  # (B, 64)
            use_s0_tbl = (~is_late).unsqueeze(1) & (tup_max <= 12)
            lin_idx = torch.where(use_s0_tbl, k13, k15)
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            tsum_c14 = self.tile_vals[flat.clamp(max=14)].sum(dim=-1).clamp(min=0.0, max=32768.0)
            w_tot = w_q.sum(dim=-1) + phi_fp32
            v_est = w_tot - 1.20e-4 * tsum_c14
            v_scale = torch.where(
                tsum_c14 <= 28672.0,
                4.40 - 7.32421875e-5 * tsum_c14,
                torch.where(
                    tsum_c14 <= 32512.0,
                    2.30 + 3.52625e-4 * (tsum_c14 - 28672.0),
                    torch.full_like(tsum_c14, 3.65408),
                ),
            )
            p_raw = v_est / v_scale
            p_sat = 0.96 + 0.035 * torch.tanh((p_raw - 0.96) * (1.0 / 0.035))
            lin6_sum = torch.where(p_raw > 0.96, p_sat, p_raw)
        elif self.use_var2_35:
            # VAR2-S1-EXACT Zero-Collision Split (129,739,472 BF16 = 247.46 MiB <= 256 MiB):
            #   Region 0 [0, 38,614,472):           8 * 13^6 exact S0_no13 (max_e < 14 && mx <= 12)
            #   Region 1 [38,614,472, 129,739,472): 8 * 15^6 100% exact untouched S1 (max_e >= 14, plus 13->14 on max_e==13)
            is_late = max_e_int >= 14  # (B,)
            is_m13 = (max_e_int == 13).unsqueeze(1).unsqueeze(2)  # (B, 1, 1)
            vc = v64.clamp(max=14)  # (B, 64, 6)
            tup_max = vc.amax(dim=-1)  # (B, 64)
            k13 = (vc.clamp(max=12) * self.pow13).sum(dim=-1) + self.off_lin13_64  # (B, 64)
            is_e13 = (vc == 13)
            first_e13 = is_e13 & (is_e13.cumsum(dim=-1) == 1)
            vc15 = torch.where(is_m13 & first_e13, torch.full_like(vc, 14), vc)
            k15 = (vc15 * self.pow15).sum(dim=-1) + self.off_lin15_s1_64  # (B, 64)
            use_s0_tbl = (~is_late).unsqueeze(1) & (tup_max <= 12)
            lin_idx = torch.where(use_s0_tbl, k13, k15)
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            tsum_c14 = self.tile_vals[flat.clamp(max=14)].sum(dim=-1).clamp(min=0.0, max=32768.0)
            w_tot = w_q.sum(dim=-1) + phi_fp32
            lin6_sum = ((w_tot + 3.20) * 0.10).clamp(min=1e-5, max=0.999)
        elif self.use_cal33_hilo:
            # Stage 0 (max_e < 14): 8x6 HASHBITS=22 (8*2^22 = 64.00 MiB)
            # Stage 1 (max_e >= 14): 8x6 exact Base-15 (8*15^6 = 173.81 MiB)
            # Frequency-balanced -> zero sparse lo table needed!
            is_late = max_e_int >= 14  # (B,)
            h22 = (((k64 * LIN25_HASH_MUL) & 0xFFFFFFFF) ^ (k64 >> 11)) & (LIN33_S0_SIZE - 1)
            s0_idx = h22 + self.off_lin33_s0_64
            s1_idx = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + self.off_lin33_s1_64 + LIN33_S1_OFF
            lin_idx = torch.where(is_late.unsqueeze(1), s1_idx, s0_idx)
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
            tsum_c14 = self.tile_vals[flat.clamp(max=14)].sum(dim=-1).clamp(min=0.0, max=32768.0)
            w_tot = w_q.sum(dim=-1) + phi_fp32

            # Merge-invariant, zero-horizon-effect constant-scale affine mapping (ZERO saturation on 0..32.7k!)
            v_adj = w_tot + 3.20 - 1.20e-4 * tsum_c14
            p_raw = v_adj * torch.where(is_late, 1.0 / 2.60, 1.0 / 6.00)
            p_sat = 0.90 + 0.06 * torch.tanh((p_raw - 0.90) * (1.0 / 0.06))
            lin6_sum = torch.where(p_raw > 0.90, p_sat, p_raw)
        elif self.use_4x6_s3:
            # 100% Zero-Collision 4x6 3-Stage (SUMSPLIT=28672) + exact FP32 Phi(b) * 2e-5!
            v32 = flat[:, self.idx32_4x6]  # (B, 32, 6)
            k14_s0 = (v32.clamp(max=13) * self.pow14).sum(dim=-1) + self.off_lin28_s0_32
            k15_raw = (v32.clamp(max=14) * self.pow15).sum(dim=-1)
            k15_s1 = k15_raw + self.off_lin29_s1_32
            k15_s2 = k15_raw + self.off_lin29_s2_32
            is_s0 = (max_e_int < 14).unsqueeze(1)
            is_s2 = ((max_e_int == 14) & (tsum_raw >= 28672.0)).unsqueeze(1)
            lin_idx = torch.where(is_s0, k14_s0, torch.where(is_s2, k15_s2, k15_s1))
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            if self.use_prob_linear:
                lin6_sum = w_q.sum(dim=-1)
            else:
                phi_fp32 = self.phi_vals[flat].sum(dim=-1) * 2.0e-5
                lin6_sum = w_q.sum(dim=-1) + phi_fp32
        elif self.use_z6_s14:
            # Z6: Stage 0 (max_e < 14) = 100% zero-collision 4x6 Base-14 (4*14^6 = 30.12M BF16 = 57.45 MiB)
            #     Stage 1 (max_e >= 14) = 100% zero-collision 8x6 Base-15 (8*15^6 = 91.12M BF16 = 173.81 MiB)
            #     + exact FP32 merge-invariant Phi(b) * 1e-5!
            is_late = max_e_int >= 14  # (B,)
            v32 = flat[:, self.idx32_4x6]  # (B, 32, 6)
            k14_s0 = (v32.clamp(max=13) * self.pow14).sum(dim=-1) + self.off_lin28_s0_32  # (B, 32)
            k15_s1 = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + self.off_lin28_s1_64  # (B, 64)
            w0 = self.lin6(k14_s0).squeeze(-1).float()
            w1 = self.lin6(k15_s1).squeeze(-1).float()
            if self.training:
                w0_q = w0 + (w0.to(torch.bfloat16).float() - w0).detach()
                w1_q = w1 + (w1.to(torch.bfloat16).float() - w1).detach()
            else:
                w0_q = w0.to(torch.bfloat16).float()
                w1_q = w1.to(torch.bfloat16).float()
            if self.use_prob_linear:
                lin6_sum = torch.where(is_late, w1_q.sum(dim=-1), w0_q.sum(dim=-1))
            else:
                phi_fp32 = self.phi_vals[flat].sum(dim=-1) * 2.0e-5
                lin6_sum = torch.where(is_late, w1_q.sum(dim=-1), w0_q.sum(dim=-1)) + phi_fp32
        elif self.use_hybrid_b14_8s:
            # Hybrid: Stage 0 (max_e < 14) = exact zero-collision Base-14 (8*14^6),
            #         Stages 1..8 (max_e >= 14) = 8 specialized L2-resident HASHBITS=20 tables!
            is_late = (max_e_int >= 14).unsqueeze(1)  # (B, 1)
            k14_idx = (v64.clamp(max=13) * self.pow14).sum(dim=-1) + self.off_lin14_64
            tsum_i = tsum_raw.to(torch.int64)
            k_band = (
                (tsum_i >= 24576).to(torch.int64)
                + (tsum_i >= 28672).to(torch.int64)
                + (tsum_i >= 30720).to(torch.int64)
                + (tsum_i >= 31744).to(torch.int64)
                + (tsum_i >= 32256).to(torch.int64)
            )
            tmap_idx = torch.where(empty_cnt <= 3, k_band + 6, k_band)
            st_late = self.tmap8[tmap_idx]
            st_late = torch.where(max_e_int > 14, torch.ones_like(st_late), st_late)  # 1..8
            h20 = (((k64 * LIN25_HASH_MUL) & 0xFFFFFFFF) ^ (k64 >> 11)) & 0xFFFFF
            late_idx = LIN26_S0_TOTAL + ((st_late - 1) * (8 * LIN25_STAGE_SIZE)).unsqueeze(1) + self.off_lin25_64 + h20
            lin_idx = torch.where(is_late, late_idx, k14_idx)
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            if self.lin_bits == 39:
                phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
                s0_p = ((w_q.sum(dim=-1) + phi_fp32 + 3.20) * 0.10).clamp(min=1e-5, max=0.49)
                s1_p = w_q.sum(dim=-1).clamp(min=1e-5, max=0.9999)
                lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
            elif self.lin_bits == 40:
                phi_fp32 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
                w_tot = w_q.sum(dim=-1) + phi_fp32
                s0_p = ((w_tot + 3.20) * 0.05).clamp(min=1e-5, max=0.25)
                s1_p = (w_tot * 0.10).clamp(min=1e-5, max=0.999)
                lin6_sum = torch.where(max_e_int < 14, s0_p, s1_p)
            else:
                # Add exact FP32 merge-invariant Phi(b) * 1e-5 on the fly (ZERO BF16 Phi quantization error!)
                phi_fp32 = self.phi_vals[flat].sum(dim=-1) * 1.0e-5
                lin6_sum = w_q.sum(dim=-1) + phi_fp32
        elif self.use_11stage_h20:
            # 11-stage L2-resident HASHBITS=20 matching train_gpu STAGES=11, SUMSPLIT, TIGHT=3, TMAP
            tsum_i = tsum_raw.to(torch.int64)
            k_band = (
                (tsum_i >= 24576).to(torch.int64)
                + (tsum_i >= 28672).to(torch.int64)
                + (tsum_i >= 30720).to(torch.int64)
                + (tsum_i >= 31744).to(torch.int64)
                + (tsum_i >= 32256).to(torch.int64)
                + (tsum_i >= 32512).to(torch.int64)
            )
            tmap_idx = torch.where(empty_cnt <= 3, k_band + 7, k_band)
            st11 = self.tmap11[tmap_idx]
            st11 = torch.where(max_e_int < 14, torch.zeros_like(st11), st11)
            st11 = torch.where(max_e_int > 14, torch.ones_like(st11), st11)
            h20 = (((k64 * LIN25_HASH_MUL) & 0xFFFFFFFF) ^ (k64 >> 11)) & 0xFFFFF
            lin_idx = (st11 * (8 * LIN25_STAGE_SIZE)).unsqueeze(1) + self.off_lin25_64 + h20
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            if self.use_exact_2stage_phi:
                phi_c14 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
                tsum_c14 = self.tile_vals[flat.clamp(max=14)].sum(dim=-1).clamp(min=0.0, max=32768.0)
                w_tot = w_q.sum(dim=-1) + phi_c14
                if self.use_sum_cal_lin:
                    v_adj = w_tot - 1.20e-4 * tsum_c14
                    p_raw = v_adj * (1.0 / 3.20)
                    p_sat = 0.92 + 0.06 * torch.tanh((p_raw - 0.92) * (1.0 / 0.06))
                    lin6_sum = torch.where(p_raw > 0.92, p_sat, p_raw)
                else:
                    lin6_sum = w_tot
            else:
                lin6_sum = w_q.sum(dim=-1)
        elif self.use_exact_2stage:
            # 100% zero-collision 2-stage bijection:
            #   Stage 0 (max_e < 13): Base-13 (0..12) into [0, 8*13^6)
            #   Stage 1 (max_e >= 13): Base-15 (0..14, clamp 15->14) into [8*13^6, 8*(13^6+15^6))
            is_s1 = (max_e_int >= 13).unsqueeze(1)  # (B, 1)
            k13 = (v64.clamp(max=12) * self.pow13).sum(dim=-1) + self.off_lin13_64
            k15 = (v64.clamp(max=14) * self.pow15).sum(dim=-1) + self.off_lin15_s1_64
            lin_idx = torch.where(is_s1, k15, k13)
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            if self.use_exact_2stage_phi:
                phi_c14 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
                tsum_c14 = self.tile_vals[flat.clamp(max=14)].sum(dim=-1).clamp(min=0.0, max=32768.0)
                w_tot = w_q.sum(dim=-1) + phi_c14
                if self.use_sum_cal_lin:
                    v_adj = w_tot - 1.20e-4 * tsum_c14
                    p_raw = v_adj * (1.0 / 3.20)
                    p_sat = 0.92 + 0.06 * torch.tanh((p_raw - 0.92) * (1.0 / 0.06))
                    lin6_sum = torch.where(p_raw > 0.92, p_sat, p_raw)
                else:
                    lin6_sum = w_tot
            else:
                lin6_sum = w_q.sum(dim=-1)
        elif self.use_exact_base15:
            # 100% zero-collision base-15 bijection for e in 0..14 (clamping e=15 -> 14)
            v64_14 = v64.clamp(max=14)
            k15 = (v64_14 * self.pow15).sum(dim=-1)  # (B, 64) in 0..11,390,624
            lin_idx = k15 + self.off_lin64
            w_raw = self.lin6(lin_idx).squeeze(-1).float()
            # BF16 Straight-Through Estimator so PyTorch training matches CUDA BF16 bit-for-bit!
            if self.training:
                w_q = w_raw + (w_raw.to(torch.bfloat16).float() - w_raw).detach()
            else:
                w_q = w_raw.to(torch.bfloat16).float()
            if self.use_exact_2stage_phi:
                phi_c14 = self.phi_vals[flat.clamp(max=14)].sum(dim=-1) * 1.0e-5
                tsum_c14 = self.tile_vals[flat.clamp(max=14)].sum(dim=-1).clamp(min=0.0, max=32768.0)
                w_tot = w_q.sum(dim=-1) + phi_c14
                if self.use_sum_cal_lin:
                    v_adj = w_tot - 1.20e-4 * tsum_c14
                    p_raw = v_adj * (1.0 / 3.20)
                    p_sat = 0.92 + 0.06 * torch.tanh((p_raw - 0.92) * (1.0 / 0.06))
                    lin6_sum = torch.where(p_raw > 0.92, p_sat, p_raw)
                else:
                    lin6_sum = w_tot
            else:
                lin6_sum = w_q.sum(dim=-1)  # (B,) exact sum over all 64 lookups
        else:
            lin_idx = (h64 & self.lin_mask) + self.off_lin64
            lin6_sum = self.lin6(lin_idx).squeeze(-1).float().sum(dim=-1) * 0.125

        emb_idx = (h64 & self.emb_mask) + self.off_emb64
        e6_pool = self.emb6(emb_idx).view(B, 8, 8, self.emb_dim).mean(dim=1).reshape(B, 8 * self.emb_dim)

        # 2. All 8 D4 orientations of 2x4 Row-Pair and 2x3 Corner-Block (100% D4-invariant via mean!)
        sym_flat = flat[:, self.d4_perms]  # (B, 8, 16)
        row0_k = (sym_flat[:, :, 0:4] << self.sh4).sum(dim=-1)  # (B, 8), 0..65535
        row1_k = (sym_flat[:, :, 4:8] << self.sh4).sum(dim=-1)  # (B, 8), 0..65535
        k_r24 = row0_k | (row1_k << 16)  # (B, 8), 0..2^32-1
        h_r24 = (k_r24 * PRIME_R24) ^ (k_r24 >> 13)  # strictly >= 0 (< 2^63), bit-identical to CUDA u64!
        lin_r24_sum = self.lin_r24(h_r24 & self.r24_mask).squeeze(-1).float().mean(dim=-1)  # (B,)

        kr_r24 = (self.kr_r24_a(row0_k) * self.kr_r24_b(row1_k)).mean(dim=1)  # (B, kr_dim)

        c23_top = (sym_flat[:, :, 0:3] << self.sh3).sum(dim=-1)  # (B, 8), 0..4095
        c23_bot = (sym_flat[:, :, 4:7] << self.sh3).sum(dim=-1)  # (B, 8), 0..4095
        kr_c23 = (self.kr_c23_a(c23_top) * self.kr_c23_b(c23_bot)).mean(dim=1)  # (B, kr_dim)

        st_e = self.stage_emb(stage_b)  # (B, 16)

        # 3. 12 D4-invariant global board features (identical computation in CUDA!)
        empty_f = empty_cnt.float() / 16.0
        tsum_f = tsum_raw / 32768.0
        max_e = max_e_int.float() / 15.0
        h_pairs = ((grid[:, :, :3] == grid[:, :, 1:]) & (grid[:, :, :3] > 0) & (grid[:, :, :3] < 15)).float().sum(dim=(1, 2))
        v_pairs = ((grid[:, :3, :] == grid[:, 1:, :]) & (grid[:, :3, :] > 0) & (grid[:, :3, :] < 15)).float().sum(dim=(1, 2))
        pairs = (h_pairs + v_pairs) / 24.0
        distinct = (F.one_hot(flat, 16)[:, :, 1:].any(dim=1)).float().sum(dim=-1) / 15.0
        corners = torch.stack([flat[:, 0], flat[:, 3], flat[:, 12], flat[:, 15]], dim=-1).amax(dim=-1)
        max_in_corner = (corners == max_e_int).float()
        is_tight = (empty_cnt <= 3).float()
        is_full = (empty_cnt == 0).float()
        is_one = (empty_cnt == 1).float()
        is_two = (empty_cnt <= 2).float()
        # D4-invariant smoothness / monotonicity proxy
        dh = (grid[:, :, :3].float() - grid[:, :, 1:].float()).abs().mean(dim=(1, 2)) / 15.0
        dv = (grid[:, :3, :].float() - grid[:, 1:, :].float()).abs().mean(dim=(1, 2)) / 15.0
        smooth = 0.5 * (dh + dv)
        high_stage = (tsum_raw >= 28672).float()

        glob = torch.stack(
            [empty_f, tsum_f, max_e, pairs, distinct, max_in_corner, is_tight, is_full, is_one, is_two, smooth, high_stage],
            dim=-1,
        ).to(e6_pool.dtype)

        feats = torch.cat([e6_pool, kr_r24, kr_c23, st_e, glob], dim=-1)
        return feats, lin6_sum + lin_r24_sum, tsum_f

    def forward_parts(self, grid: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        """Return `(lin_logit, mlp_logit, aux_score)` float32 `(B,)` for residual-regularized training."""
        if grid.dim() == 3:
            flat = grid.reshape(grid.shape[0], 16)
        elif grid.dim() == 2 and grid.shape[1] == 16:
            flat = grid
        else:
            raise ValueError(f"Expected grid shape (B, 4, 4) or (B, 16), got {tuple(grid.shape)}")
        flat = flat.to(torch.int64).clamp(0, 15)

        feats, lin_logit, _ = self._compute_features(flat)
        x = F.silu(self.in_proj(feats))
        for blk in self.blocks:
            x = blk(x)
        out = self.out_head(self.out_norm(x)).float()
        return lin_logit, out[:, 0], out[:, 1]

    def forward_with_logit(self, grid: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        """Forward pass returning `(raw_logit, log_survival, aux_score)` all float32 `(B,)`."""
        lin_logit, mlp_logit, aux_score = self.forward_parts(grid)
        raw_logit = mlp_logit + lin_logit
        if self.use_prob_linear:
            p = raw_logit
            p_hi = 0.995 + 0.004999 * torch.tanh((p - 0.995) * 200.0)
            l_hi = torch.log(p_hi)
            l_lo = -5.29831737 + (p - 0.005) * 20.0
            l_mid = torch.log(p.clamp(min=0.005, max=0.995))
            log_survival = torch.where(p >= 0.995, l_hi, torch.where(p <= 0.005, l_lo, l_mid)).clamp(min=-30.0, max=0.0)
        else:
            log_survival = F.logsigmoid(raw_logit).clamp(min=-30.0, max=0.0)
        return raw_logit, log_survival, aux_score

    def forward(self, grid: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor]:
        """Forward pass on `(B, 4, 4)` or `(B, 16)` int64 exponent tensor (`0..15`).

        Returns `(log_survival, aux_score)` both of shape `(B,)`, float32:
          - `log_survival` strictly finite in `[-30.0, 0.0]`
          - `aux_score` strictly finite.
        """
        _, log_survival, aux_score = self.forward_with_logit(grid)
        return log_survival, aux_score

    def save_sngp(self, path: Union[str, Path]) -> Path:
        return save_sngp(self, path)

    def load_sngp(self, path: Union[str, Path], device: Union[str, torch.device, None] = None) -> "SymNGPv2":
        load_sngp_into(self, path, device=device)
        return self


def init_lin6_from_snk_strong(
    model: SymNGPv2,
    snk_path: Union[str, Path],
    c0: float = 260_000.0,
    scale: float = 50_000.0,
) -> float:
    """Losslessly pack 1-stage 8x6 `snk_strong_w64.bin` (with exact baked merge-invariant Phi(b))
    into `model.lin6` (`8 * 15^6` zero-collision BF16), median-centered for maximum BF16 precision!

    Returns the `out_head.bias[0]` offset applied.
    """
    if not model.use_exact_base15:
        raise ValueError("init_lin6_from_snk_strong requires SymNGPv2(lin_bits=23) exact Base-15 mode")
    w_snk = np.fromfile(snk_path, dtype="<f4")
    if len(w_snk) != 8 * (1 << 24):
        raise ValueError(f"Expected 8 * 2^24 floats in {snk_path}, got {len(w_snk)}")
    w_snk = w_snk.reshape(8, 1 << 24)

    # Exact vector mapping from base-15 index (0..11,390,624) -> base-16 index (e_j in 0..14)
    k15 = np.arange(LIN15_SIZE, dtype=np.int64)
    rem = k15
    e = []
    for _ in range(6):
        e.append((rem % 15).astype(np.uint32))
        rem = rem // 15
    k16 = e[0] | (e[1] << 4) | (e[2] << 8) | (e[3] << 12) | (e[4] << 16) | (e[5] << 20)

    # Exact Phi(b) baked into pattern 0 = (0, 1, 2, 4, 5, 6):
    #   cell 0 (corner): 0.5 * Phi(e0)
    #   cell 1 (edge):   1.0 * Phi(e1)
    #   cell 5 (center): 0.5 * Phi(e4)  (index j=4 in PATS[0]!)
    phi_lut = np.array([0.0, 0.0] + [float((ex - 1) * (1 << ex)) for ex in range(2, 16)], dtype=np.float32)
    phi_pat0 = 0.5 * phi_lut[e[0]] + 1.0 * phi_lut[e[1]] + 0.5 * phi_lut[e[4]]

    dev = model.lin6.weight.device
    med_sum = 0.0
    with torch.no_grad():
        for p in range(8):
            wp = w_snk[p, k16].astype(np.float32, copy=True)
            if p == 0:
                wp += phi_pat0
            med = float(np.median(wp[::32]))
            med_sum += med
            wp -= med
            wp /= float(scale)
            t_p = torch.from_numpy(wp).to(device=dev, dtype=torch.bfloat16).to(model.lin6.weight.dtype)
            model.lin6.weight[p * LIN15_SIZE : (p + 1) * LIN15_SIZE, 0].copy_(t_p)

        bias0 = (8.0 * med_sum - float(c0)) / float(scale)
        model.lin_r24.weight.zero_()
        model.out_head.weight[0].zero_()
        model.out_head.bias[0] = bias0
    return bias0


def init_lin6_from_2stage(
    model: SymNGPv2,
    bin_path: Union[str, Path],
    c0: float = 50_000.0,
    scale: float = 17_000.0,
    bake_phi: bool = True,
) -> float:
    """Losslessly pack a 2-stage 8x6 float32 table (`STAGE_EXP=13`: stage 0 = max_e < 13, stage 1 = max_e >= 13)
    into `SymNGPv2(lin_bits=24)` (`8*(13^6 + 15^6)` BF16, ZERO collisions!).

    If `bake_phi=True`, bakes exact merge-invariant Phi(b) into pattern 0 (for score-objective tables).
    If `bake_phi=False`, packs pure merge-invariant survival probability V(a) directly without Phi(b).
    """
    if not model.use_exact_2stage:
        raise ValueError("init_lin6_from_2stage requires SymNGPv2(lin_bits=24)")
    raw = np.fromfile(bin_path, dtype="<f4")
    expected = 2 * 8 * (1 << 24)
    if len(raw) != expected:
        raise ValueError(f"Expected {expected} floats (2 stages x 8 x 2^24) in {bin_path}, got {len(raw)}")
    w2 = raw.reshape(2, 8, 1 << 24)

    phi_lut = np.array([0.0, 0.0] + [float((ex - 1) * (1 << ex)) for ex in range(2, 16)], dtype=np.float32)
    dev = model.lin6.weight.device

    def _pack_stage(st_w: np.ndarray, base: int, sz: int, dst_offset: int) -> None:
        k_b = np.arange(sz, dtype=np.int64)
        rem = k_b
        e = []
        for _ in range(6):
            e.append((rem % base).astype(np.uint32))
            rem = rem // base
        k16 = e[0] | (e[1] << 4) | (e[2] << 8) | (e[3] << 12) | (e[4] << 16) | (e[5] << 20)
        phi_pat0 = (0.5 * phi_lut[e[0]] + 1.0 * phi_lut[e[1]] + 0.5 * phi_lut[e[4]]) if bake_phi else None

        meds = []
        for p in range(8):
            wp_sub = st_w[p, k16[::64]].astype(np.float32, copy=True)
            if bake_phi and p == 0 and phi_pat0 is not None:
                wp_sub += phi_pat0[::64]
            meds.append(float(np.median(wp_sub)))
        delta_const = (8.0 * sum(meds) - float(c0)) / 64.0

        with torch.no_grad():
            for p in range(8):
                wp = st_w[p, k16].astype(np.float32, copy=True)
                if bake_phi and p == 0 and phi_pat0 is not None:
                    wp += phi_pat0
                wp = (wp - meds[p] + delta_const) / float(scale)
                t_p = torch.from_numpy(wp).to(device=dev, dtype=torch.bfloat16).to(model.lin6.weight.dtype)
                model.lin6.weight[dst_offset + p * sz : dst_offset + (p + 1) * sz, 0].copy_(t_p)

    _pack_stage(w2[0], 13, LIN13_SIZE, 0)
    _pack_stage(w2[1], 15, LIN15_SIZE, LIN24_S0_TOTAL)

    with torch.no_grad():
        model.lin_r24.weight.zero_()
        model.out_head.weight[0].zero_()
        model.out_head.bias[0] = 0.0
    return 0.0


def init_lin6_from_11stage(
    model: SymNGPv2,
    bin_path: Union[str, Path],
    c0: float = 50_000.0,
    scale: float = 18_000.0,
) -> float:
    """Losslessly pack an 11-stage HASHBITS=20 8x6 float32 table (`STAGES=11, HASHBITS=20`)
    into `SymNGPv2(lin_bits=25)` (`11 * 8 * 2^20 = 92.27M` BF16 = 176.00 MiB), median-centered per stage.
    """
    if not model.use_11stage_h20:
        raise ValueError("init_lin6_from_11stage requires SymNGPv2(lin_bits=25)")
    raw = np.fromfile(bin_path, dtype="<f4")
    if len(raw) != LIN25_TOTAL:
        raise ValueError(f"Expected {LIN25_TOTAL} floats (11 stages x 8 x 2^20) in {bin_path}, got {len(raw)}")
    w11 = raw.reshape(LIN25_STAGES, 8, LIN25_STAGE_SIZE)
    dev = model.lin6.weight.device
    with torch.no_grad():
        for st in range(LIN25_STAGES):
            meds = [float(np.median(w11[st, p, ::16])) for p in range(8)]
            delta_const = (8.0 * sum(meds) - float(c0)) / 64.0
            base = st * 8 * LIN25_STAGE_SIZE
            for p in range(8):
                wp = (w11[st, p].astype(np.float32) - meds[p] + delta_const) / float(scale)
                t_p = torch.from_numpy(wp).to(device=dev, dtype=torch.bfloat16).to(model.lin6.weight.dtype)
                model.lin6.weight[base + p * LIN25_STAGE_SIZE : base + (p + 1) * LIN25_STAGE_SIZE, 0].copy_(t_p)
        model.lin_r24.weight.zero_()
        model.out_head.weight[0].zero_()
        model.out_head.bias[0] = 0.0
    return 0.0


def init_lin6_from_hybrid_b14_8s(
    model: SymNGPv2,
    s0_path: Union[str, Path],
    late_bin_path: Union[str, Path],
    c0_s0: float = 500_000.0,
    scale_s0: float = 100_000.0,
    c0_late: float = 500_000.0,
    scale_late: float = 100_000.0,
) -> float:
    """Losslessly pack Hybrid `SymNGPv2(lin_bits=26)` with exact FP32 on-the-fly `Phi(b) * 1e-5` (NO Phi baked into BF16!):
      - Stage 0 (`max_e < 14`): exact zero-collision Base-14 (`8*14^6`), accepts either `.i16` (`combo_w64.i16`) or `.bin` (`8*14^6` float32)
      - Stages 1..8 (`max_e >= 14`): 8 specialized HASHBITS=20 tables (`9*8*2^20` or `8*8*2^20` float32).
    """
    if not model.use_hybrid_b14_8s:
        raise ValueError("init_lin6_from_hybrid_b14_8s requires SymNGPv2(lin_bits=26)")
    dev = model.lin6.weight.device

    # 1. Load Stage 0 into Base-14 [0 .. 8*14^6) (NO Phi baked -> zero BF16 Phi quantization error!)
    s0_p = Path(s0_path)
    if s0_p.suffix == ".i16":
        OUT_SLOTS = 1 << 18
        out_raw = np.fromfile(s0_p, dtype="<u8", count=OUT_SLOTS, offset=0)
        w_i16_s0 = np.fromfile(s0_p, dtype="<i2", count=8 * (1 << 24), offset=OUT_SLOTS * 8).reshape(8, 1 << 24)
        w_s0_full = w_i16_s0.astype(np.float32)
        nz = out_raw[out_raw != 0]
        keys = (nz & 0xFFFFFFFF).astype(np.uint64) - 1
        vals_f32 = (nz >> 32).astype(np.uint32).view(np.float32)
        sts = (keys >> 27) & 0x1F
        ps = (keys >> 24) & 0x7
        idxs = keys & 0xFFFFFF
        ok = (sts == 0) & (ps < 8)
        w_s0_full[ps[ok], idxs[ok]] = vals_f32[ok]
        k14 = np.arange(LIN14_SIZE, dtype=np.int64)
        rem = k14
        e = []
        for _ in range(6):
            e.append((rem % 14).astype(np.uint32))
            rem = rem // 14
        k16 = e[0] | (e[1] << 4) | (e[2] << 8) | (e[3] << 12) | (e[4] << 16) | (e[5] << 20)
        w_s0 = np.stack([w_s0_full[p, k16] for p in range(8)], axis=0)
    else:
        raw_s0 = np.fromfile(s0_p, dtype="<f4")
        if len(raw_s0) == LIN26_S0_TOTAL:
            w_s0 = raw_s0.reshape(8, LIN14_SIZE)
        elif len(raw_s0) == 8 * (1 << 24):
            w_s0_full = raw_s0.reshape(8, 1 << 24)
            k14 = np.arange(LIN14_SIZE, dtype=np.int64)
            rem = k14
            e = []
            for _ in range(6):
                e.append((rem % 14).astype(np.uint32))
                rem = rem // 14
            k16 = e[0] | (e[1] << 4) | (e[2] << 8) | (e[3] << 12) | (e[4] << 16) | (e[5] << 20)
            w_s0 = np.stack([w_s0_full[p, k16] for p in range(8)], axis=0)
        else:
            raise ValueError(f"Unsupported Stage-0 file length {len(raw_s0)} in {s0_p}")

    # Center each pattern using mean of non-zero entries (avoids unvisited-0 median bias!)
    meds0 = []
    for p in range(8):
        nz_p = w_s0[p][w_s0[p] != 0.0]
        meds0.append(float(np.median(nz_p[::16])) if len(nz_p) > 16 else 0.0)
    delta0 = (8.0 * sum(meds0) - float(c0_s0)) / 64.0

    with torch.no_grad():
        for p in range(8):
            wp = (w_s0[p].astype(np.float32) - meds0[p] + delta0) / float(scale_s0)
            t_p = torch.from_numpy(wp).to(device=dev, dtype=torch.bfloat16).to(model.lin6.weight.dtype)
            model.lin6.weight[p * LIN14_SIZE : (p + 1) * LIN14_SIZE, 0].copy_(t_p)

    # 2. Load 8 late stages (accepts 8-stage [0..7], 9-stage [0..8], or 11-stage [0..10] float32 bin!)
    raw_late = np.fromfile(late_bin_path, dtype="<f4")
    st_stride = 8 * LIN25_STAGE_SIZE
    if len(raw_late) == 8 * st_stride:
        w_late = raw_late.reshape(8, 8, LIN25_STAGE_SIZE)
    elif len(raw_late) == 9 * st_stride:
        w_late = raw_late.reshape(9, 8, LIN25_STAGE_SIZE)[1:9]
    elif len(raw_late) == 11 * st_stride:
        w11 = raw_late.reshape(11, 8, LIN25_STAGE_SIZE)
        w_late = np.stack([w11[1], w11[2], w11[3], w11[4], w11[5], w11[6], w11[8], w11[10]], axis=0)
    else:
        raise ValueError(f"Expected 8, 9, or 11 stages x 8 x 2^20 floats in {late_bin_path}, got {len(raw_late)}")

    with torch.no_grad():
        for s_idx in range(LIN26_LATE_STAGES):
            meds = []
            for p in range(8):
                nz_p = w_late[s_idx, p][w_late[s_idx, p] != 0.0]
                meds.append(float(np.median(nz_p[::16])) if len(nz_p) > 16 else 0.0)
            delta_c = (8.0 * sum(meds) - float(c0_late)) / 64.0
            base = LIN26_S0_TOTAL + s_idx * st_stride
            for p in range(8):
                wp = (w_late[s_idx, p].astype(np.float32) - meds[p] + delta_c) / float(scale_late)
                t_p = torch.from_numpy(wp).to(device=dev, dtype=torch.bfloat16).to(model.lin6.weight.dtype)
                model.lin6.weight[base + p * LIN25_STAGE_SIZE : base + (p + 1) * LIN25_STAGE_SIZE, 0].copy_(t_p)
        model.lin_r24.weight.zero_()
        model.out_head.weight[0].zero_()
        model.out_head.bias[0] = 0.0
    return 0.0


def _tensor_to_bf16_bytes(t: torch.Tensor) -> bytes:
    bf = t.detach().to(device="cpu", dtype=torch.bfloat16).contiguous()
    u16 = bf.view(torch.uint16).numpy().astype("<u2", copy=False)
    return u16.tobytes()


def _bf16_bytes_to_tensor(raw: bytes, shape: tuple[int, ...]) -> torch.Tensor:
    arr = np.frombuffer(raw, dtype="<u2").copy()
    return torch.from_numpy(arr).view(torch.bfloat16).reshape(shape)


def save_sngp(model: SymNGPv2, path: Union[str, Path]) -> Path:
    """Serialize a `SymNGPv2` model to the canonical 64B-aligned `SNGP` `.bf16` format (IC-6)."""
    p = Path(path)
    p.parent.mkdir(parents=True, exist_ok=True)
    sd = model.state_dict()
    names = list(sd.keys())
    num_tensors = len(names)
    raw_hdr = SNGP_HEADER_STRUCT.size + num_tensors * SNGP_TENSOR_STRUCT.size
    header_bytes = (raw_hdr + 63) & ~63

    dir_buf = bytearray()
    cur_off = header_bytes
    meta_entries: list[tuple[str, int, int]] = []

    for name in names:
        t = sd[name]
        name_b = name.encode("utf-8")
        if not name_b or len(name_b) > 28 or b"\x00" in name_b:
            raise ValueError(f"SNGP tensor name {name!r} violates 1..28 byte non-NUL UTF-8 rule")
        shape = tuple(int(d) for d in t.shape)
        if not (1 <= len(shape) <= 4):
            raise ValueError(f"SNGP tensor {name!r} ndim={len(shape)} out of 1..4")
        store_shape = shape
        if any(d > 0xFFFFFFFF for d in store_shape):
            numel = 1
            for d in store_shape:
                numel *= d
            k = 16
            while k <= 65536 and (numel % k != 0 or (numel // k) > 0xFFFFFFFF):
                k *= 2
            if numel % k != 0 or (numel // k) > 0xFFFFFFFF:
                raise ValueError(f"SNGP tensor {name!r} shape={shape} exceeds u32 dims and cannot factor")
            store_shape = (numel // k, k)
        byte_len = int(t.numel()) * 2
        padded_shape = list(store_shape) + [0] * (4 - len(store_shape))
        dir_buf.extend(
            SNGP_TENSOR_STRUCT.pack(
                name_b.ljust(28, b"\x00"),
                len(store_shape),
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
        model.lin_bits,
        model.emb_dim,
        model.mlp_dim,
        model.mlp_layers,
        num_tensors,
    )
    hdr_pad = b"\x00" * (header_bytes - raw_hdr)
    tmp = p.with_suffix(p.suffix + ".tmp")
    with open(tmp, "wb") as f:
        f.write(hdr)
        f.write(dir_buf)
        if hdr_pad:
            f.write(hdr_pad)
        for name, byte_len, pad in meta_entries:
            t = sd[name].detach().cpu().contiguous()
            if t.dtype != torch.bfloat16:
                t = t.to(torch.bfloat16)
            arr = t.view(torch.uint16).numpy().astype("<u2", copy=False)
            assert arr.nbytes == byte_len
            arr.tofile(f)
            if pad:
                f.write(b"\x00" * pad)
    tmp.replace(p)
    return p


def read_sngp_meta_and_tensors(path: Union[str, Path]) -> tuple[dict[str, int], dict[str, torch.Tensor]]:
    """Parse and validate an `SNGP` `.bf16` file into `(meta_dict, {name: bf16_tensor})`."""
    data = Path(path).read_bytes()
    if len(data) < SNGP_HEADER_STRUCT.size:
        raise ValueError(f"SNGP truncated header ({len(data)} < {SNGP_HEADER_STRUCT.size})")
    magic, version, header_bytes, lin_bits, emb_dim, mlp_dim, mlp_layers, num_tensors = (
        SNGP_HEADER_STRUCT.unpack_from(data, 0)
    )
    if magic != SNGP_MAGIC:
        raise ValueError(f"Bad SNGP magic: {magic!r}")
    if version != 1:
        raise ValueError(f"Unsupported SNGP version={version}")
    min_hdr = SNGP_HEADER_STRUCT.size + num_tensors * SNGP_TENSOR_STRUCT.size
    if header_bytes < min_hdr or header_bytes > len(data):
        raise ValueError(f"Invalid SNGP header_bytes={header_bytes} (min={min_hdr}, file={len(data)})")

    tensors: dict[str, torch.Tensor] = {}
    for i in range(num_tensors):
        off = SNGP_HEADER_STRUCT.size + i * SNGP_TENSOR_STRUCT.size
        raw_name, ndim, s0, s1, s2, s3, byte_offset, byte_len = SNGP_TENSOR_STRUCT.unpack_from(data, off)
        name = raw_name.split(b"\x00", 1)[0].decode("utf-8", errors="strict")
        if not (1 <= ndim <= 4):
            raise ValueError(f"SNGP tensor {name!r} invalid ndim={ndim}")
        shape = (s0, s1, s2, s3)[:ndim]
        numel = 1
        for d in shape:
            numel *= d
        if byte_len != 2 * numel or byte_offset < header_bytes or byte_offset + byte_len > len(data):
            raise ValueError(f"SNGP tensor {name!r} invalid range/len")
        tensors[name] = _bf16_bytes_to_tensor(data[byte_offset : byte_offset + byte_len], shape)

    meta = {
        "version": version,
        "header_bytes": header_bytes,
        "lin_bits": lin_bits,
        "emb_dim": emb_dim,
        "mlp_dim": mlp_dim,
        "mlp_layers": mlp_layers,
        "num_tensors": num_tensors,
    }
    return meta, tensors


def load_sngp_into(
    model: SymNGPv2,
    path: Union[str, Path],
    device: Union[str, torch.device, None] = None,
) -> SymNGPv2:
    _, tensors = read_sngp_meta_and_tensors(path)
    sd = model.state_dict()
    for name, t in tensors.items():
        if name not in sd:
            raise ValueError(f"Unexpected SNGP tensor {name!r} not in SymNGPv2 state_dict")
        if tuple(sd[name].shape) != tuple(t.shape):
            if sd[name].numel() == t.numel():
                t = t.reshape(sd[name].shape)
            else:
                raise ValueError(f"Shape mismatch for {name!r}: file {tuple(t.shape)} != model {tuple(sd[name].shape)}")
        sd[name] = t.to(dtype=sd[name].dtype)
    model.load_state_dict(sd, strict=True)
    if device is not None:
        model.to(device)
    return model


def load_sngp(path: Union[str, Path], device: Union[str, torch.device] = "cpu") -> SymNGPv2:
    """Load a `SymNGPv2` model directly from an `SNGP` `.bf16` file."""
    meta, tensors = read_sngp_meta_and_tensors(path)
    emb_bits = 16
    if "emb6.weight" in tensors:
        emb_rows = tensors["emb6.weight"].shape[0]
        if emb_rows % 8 == 0 and (emb_rows // 8) > 0:
            emb_bits = (emb_rows // 8).bit_length() - 1
    r24_bits = 18
    if "lin_r24.weight" in tensors:
        r24_bits = tensors["lin_r24.weight"].shape[0].bit_length() - 1
    kr_dim = 16
    if "kr_r24_a.weight" in tensors:
        kr_dim = int(tensors["kr_r24_a.weight"].shape[1])

    model = SymNGPv2(
        lin_bits=meta["lin_bits"],
        emb_dim=meta["emb_dim"],
        mlp_dim=meta["mlp_dim"],
        mlp_layers=meta["mlp_layers"],
        emb_bits=emb_bits,
        r24_bits=r24_bits,
        kr_dim=kr_dim,
    )
    if meta["lin_bits"] in (44, 45, 46, 47, 48, 49):
        model = model.to(torch.bfloat16)
    sd = model.state_dict()
    for name, t in tensors.items():
        if name not in sd:
            raise ValueError(f"Unexpected SNGP tensor {name!r}")
        if tuple(sd[name].shape) != tuple(t.shape):
            if sd[name].numel() == t.numel():
                t = t.reshape(sd[name].shape)
            else:
                raise ValueError(
                    f"Shape mismatch for {name!r}: file {tuple(t.shape)} != model {tuple(sd[name].shape)}"
                )
        sd[name] = t if t.dtype == sd[name].dtype else t.to(dtype=sd[name].dtype)
    model.load_state_dict(sd, strict=True)
    return model.to(device).eval()


def count_params(model: nn.Module) -> int:
    return sum(p.numel() for p in model.parameters())
