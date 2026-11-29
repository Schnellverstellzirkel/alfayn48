"""Tier 2 opaque-box E2E tests (BVA, invariants & negative paths) for Features 9-14.

Covers:
- F9:  SymNGP-v2 BVA extreme boards, min-u64 vs legacy argmax invariance, SNGP negative paths, bf16 precision
- F10: Cole-Hopf LSE dead-child invariance, endpoint BVA, hazard additivity, VHT2 negative paths, missing frontier
- F11: G_hi cascade guard (dup above vs below gap), g=7/14 endpoints, e=16/17 guard, K=9 boss, 65536 blockers
- F12: play_omega --verify-vrs negative tampers (CRC, truncated, illegal move, occupied spawn, wrong score, reserved),
       missing files, deterministic seed VRS parity, P(4)=0.1 & terminal invariants
- F13: Wilson CI BVA, MIVAT zero-variance / N=1, NaN/Inf/bool/bad-prob errors, mivat_eval CLI errors, unbiasedness
- F14: run_e2e --mode full / --require-tier-counts negative paths, SROB/VRS1 invalid schemas, F9..F14 attribution, hygiene

All top-level imports are Python 3.12 stdlib + tests.e2e.* only.
"""

from __future__ import annotations

import ast
import json
import math
import os
import random
import re
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib
from pathlib import Path
from typing import Sequence

_THIS_DIR = Path(__file__).resolve().parent
_REPO_ROOT = _THIS_DIR.parents[1]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from tests.e2e import binary_codecs as codecs  # noqa: E402
from tests.e2e import oracle_2048 as o2048  # noqa: E402
from tests.e2e import run_e2e  # noqa: E402
from tests.e2e import target_discovery  # noqa: E402
from tests.e2e.test_t1_player_eval import (  # noqa: E402
    _build_deterministic_terminal_game,
    _combined_output,
    _cpu_env,
    _find_replay_vrs_files,
    _pick_flag,
    _probe_help,
    _read_vrs1_summary_and_offsets,
    _replay_vrs1_game_at,
    _require_executable,
    _require_file,
    _require_torch_python,
    _run_sym_ngp_v2_eval,
    _sample_vrs1_indices,
    _verify_vrs1_wyrand_parity_at,
)


def _assert_not_cli_syntax_error(
    tc: unittest.TestCase,
    proc: subprocess.CompletedProcess[str],
    label: str,
) -> None:
    combined = _combined_output(proc).lower()
    for pat in (
        "unrecognized argument",
        "unrecognized option",
        "unexpected argument",
        "unknown argument",
        "unknown option",
        "wasn't expected",
        "no such option",
    ):
        tc.assertNotIn(
            pat,
            combined,
            msg=f"{label} failed due to CLI flag syntax error ({pat!r}) rather than invalid/missing input:\n{_combined_output(proc)}",
        )


def _legacy_argmax_canon(b: o2048.BoardLike) -> tuple[o2048.BoardLike, int]:
    """Legacy env_gpu.py argmax orientation selector (places max tile in cell 0 via argmax)."""
    imgs = o2048.syms(b)
    best_k = 0
    best_key = (-1, -1)
    for k, img in enumerate(imgs):
        cells = o2048.to_board16(img)
        # env_gpu.py chooses orientation maximizing cell 0 (then row-major tie-break)
        key = (cells[0], cells[1])
        if key > best_key:
            best_key = key
            best_k = k
    return imgs[best_k], best_k


def _bf16_roundtrip_f32(x: float) -> tuple[int, float]:
    """Encode float32 to IEEE-754 bfloat16 u16 (truncation/RNE) and decode back."""
    u32 = struct.unpack("<I", struct.pack("<f", x))[0]
    rounding_bias = 0x7FFF + ((u32 >> 16) & 1)
    bf16_u16 = ((u32 + rounding_bias) >> 16) & 0xFFFF
    f32_rt = struct.unpack("<f", struct.pack("<HH", 0, bf16_u16))[0]
    return bf16_u16, f32_rt


# ---------------------------------------------------------------------------
# Feature 9: SymNGP-v2 Architecture (Tier 2)
# ---------------------------------------------------------------------------

class TestF9SymNgpV2T2(unittest.TestCase):
    FEATURE = "F9"

    def test_f9_bva_extreme_boards_empty_full_e15(self) -> None:
        empty_b = (0,) * 16
        checker_full = o2048.from_rows(
            [[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]],
            values_are_tiles=True,
        )
        single_e15 = (15,) + (0,) * 15
        dense_k9 = (15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 1)

        l_vals, s_vals = _run_sym_ngp_v2_eval(self, [empty_b, checker_full, single_e15, dense_k9])
        self.assertEqual(len(l_vals), 4)
        for idx, (lv, sv) in enumerate(zip(l_vals, s_vals)):
            self.assertTrue(math.isfinite(lv), msg=f"Extreme board {idx} non-finite l={lv}")
            self.assertTrue(math.isfinite(sv), msg=f"Extreme board {idx} non-finite s={sv}")
            self.assertGreaterEqual(lv, -30.0)
            self.assertLessEqual(lv, 0.0)

    def test_f9_min_u64_vs_legacy_argmax_canon_invariance(self) -> None:
        # Board where argmax picks k=0 (32768 at cell 0, 2 at cell 15) while min-u64 flips (0 at cell 15)
        b = o2048.from_rows(
            [[32768, 16384, 8192, 0], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 2, 2]],
            values_are_tiles=True,
        )
        c_min, k_min = o2048.canon_board_with_k(b)
        c_arg, k_arg = _legacy_argmax_canon(b)
        self.assertNotEqual(k_min, k_arg)
        self.assertNotEqual(c_min, c_arg)

        all_imgs = [b, c_min, c_arg] + [o2048.fsym(b, k) for k in range(8)]
        l_vals, s_vals = _run_sym_ngp_v2_eval(self, all_imgs)
        for idx in range(1, len(all_imgs)):
            self.assertLessEqual(
                abs(l_vals[idx] - l_vals[0]),
                1e-2,
                msg=f"SymNGP-v2 failed min-u64/argmax D4 invariance at idx={idx}: {l_vals[idx]} vs {l_vals[0]}",
            )
            s_tol = max(1e-2, 1e-2 * abs(s_vals[0]))
            self.assertLessEqual(abs(s_vals[idx] - s_vals[0]), s_tol)

    def test_f9_bva_stage_sum_and_tight_empty_thresholds(self) -> None:
        # Test boards spanning stage transitions (4096, 16384, 24576, 28672, 30720, 31744) & empty_cnt {0,1,3,4}
        boards = [
            (11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0),  # ~4094 (4 empty? 5 empty)
            (12, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 0),  # >= 4096
            (14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),   # 16384
            (14, 13, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0),  # >= 24576, empty=3
            (14, 13, 12, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0), # >= 28672, empty=1
            (14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 1, 1),  # >= 31744, empty=0
            (14, 13, 12, 11, 10, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0),  # empty=4
        ]
        l1, s1 = _run_sym_ngp_v2_eval(self, boards)
        l2, s2 = _run_sym_ngp_v2_eval(self, boards)
        for i in range(len(boards)):
            self.assertTrue(math.isfinite(l1[i]) and -30.0 <= l1[i] <= 0.0)
            self.assertTrue(math.isfinite(s1[i]))
            self.assertAlmostEqual(l1[i], l2[i], places=5)
            self.assertAlmostEqual(s1[i], s2[i], places=5)

    def test_f9_negative_sngp_bad_magic_odd_len_overlap_dup_name(self) -> None:
        valid = codecs.pack_sngp(
            lin_bits=21,
            emb_dim=32,
            mlp_dim=128,
            mlp_layers=4,
            tensors={
                "w1": ((2, 2), [0x3F80, 0x3F80, 0x3F80, 0x3F80]),
                "w2": ((2,), [0x0000, 0x3F80]),
            },
        )
        # 1. Bad magic
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(b"BAD!" + valid[4:])
        # 2. Bad version != 1
        bad_ver = bytearray(valid)
        struct.pack_into("<I", bad_ver, 4, 2)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(bad_ver))
        # 3. Odd byte_len for bf16 tensor
        odd_len = bytearray(valid)
        struct.pack_into("<Q", odd_len, 32 + 56, 3)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(odd_len))
        # 4. Overlapping tensor offsets
        overlap = bytearray(valid)
        off0 = struct.unpack_from("<Q", overlap, 32 + 48)[0]
        struct.pack_into("<Q", overlap, 32 + 64 + 48, off0)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(overlap))
        # 5. Duplicate tensor name
        dup_name = bytearray(valid)
        dup_name[32 + 64 : 32 + 64 + 28] = b"w1".ljust(28, b"\x00")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(dup_name))
        # 6. ndim = 5 and non-zero unused dim
        bad_ndim = bytearray(valid)
        struct.pack_into("<I", bad_ndim, 32 + 28, 5)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(bad_ndim))
        bad_unused = bytearray(valid)
        struct.pack_into("<I", bad_unused, 32 + 44, 7)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(bad_unused))

    def test_f9_negative_sngp_truncated_and_invalid_utf8(self) -> None:
        valid = codecs.pack_sngp(
            lin_bits=21,
            emb_dim=32,
            mlp_dim=128,
            mlp_layers=4,
            tensors={"layer0.weight": ((4,), [0x3F80] * 4)},
        )
        # Truncated header
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(valid[:16])
        # Truncated payload (cut into the 8B tensor data before 56B alignment padding)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(valid[:-60])
        # Invalid UTF-8 tensor name
        bad_utf8 = bytearray(valid)
        bad_utf8[32 : 32 + 4] = b"\xFF\xFE\xFD\x00"
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(bad_utf8))
        # Empty tensor name
        empty_name = bytearray(valid)
        empty_name[32 : 32 + 28] = b"\x00" * 28
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(empty_name))
        # Tensor offset pointing inside header
        oob_off = bytearray(valid)
        struct.pack_into("<Q", oob_off, 32 + 48, 8)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(oob_off))

    def test_f9_bf16_quantization_error_bound_and_pack_roundtrip(self) -> None:
        samples = [-30.0, -5.25, -1e-3, 0.0, 1.0, 123.5, 65536.0]
        encoded_u16 = []
        for x in samples:
            u16, rt = _bf16_roundtrip_f32(x)
            encoded_u16.append(u16)
            if x == 0.0:
                self.assertEqual(rt, 0.0)
            else:
                rel_err = abs(rt - x) / abs(x)
                self.assertLessEqual(rel_err, 2.0 ** -7, msg=f"bf16 error too large for {x}: {rt}")

        blob = codecs.pack_sngp(
            lin_bits=21,
            emb_dim=32,
            mlp_dim=256,
            mlp_layers=4,
            tensors={"probe": ((len(samples),), encoded_u16)},
        )
        parsed = codecs.unpack_sngp(blob, load_weights=True)
        self.assertEqual(parsed.tensors[0].bf16_u16, tuple(encoded_u16))


# ---------------------------------------------------------------------------
# Feature 10: Cole-Hopf 3-Ply Quotient-DAG Sibling FVI (Tier 2)
# ---------------------------------------------------------------------------

class TestF10ColeHopfFviT2(unittest.TestCase):
    FEATURE = "F10"

    def test_f10_cole_hopf_lse_dead_child_invariance(self) -> None:
        # 1. One dead (-inf) child among live children: zero mass, no NaN/Inf
        res1 = o2048.cole_hopf_chance_backup([0.45, 0.45, 0.10], [-1.0, float("-inf"), -2.0])
        expected1 = math.log(0.45 * math.exp(-1.0) + 0.10 * math.exp(-2.0))
        self.assertAlmostEqual(res1, expected1, places=12)

        # 2. All dead (-inf) children clamp cleanly to L_FLOOR=-30.0
        res_all_dead = o2048.cole_hopf_chance_backup([0.9, 0.1], [float("-inf"), float("-inf")])
        self.assertEqual(res_all_dead, -30.0)

        # 3. dead_is_floor=True treats L_FLOOR (-30.0) as dead zero-mass child
        res_floor = o2048.cole_hopf_chance_backup([0.9, 0.1], [-0.5, -30.0], dead_is_floor=True)
        self.assertAlmostEqual(res_floor, math.log(0.9 * math.exp(-0.5)), places=12)

        # 4. dead_is_floor=True when all at floor -> -30.0
        self.assertEqual(o2048.cole_hopf_chance_backup([0.5, 0.5], [-30.0, -30.0], dead_is_floor=True), -30.0)

    def test_f10_cole_hopf_bva_extreme_probs_and_q_u8_endpoints(self) -> None:
        self.assertEqual(o2048.q_u8_to_log_survival(0), -30.0)
        self.assertEqual(o2048.q_u8_to_log_survival(255), 0.0)
        l_1 = o2048.q_u8_to_log_survival(1)
        l_254 = o2048.q_u8_to_log_survival(254)
        self.assertGreater(l_1, -30.0)
        self.assertLess(l_254, 0.0)
        self.assertLess(l_1, l_254)

        self.assertEqual(o2048.prob_to_log_survival(0.0), -30.0)
        self.assertEqual(o2048.prob_to_log_survival(1e-15), -30.0)
        self.assertEqual(o2048.prob_to_log_survival(1.0), 0.0)
        self.assertAlmostEqual(o2048.prob_to_log_survival(1e-12), math.log(1e-12), places=12)

    def test_f10_cole_hopf_multiplicative_hazard_additivity(self) -> None:
        for p1, p2 in ((0.95, 0.92), (0.88, 0.50), (0.999, 0.8767)):
            l1 = o2048.prob_to_log_survival(p1)
            l2 = o2048.prob_to_log_survival(p2)
            l12 = o2048.prob_to_log_survival(p1 * p2)
            self.assertAlmostEqual(l12, l1 + l2, places=12)

        # Below e^-30 clamps cleanly to -30.0
        self.assertEqual(o2048.prob_to_log_survival(1e-8 * 1e-8), -30.0)

    def test_f10_vht2_d4_lookup_invariance_and_miss(self) -> None:
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2 table")
        with codecs.Vht2Table.open(vht_path) as tbl:
            # Empty and early boards must miss on a 28,672 frontier table
            self.assertIsNone(tbl.lookup(0))
            self.assertIsNone(tbl.lookup(o2048.board16_to_u64((1, 2, 0, 0) + (0,) * 12)))
            # All 8 symmetries of a board yield identical lookup results
            probe_b = o2048.from_rows(
                [[16384, 8192, 4096, 2048], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 0, 0]],
                values_are_tiles=True,
            )
            results = {tbl.lookup(o2048.fsym(probe_b, k)) for k in range(8)}
            self.assertEqual(len(results), 1)

        # Verify Vht2Table D4 hit invariance on synthetic 28,672 frontier table
        b_front = o2048.from_rows(
            [[16384, 8192, 4096, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            values_are_tiles=True,
        )
        raw_vht = codecs.pack_vht2({b_front: (212, 5)}, num_slots=64)
        syn_tbl = codecs.Vht2Table.from_bytes(raw_vht)
        hits = [syn_tbl.lookup(o2048.fsym(b_front, k)) for k in range(8)]
        for h in hits:
            self.assertIsNotNone(h)
            assert h is not None
            self.assertEqual(h[0], 212)
            self.assertEqual(h[1], 5)
        self.assertIsNone(syn_tbl.lookup(0))

    def test_f10_negative_vht2_malformed_headers(self) -> None:
        valid = codecs.pack_vht2({0x0000000000001234: (180, 1)}, num_slots=16)
        # 1. Bad magic
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(b"NOPE" + valid[4:])
        # 2. Version != 1
        bad_ver = bytearray(valid)
        struct.pack_into("<I", bad_ver, 4, 9)
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(bytes(bad_ver))
        # 3. Non-power-of-2 num_slots
        bad_slots = bytearray(valid)
        struct.pack_into("<Q", bad_slots, 8, 12)
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(bytes(bad_slots))
        # 4. num_entries > num_slots
        bad_entries = bytearray(valid)
        struct.pack_into("<Q", bad_entries, 16, 32)
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(bytes(bad_entries))
        # 5. l_floor_x100 != -3000
        bad_floor = bytearray(valid)
        struct.pack_into("<i", bad_floor, 24, -1000)
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(bytes(bad_floor))
        # 6. reserved != 0 & truncated
        bad_res = bytearray(valid)
        struct.pack_into("<I", bad_res, 28, 1)
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(bytes(bad_res))
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(valid[:-8])

    def test_f10_negative_trainer_missing_frontier_nonzero_exit(self) -> None:
        script = _require_file(self, "alfayn2/train_colehopf_fvi.py", "Cole-Hopf FVI trainer")
        torch_py = _require_torch_python(self)
        help_proc = _probe_help([torch_py, str(script)], env=_cpu_env())
        self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
        help_txt = _combined_output(help_proc)
        vht_flag = _pick_flag(
            help_txt,
            ("--vht2", "--frontiers", "--frontier", "--vht", "--frontier-path", "--vht2-path", "--frontiers-path", "--frontier-vht2"),
        )
        with tempfile.TemporaryDirectory() as tmp:
            missing_vht = Path(tmp) / "nonexistent_frontiers.vht2"
            out_bf16 = Path(tmp) / "out.bf16"
            cmd = [torch_py, str(script)]
            if vht_flag:
                cmd.extend([vht_flag, str(missing_vht)])
            else:
                cmd.extend(["--vht2", str(missing_vht)])
            out_flag = _pick_flag(help_txt, ("--out", "--output", "--save", "--weights-out"))
            if out_flag:
                cmd.extend([out_flag, str(out_bf16)])
            proc = subprocess.run(cmd, capture_output=True, text=True, timeout=30, env=_cpu_env(), check=False)
            self.assertNotEqual(proc.returncode, 0, msg="Trainer unexpectedly exited 0 on missing .vht2")
            self.assertNotIn("SyntaxError", proc.stderr)
            _assert_not_cli_syntax_error(self, proc, "train_colehopf_fvi.py missing .vht2")


# ---------------------------------------------------------------------------
# Feature 11: Exact Highest-Gap Gauge Isomorphism G_hi & 65536+ State (Tier 2)
# ---------------------------------------------------------------------------

class TestF11GaugeHi65kT2(unittest.TestCase):
    FEATURE = "F11"

    def test_f11_bva_cascade_guard_dup_above_vs_below_gap(self) -> None:
        # Duplicate ABOVE gap: {32768, 16384, 16384, 4096} -> g_max=13 (8192 missing), dup at 14 -> (dup_mask >> 14) != 0
        dup_above = o2048.from_rows(
            [[32768, 16384, 16384, 4096], [2, 4, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            values_are_tiles=True,
        )
        m1, k9_1, g1 = o2048.apply_highest_gap_gauge(dup_above)
        self.assertEqual(m1, dup_above)
        self.assertFalse(k9_1)
        self.assertIsNone(g1)

        # Duplicate BELOW gap: {32768, 16384, 4096, 1024, 1024} -> g_max=13, dup at 10 -> shifts cleanly!
        dup_below = o2048.from_rows(
            [[32768, 16384, 4096, 1024], [1024, 4, 2, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            values_are_tiles=True,
        )
        m2, k9_2, g2 = o2048.apply_highest_gap_gauge(dup_below)
        self.assertFalse(k9_2)
        self.assertEqual(g2, 13)
        self.assertEqual(m2[0], 14)  # 32768 -> 16384
        self.assertEqual(m2[1], 13)  # 16384 -> 8192
        self.assertEqual(m2[2], 12)  # 4096 preserved
        self.assertEqual(m2[3], 10)  # 1024 preserved
        self.assertEqual(m2[4], 10)
        self.assertEqual(o2048.invert_highest_gap_gauge(m2, g2), dup_below)

    def test_f11_bva_gap_7_and_gap_14_endpoints(self) -> None:
        # g_max = 14 (16384 missing; 32768, 8192..128 present)
        b_g14 = (15, 13, 12, 11, 10, 9, 8, 7, 1, 2, 0, 0, 0, 0, 0, 0)
        m14, k9_14, g14 = o2048.apply_highest_gap_gauge(b_g14)
        self.assertFalse(k9_14)
        self.assertEqual(g14, 14)
        self.assertEqual(m14[0], 14)
        self.assertEqual(m14[1:8], (13, 12, 11, 10, 9, 8, 7))
        self.assertEqual(o2048.invert_highest_gap_gauge(m14, g14), b_g14)

        # g_max = 7 (128 missing; 32768..256 present)
        b_g7 = (15, 14, 13, 12, 11, 10, 9, 8, 2, 1, 0, 0, 0, 0, 0, 0)
        m7, k9_7, g7 = o2048.apply_highest_gap_gauge(b_g7)
        self.assertFalse(k9_7)
        self.assertEqual(g7, 7)
        self.assertEqual(m7[:8], (14, 13, 12, 11, 10, 9, 8, 7))
        self.assertEqual(m7[8:10], (2, 1))
        self.assertEqual(o2048.invert_highest_gap_gauge(m7, g7), b_g7)

    def test_f11_bva_e16_e17_explicit_guard_no_4bit_aliasing(self) -> None:
        b_e16 = (16, 15, 13, 12, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        m16, k9_16, g16 = o2048.apply_highest_gap_gauge(b_e16)
        self.assertEqual(m16, b_e16)
        self.assertFalse(k9_16)
        self.assertIsNone(g16)

        b_e17 = (17, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        m17, k9_17, g17 = o2048.apply_highest_gap_gauge(b_e17)
        self.assertEqual(m17, b_e17)
        self.assertFalse(k9_17)
        self.assertIsNone(g17)

    def test_f11_bva_missing_32768_or_double_32768_identity(self) -> None:
        no_32k = (14, 13, 12, 11, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        self.assertEqual(o2048.apply_highest_gap_gauge(no_32k), (no_32k, False, None))

        double_32k = (15, 15, 13, 12, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        self.assertEqual(o2048.apply_highest_gap_gauge(double_32k), (double_32k, False, None))

    def test_f11_bva_k9_boss_dup_below_128_vs_at_128(self) -> None:
        # K=9 ladder with duplicate 64 (e=6 < 7) -> still in_k9_boss=True
        k9_dup64 = (15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 6, 1, 2, 0, 0, 0)
        m_ok, in_k9_ok, g_ok = o2048.apply_highest_gap_gauge(k9_dup64)
        self.assertTrue(in_k9_ok)
        self.assertIsNone(g_ok)
        self.assertEqual(m_ok, k9_dup64)

        # K=9 ladder with duplicate 128 (e=7) -> dup_mask & 0xFF80 != 0 -> in_k9_boss=False
        k9_dup128 = (15, 14, 13, 12, 11, 10, 9, 8, 7, 7, 1, 2, 0, 0, 0, 0)
        m_no, in_k9_no, g_no = o2048.apply_highest_gap_gauge(k9_dup128)
        self.assertFalse(in_k9_no)
        self.assertIsNone(g_no)
        self.assertEqual(m_no, k9_dup128)

    def test_f11_can_make_65536_gap_zeros_vs_blocking_tile(self) -> None:
        row_gap = o2048.board16_to_u64((15, 0, 0, 15) + (0,) * 12)
        self.assertTrue(o2048.can_make_65536(row_gap))

        col_gap = o2048.board16_to_u64((0, 15, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0))
        self.assertTrue(o2048.can_make_65536(col_gap))

        row_blocked = o2048.board16_to_u64((15, 1, 15, 0) + (0,) * 12)
        self.assertFalse(o2048.can_make_65536(row_blocked))

        col_blocked = o2048.board16_to_u64((15, 0, 0, 0, 2, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0))
        self.assertFalse(o2048.can_make_65536(col_blocked))


# ---------------------------------------------------------------------------
# Feature 12: GPU Quotient-DAG Expectimax + Killer-4 Splitting (Tier 2)
# ---------------------------------------------------------------------------

class TestF12DagPlayerOmegaT2(unittest.TestCase):
    FEATURE = "F12"

    def test_f12_negative_verify_vrs_bad_crc_and_truncated(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        g = _build_deterministic_terminal_game(201)
        valid_raw = codecs.pack_vrs1([g])
        with tempfile.TemporaryDirectory() as tmp:
            bad_crc = bytearray(valid_raw)
            bad_crc[32 + 32] ^= 0xFF
            p_crc = Path(tmp) / "bad_crc.vrs"
            p_crc.write_bytes(bytes(bad_crc))
            with self.assertRaises(codecs.CodecError):
                codecs.verify_vrs_archive(p_crc)
            proc1 = subprocess.run([str(play_omega), "--verify-vrs", str(p_crc)], capture_output=True, text=True, timeout=20, check=False)
            self.assertNotEqual(proc1.returncode, 0, msg="play_omega --verify-vrs accepted bad CRC")

            p_trunc = Path(tmp) / "trunc.vrs"
            p_trunc.write_bytes(valid_raw[:-10])
            with self.assertRaises(codecs.CodecError):
                codecs.verify_vrs_archive(p_trunc)
            proc2 = subprocess.run([str(play_omega), "--verify-vrs", str(p_trunc)], capture_output=True, text=True, timeout=20, check=False)
            self.assertNotEqual(proc2.returncode, 0, msg="play_omega --verify-vrs accepted truncated VRS")

    def test_f12_negative_verify_vrs_illegal_move_and_occupied_spawn(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        # 1. Illegal move: left-locked row [2,4,8,16], dir=LEFT (0)
        b_locked = o2048.board16_to_u64((1, 2, 3, 4) + (0,) * 12)
        g_illegal = codecs.VrsGame(
            seed=1,
            init_b0=b_locked,
            final_score=0,
            max_tile=16,
            plies=(codecs.VrsPly(direction=o2048.DIR_LEFT, spawn_cell=4, spawn_val_is4=0),),
        )
        # 2. Spawn onto occupied cell (cell 0 is non-zero after LEFT)
        g_occ = codecs.VrsGame(
            seed=2,
            init_b0=b_locked,
            final_score=0,
            max_tile=16,
            plies=(codecs.VrsPly(direction=o2048.DIR_DOWN, spawn_cell=12, spawn_val_is4=0),),
        )
        with tempfile.TemporaryDirectory() as tmp:
            for name, g in (("illegal.vrs", g_illegal), ("occupied.vrs", g_occ)):
                p = Path(tmp) / name
                p.write_bytes(codecs.pack_vrs1([g]))
                with self.assertRaises(codecs.CodecError):
                    codecs.verify_vrs_archive(p, require_terminal=False)
                proc = subprocess.run([str(play_omega), "--verify-vrs", str(p)], capture_output=True, text=True, timeout=20, check=False)
                self.assertNotEqual(proc.returncode, 0, msg=f"play_omega --verify-vrs accepted {name}")

    def test_f12_negative_verify_vrs_wrong_score_and_nonzero_reserved(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        g = _build_deterministic_terminal_game(202)
        g_bad_score = codecs.VrsGame(
            seed=g.seed,
            init_b0=g.init_b0,
            final_score=g.final_score + 4,
            max_tile=g.max_tile,
            plies=g.plies,
        )
        g_bad_max_tile = codecs.VrsGame(
            seed=g.seed,
            init_b0=g.init_b0,
            final_score=g.final_score,
            max_tile=(g.max_tile * 2) if g.max_tile >= 2 else 4,
            plies=g.plies,
        )

        # Build a valid-CRC, wyrand-consistent non-terminal game (stops after 3 plies with legal moves remaining)
        b0_nt, rng_nt = o2048.new_game_wyrand(203)
        board_nt: o2048.Board16 = o2048.u64_to_board16(b0_nt)
        plies_nt: list[codecs.VrsPly] = []
        score_nt = 0
        for _ in range(3):
            lmask = o2048.legal_mask(board_nt, max_exp_cap=None)
            self.assertGreater(lmask, 0)
            d = next(dd for dd in range(4) if (lmask >> dd) & 1)
            nb, msc, _ = o2048.move(board_nt, d, max_exp_cap=None)
            score_nt += msc
            empties = o2048.empty_cells(nb)
            r = rng_nt.next_u64()
            cell = empties[((r >> 32) * len(empties)) >> 32]
            is4 = 1 if (r & 0xFFFF) < o2048.P4_NUMER else 0
            cells = list(nb)
            cells[cell] = 2 if is4 else 1
            board_nt = tuple(cells)
            plies_nt.append(codecs.VrsPly(direction=d, spawn_cell=cell, spawn_val_is4=is4))
        self.assertFalse(o2048.is_terminal(board_nt, max_exp_cap=None))
        g_nonterminal = codecs.VrsGame(
            seed=203,
            init_b0=b0_nt,
            final_score=score_nt,
            max_tile=o2048.max_tile(board_nt),
            plies=tuple(plies_nt),
        )

        # Flip reserved bit in first ply record AND recompute CRC32 so verifier must catch reserved != 0
        raw_bad_res = bytearray(codecs.pack_vrs1([g]))
        hdr_off = codecs.VRS1_FILE_STRUCT.size
        rec_off = hdr_off + codecs.VRS1_GAME_STRUCT.size
        raw_bad_res[rec_off + 1] |= 0x80
        rec_bytes = bytes(raw_bad_res[rec_off : rec_off + 2 * len(g.plies)])
        recomputed_crc = zlib.crc32(rec_bytes) & 0xFFFFFFFF
        struct.pack_into("<I", raw_bad_res, hdr_off + codecs.VRS1_GAME_WO_CRC_STRUCT.size, recomputed_crc)

        with tempfile.TemporaryDirectory() as tmp:
            cases = (
                ("wrong_score.vrs", codecs.pack_vrs1([g_bad_score])),
                ("wrong_max_tile.vrs", codecs.pack_vrs1([g_bad_max_tile])),
                ("non_terminal.vrs", codecs.pack_vrs1([g_nonterminal])),
                ("bad_reserved.vrs", bytes(raw_bad_res)),
            )
            for fname, blob in cases:
                p = Path(tmp) / fname
                p.write_bytes(blob)
                with self.assertRaises(codecs.CodecError, msg=f"verify_vrs_archive unexpectedly accepted {fname}"):
                    codecs.verify_vrs_archive(p, require_terminal=True)
                proc = subprocess.run(
                    [str(play_omega), "--verify-vrs", str(p)],
                    capture_output=True,
                    text=True,
                    timeout=20,
                    check=False,
                )
                self.assertNotEqual(proc.returncode, 0, msg=f"play_omega --verify-vrs accepted {fname}")

    def test_f12_negative_play_omega_missing_files_nonzero_exit(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        with tempfile.TemporaryDirectory() as tmp:
            missing_vrs = Path(tmp) / "does_not_exist.vrs"
            proc1 = subprocess.run(
                [str(play_omega), "--verify-vrs", str(missing_vrs)],
                capture_output=True,
                text=True,
                timeout=20,
                check=False,
            )
            self.assertNotEqual(proc1.returncode, 0)
            _assert_not_cli_syntax_error(self, proc1, "play_omega --verify-vrs missing.vrs")

            help_proc = _probe_help([str(play_omega)])
            self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
            help_txt = _combined_output(help_proc)
            vht_flag = _pick_flag(help_txt, ("--vht2", "--frontier", "--frontiers", "--vht"))
            if vht_flag:
                proc2 = subprocess.run(
                    [str(play_omega), vht_flag, str(Path(tmp) / "missing.vht2")],
                    capture_output=True,
                    text=True,
                    timeout=20,
                    env=_cpu_env(),
                    check=False,
                )
                self.assertNotEqual(proc2.returncode, 0)
                _assert_not_cli_syntax_error(self, proc2, f"play_omega {vht_flag} missing.vht2")

    def test_f12_determinism_identical_seed_identical_vrs(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        _require_file(self, "weights/rg32k_syndrome.sro", "rg32k_syndrome.sro")
        _require_file(self, "weights/rg32k_frontiers.vht2", "rg32k_frontiers.vht2")
        _require_file(self, "weights/symngp_v2_colehopf.bf16", "symngp_v2_colehopf.bf16")

        help_proc = _probe_help([str(play_omega)])
        self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
        help_txt = _combined_output(help_proc)
        games_flag = _pick_flag(help_txt, ("--games", "--num-games", "-n")) or "--games"
        seed_flag = _pick_flag(help_txt, ("--seed", "-s")) or "--seed"
        vrs_flag = _pick_flag(help_txt, ("--vrs-out", "--out-vrs", "--vrs", "--output", "-o")) or "--vrs-out"

        with tempfile.TemporaryDirectory() as tmp:
            v1 = Path(tmp) / "run1.vrs"
            v2 = Path(tmp) / "run2.vrs"
            for out_p in (v1, v2):
                proc = subprocess.run(
                    [str(play_omega), games_flag, "2", seed_flag, "4242", vrs_flag, str(out_p)],
                    capture_output=True,
                    text=True,
                    timeout=180,
                    check=False,
                )
                self.assertEqual(proc.returncode, 0, msg=proc.stderr or proc.stdout)
            a1 = codecs.unpack_vrs1(v1.read_bytes())
            a2 = codecs.unpack_vrs1(v2.read_bytes())
            self.assertEqual(len(a1.games), 2)
            self.assertEqual(a1.games, a2.games, msg="Identical seed produced divergent VRS1 game records")

    def test_f12_vrs_p4_rate_and_terminal_invariants(self) -> None:
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs archive found under disk2/replays/")
        vrs_path = vrs_files[0]
        _, num_games, p4_n, p4_d, offsets, headers = _read_vrs1_summary_and_offsets(vrs_path)
        self.assertAlmostEqual(p4_n / p4_d, 0.1, delta=1e-4)

        sample_indices = _sample_vrs1_indices(num_games, sample_size=24, seed_val=0xF12B04)
        spawns_4 = 0
        spawns_total = 0
        wyrand_checked = 0
        for gi in sample_indices:
            with vrs_path.open("rb") as f:
                f.seek(offsets[gi])
                hdr = codecs.VRS1_GAME_STRUCT.unpack(f.read(codecs.VRS1_GAME_STRUCT.size))
                nplies = hdr[4]
                words = struct.unpack(f"<{nplies}H", f.read(2 * nplies))
            _replay_vrs1_game_at(vrs_path, offsets[gi], require_terminal=True)
            if wyrand_checked < 4 and headers[gi][0] != 0:
                if _verify_vrs1_wyrand_parity_at(vrs_path, offsets[gi], p4_n, p4_d):
                    wyrand_checked += 1
            for w in words:
                spawns_4 += codecs.VrsPly.from_u16(w).spawn_val_is4
                spawns_total += 1
        self.assertGreater(spawns_total, 200)
        frac4 = spawns_4 / spawns_total
        self.assertGreater(frac4, 0.06, msg=f"P(4) rate {frac4:.4f} suspiciously low")
        self.assertLess(frac4, 0.14, msg=f"P(4) rate {frac4:.4f} suspiciously high")


# ---------------------------------------------------------------------------
# Feature 13: Multi-Scale MIVAT + Wilson 95% CI Evaluator (Tier 2)
# ---------------------------------------------------------------------------

class TestF13MivatEvalT2(unittest.TestCase):
    FEATURE = "F13"

    def test_f13_bva_wilson_ci_endpoints_0_1_and_n1(self) -> None:
        lo0, hi0 = o2048.wilson_ci(0, 100)
        self.assertEqual(lo0, 0.0)
        self.assertGreater(hi0, 0.0)
        self.assertLess(hi0, 0.05)

        lo1, hi1 = o2048.wilson_ci(100, 100)
        self.assertEqual(hi1, 1.0)
        self.assertGreater(lo1, 0.95)
        self.assertLess(lo1, 1.0)

        lo_n1_0, hi_n1_0 = o2048.wilson_ci(0, 1)
        self.assertEqual(lo_n1_0, 0.0)
        self.assertLessEqual(hi_n1_0, 1.0)

        lo_n1_1, hi_n1_1 = o2048.wilson_ci(1, 1)
        self.assertGreaterEqual(lo_n1_1, 0.0)
        self.assertEqual(hi_n1_1, 1.0)

        for bad_s, bad_n in ((0, 0), (-1, 10), (11, 10), (True, 10)):
            with self.assertRaises(ValueError):
                o2048.wilson_ci(bad_s, bad_n)

    def test_f13_bva_mivat_zero_variance_and_n1_degenerate(self) -> None:
        beta0 = o2048.fit_mivat_beta([1.0, 0.0, 1.0, 1.0], [0.25, 0.25, 0.25, 0.25])
        self.assertEqual(beta0, 0.0)

        est1 = o2048.mivat_estimate([1.0], [0.125], beta=2.0)
        self.assertEqual(est1["se"], 0.0)
        self.assertEqual(est1["std"], 0.0)
        self.assertAlmostEqual(est1["mean"], 0.75, places=12)

    def test_f13_negative_mivat_nan_inf_bool_and_bad_prob_sum(self) -> None:
        with self.assertRaises(ValueError):
            o2048.mivat_delta_luck(float("nan"), [1.0], [0.5])
        with self.assertRaises(ValueError):
            o2048.mivat_delta_luck(float("inf"), [1.0], [0.5])
        with self.assertRaises(ValueError):
            o2048.mivat_delta_luck(True, [1.0], [0.5])  # type: ignore[arg-type]
        with self.assertRaises(ValueError):
            o2048.mivat_delta_luck(0.5, [0.5, 0.4], [0.5, 0.5])  # probs sum != 1
        with self.assertRaises(ValueError):
            o2048.mivat_delta_luck(0.5, [-0.1, 1.1], [0.5, 0.5])  # negative prob
        with self.assertRaises(ValueError):
            o2048.mivat_delta_luck(0.5, [0.5, 0.5], [0.5])  # mismatched lengths

    def test_f13_negative_mivat_eval_cli_corrupted_and_missing_vrs(self) -> None:
        script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        torch_py = _require_torch_python(self)
        help_proc = _probe_help([torch_py, str(script)], env=_cpu_env())
        self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
        help_txt = _combined_output(help_proc)
        vrs_flag = _pick_flag(help_txt, ("--vrs", "--replay", "--replays", "--input", "--vrs-path"))

        g = _build_deterministic_terminal_game(303)
        bad_raw = bytearray(codecs.pack_vrs1([g]))
        bad_raw[32 + 32] ^= 0x55  # corrupt CRC32

        with tempfile.TemporaryDirectory() as tmp:
            missing_p = Path(tmp) / "missing.vrs"
            corrupt_p = Path(tmp) / "corrupt.vrs"
            corrupt_p.write_bytes(bytes(bad_raw))
            for target in (missing_p, corrupt_p):
                cmd = [torch_py, str(script)]
                if vrs_flag:
                    cmd.extend([vrs_flag, str(target)])
                else:
                    cmd.append(str(target))
                proc = subprocess.run(cmd, capture_output=True, text=True, timeout=30, env=_cpu_env(), check=False)
                self.assertNotEqual(proc.returncode, 0, msg=f"mivat_eval.py accepted invalid VRS {target}")
                self.assertNotIn("SyntaxError", proc.stderr)
                _assert_not_cli_syntax_error(self, proc, f"mivat_eval.py {target.name}")

    def test_f13_negative_mivat_eval_cli_empty_0_game_vrs(self) -> None:
        script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        torch_py = _require_torch_python(self)
        help_proc = _probe_help([torch_py, str(script)], env=_cpu_env())
        self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
        help_txt = _combined_output(help_proc)
        vrs_flag = _pick_flag(help_txt, ("--vrs", "--replay", "--replays", "--input", "--vrs-path"))
        empty_vrs = codecs.pack_vrs1([])
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "empty.vrs"
            p.write_bytes(empty_vrs)
            cmd = [torch_py, str(script)]
            if vrs_flag:
                cmd.extend([vrs_flag, str(p)])
            else:
                cmd.append(str(p))
            proc = subprocess.run(cmd, capture_output=True, text=True, timeout=30, env=_cpu_env(), check=False)
            self.assertNotEqual(proc.returncode, 0, msg="mivat_eval.py accepted 0-game VRS")
            self.assertNotIn("SyntaxError", proc.stderr)
            _assert_not_cli_syntax_error(self, proc, "mivat_eval.py empty.vrs")

    def test_f13_mivat_unbiasedness_over_arbitrary_value_functions(self) -> None:
        rng = random.Random(2026)
        n_games = 400
        outcomes = []
        luck_sums = []
        for _ in range(n_games):
            b = o2048.board16_to_u64((1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))
            total_l = 0.0
            for ply_i in range(12):
                choices = o2048.spawn_choices(b, p4=0.1)
                probs = [p for _, p in choices]
                # Arbitrary (even non-monotonic) V_hat
                vals = [math.sin(idx * 1.7 + ply_i) + 0.01 * o2048.board_sum(ch) for idx, (ch, _) in enumerate(choices)]
                u = rng.random()
                cdf = 0.0
                chosen_idx = len(choices) - 1
                for idx, p in enumerate(probs):
                    cdf += p
                    if u <= cdf:
                        chosen_idx = idx
                        break
                total_l += o2048.mivat_delta_luck(vals[chosen_idx], probs, vals)
            outcomes.append(1.0 if rng.random() < 0.88 else 0.0)
            luck_sums.append(total_l)

        est = o2048.mivat_estimate(outcomes, luck_sums, beta=1.0)
        l_std = math.sqrt(sum((x - est["luck_mean"]) ** 2 for x in luck_sums) / (n_games - 1))
        l_se = l_std / math.sqrt(n_games)
        self.assertLessEqual(abs(est["luck_mean"]), 5.0 * l_se)


# ---------------------------------------------------------------------------
# Feature 14: Dynamic R4 Excursion Width & VRAM Residency + E2E Hardening (Tier 2)
# ---------------------------------------------------------------------------

class TestF14R4BudgetAndE2EHardeningT2(unittest.TestCase):
    FEATURE = "F14"

    def test_f14_negative_run_e2e_full_missing_targets(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            env = _cpu_env({"ALFAYN_DISK2_ROOT": str(Path(tmp) / "missing_disk2")})
            proc = subprocess.run(
                [sys.executable, str(_THIS_DIR / "run_e2e.py"), "--mode", "full", "--tier", "1"],
                capture_output=True,
                text=True,
                timeout=30,
                env=env,
                check=False,
            )
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn("Missing required targets", proc.stderr)

    def test_f14_negative_run_e2e_require_tier_counts_fails_low_count(self) -> None:
        proc = subprocess.run(
            [
                sys.executable,
                str(_THIS_DIR / "run_e2e.py"),
                "--mode",
                "selfcheck",
                "--require-tier-counts",
                "--filter",
                "__nonexistent_filter_token__",
            ],
            capture_output=True,
            text=True,
            timeout=30,
            env=_cpu_env(),
            check=False,
        )
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("THRESHOLD ERROR", proc.stderr)

    def test_f14_negative_srob_invalid_g_exp_k_req_alignment(self) -> None:
        chunk = codecs.Sro1Chunk(rung_id=255, l1_blocks=1, l2_blocks=1, seed_l1=1, seed_l2=2, f1_words=(1, 2, 3, 4, 5), r2_words=(6, 7))
        valid = codecs.pack_srob([(0, 255, 7, 1, chunk)])
        # 1. Invalid g_exp=5 (expected 6 or 7)
        bad_g = bytearray(valid)
        struct.pack_into("<I", bad_g, 16 + 8, 5)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_g))
        # 2. Invalid k_req=10 (expected 1..9)
        bad_k = bytearray(valid)
        struct.pack_into("<I", bad_k, 16 + 12, 10)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_k))
        # 3. Unaligned byte_offset
        bad_align = bytearray(valid)
        struct.pack_into("<Q", bad_align, 16 + 16, 65)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_align))
        # 4. Entry id != chunk rung_id
        bad_id = bytearray(valid)
        struct.pack_into("<I", bad_id, 16 + 4, 254)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_id))

    def test_f14_negative_vrs1_invalid_p4_and_index_offset(self) -> None:
        g = _build_deterministic_terminal_game(404)
        valid = codecs.pack_vrs1([g])
        # 1. Invalid p4=0.5
        bad_p4 = bytearray(valid)
        struct.pack_into("<II", bad_p4, 16, 1, 2)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_vrs1(bytes(bad_p4))
        # 2. Bad index_offset
        bad_idx = bytearray(valid)
        struct.pack_into("<Q", bad_idx, 24, 32)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_vrs1(bytes(bad_idx))
        # 3. Wrong game offset in trailing index table
        idx_off = codecs.VRS1_FILE_STRUCT.unpack_from(valid, 0)[5]
        bad_tbl = bytearray(valid)
        struct.pack_into("<Q", bad_tbl, idx_off, 40)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_vrs1(bytes(bad_tbl))

        # 4. Bounded _read_vrs1_summary_and_offsets rejects 0-game trailing bytes, bad index_offset, and duplicate offsets
        g2 = _build_deterministic_terminal_game(405)
        two_games = codecs.pack_vrs1([g, g2])
        idx_off_2 = codecs.VRS1_FILE_STRUCT.unpack_from(two_games, 0)[5]
        with tempfile.TemporaryDirectory() as tmp:
            p_empty_garbage = Path(tmp) / "empty_garbage.vrs"
            p_empty_garbage.write_bytes(codecs.pack_vrs1([]) + b"\x00" * 16)
            with self.assertRaises(codecs.CodecError):
                _read_vrs1_summary_and_offsets(p_empty_garbage)

            p_empty_bad_idx = Path(tmp) / "empty_bad_idx.vrs"
            empty_bad = bytearray(codecs.pack_vrs1([]))
            struct.pack_into("<Q", empty_bad, 24, 64)
            p_empty_bad_idx.write_bytes(bytes(empty_bad))
            with self.assertRaises(codecs.CodecError):
                _read_vrs1_summary_and_offsets(p_empty_bad_idx)

            p_dup_off = Path(tmp) / "dup_off.vrs"
            dup_raw = bytearray(two_games)
            struct.pack_into("<QQ", dup_raw, idx_off_2, 32, 32)
            p_dup_off.write_bytes(bytes(dup_raw))
            with self.assertRaises(codecs.CodecError):
                _read_vrs1_summary_and_offsets(p_dup_off)

    def test_f14_all_player_eval_tests_assigned_f9_to_f14_zero_skips(self) -> None:
        loader = unittest.TestLoader()
        t1_cases = run_e2e._discover_pattern(loader, "test_t1_player_eval.py")
        t2_cases = run_e2e._discover_pattern(loader, "test_t2_player_eval.py")
        expected_features = {"F9", "F10", "F11", "F12", "F13", "F14"}

        for tier_name, cases in (("T1", t1_cases), ("T2", t2_cases)):
            counts = {f: 0 for f in expected_features}
            for tc in cases:
                feat = run_e2e._test_feature(tc)
                self.assertIn(feat, expected_features, msg=f"{tier_name} test {tc.id()} has FEATURE={feat!r}")
                counts[feat] += 1
            for feat, cnt in counts.items():
                self.assertGreaterEqual(cnt, 5, msg=f"{tier_name} {feat} has {cnt} < 5 tests")

        # AST check ensures zero @unittest.skip* decorators or .skipTest calls
        for fname in ("test_t1_player_eval.py", "test_t2_player_eval.py"):
            tree = ast.parse((_THIS_DIR / fname).read_text(encoding="utf-8"), filename=fname)
            for node in ast.walk(tree):
                if isinstance(node, ast.Attribute) and node.attr in ("skip", "skipIf", "skipUnless", "skipTest"):
                    self.fail(f"Forbidden skip construct {node.attr!r} found in {fname}:{node.lineno}")

    def test_f14_workspace_hygiene_no_agents_or_stray_artifacts(self) -> None:
        repo_root = target_discovery.get_repo_root()
        self.assertFalse(
            (repo_root / ".agents").exists(),
            msg=f"Workspace hygiene violation: {repo_root / '.agents'} exists",
        )
        stray = [
            p
            for p in _THIS_DIR.iterdir()
            if p.suffix in (".vrs", ".sro", ".vht2", ".bf16")
        ]
        self.assertEqual(stray, [], msg=f"Stray binary artifacts in tests/e2e/: {stray}")


if __name__ == "__main__":
    unittest.main()
