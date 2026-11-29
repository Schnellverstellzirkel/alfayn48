"""Self-check test suite for Alfayn-Omega E2E test infrastructure (CPU-only, 0 VRAM).

Verifies:
1. oracle_2048: 4x4 move/merge/score, e>=16 (65536/131072), D4 closure & min-u64 canon,
   wyrand P(4)~0.1, mix64(30,27,31), quadratic companding, Cole-Hopf LSE + dead-child stability,
   G_hi bijection + dup_mask cascade guard + in_k9_boss, MIVAT zero-mean/SE & Wilson 95% CI,
   max_layer_cap, and out/*.u64 loading.
2. binary_codecs: positive roundtrip & negative/tamper validation for anon/ (meta.txt + U{h}.bin),
   SRO1/SROB, VHT2, SNGP, and VRS1 (including full replay verification & CRC/score/move tampers).
3. target_discovery & run_e2e.py CLI behavior (CPU-only blk_gpu --size probe, selfcheck vs full).
"""

from __future__ import annotations

import json
import math
import os
import random
import struct
import subprocess
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

_THIS_DIR = Path(__file__).resolve().parent
_REPO_ROOT = _THIS_DIR.parents[1]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from tests.e2e import binary_codecs as codecs  # noqa: E402
from tests.e2e import oracle_2048 as o2048  # noqa: E402
from tests.e2e import run_e2e  # noqa: E402
from tests.e2e import target_discovery  # noqa: E402


class TestOracle2048(unittest.TestCase):
    def test_moves_and_non_chaining_merges(self) -> None:
        # [2, 2, 2, 2] -> [4, 4, 0, 0], score=8
        b = o2048.from_rows(
            [[2, 2, 2, 2], [2, 2, 4, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            values_are_tiles=True,
        )
        nb, sc, legal = o2048.move(b, o2048.DIR_LEFT)
        self.assertTrue(legal)
        self.assertEqual(sc, 8 + 4)
        self.assertEqual(
            nb,
            o2048.from_rows(
                [[4, 4, 0, 0], [4, 4, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
                values_are_tiles=True,
            ),
        )

        # Matches src/board.rs::tests::moves exactly
        b2 = o2048.from_rows(
            [[2, 2, 4, 0], [0, 0, 0, 2], [4, 0, 4, 8], [2, 4, 8, 16]],
            values_are_tiles=True,
        )
        b2_u64 = o2048.board16_to_u64(b2)
        l_u64, sl, leg_l = o2048.move_u64(b2_u64, o2048.DIR_LEFT)
        self.assertTrue(leg_l)
        self.assertEqual(sl, 4 + 8)
        self.assertEqual(
            o2048.u64_to_board16(l_u64),
            o2048.from_rows(
                [[4, 4, 0, 0], [2, 0, 0, 0], [8, 8, 0, 0], [2, 4, 8, 16]],
                values_are_tiles=True,
            ),
        )
        u_u64, su, leg_u = o2048.move_u64(b2_u64, o2048.DIR_UP)
        self.assertTrue(leg_u)
        self.assertEqual(su, 8)
        self.assertEqual(
            o2048.u64_to_board16(u_u64),
            o2048.from_rows(
                [[2, 2, 8, 2], [4, 4, 8, 8], [2, 0, 0, 16], [0, 0, 0, 0]],
                values_are_tiles=True,
            ),
        )

        # Illegal move
        locked = o2048.from_rows(
            [[2, 4, 8, 16], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]],
            values_are_tiles=True,
        )
        nb_ill, sc_ill, leg_ill = o2048.move(locked, o2048.DIR_LEFT)
        self.assertFalse(leg_ill)
        self.assertEqual(sc_ill, 0)
        self.assertEqual(nb_ill, locked)

    def test_extended_65536_and_131072_merges(self) -> None:
        # 15 + 15 -> 16 (65536) in extended mode, blocked when max_exp_cap=15
        b = (15, 15, 0, 0) + (0,) * 12
        b_u64 = o2048.board16_to_u64(b)
        self.assertTrue(o2048.can_make_65536(b_u64))

        _, sc_cap, leg_cap = o2048.move(b, o2048.DIR_LEFT, max_exp_cap=15)
        self.assertFalse(leg_cap)
        self.assertEqual(sc_cap, 0)

        nb_ext, sc_ext, leg_ext = o2048.move(b, o2048.DIR_LEFT, max_exp_cap=None)
        self.assertTrue(leg_ext)
        self.assertEqual(sc_ext, 65536)
        self.assertEqual(nb_ext[0], 16)
        self.assertEqual(o2048.max_tile(nb_ext), 65536)
        self.assertEqual(o2048.board_sum(nb_ext), 65536)

        # 16 + 16 -> 17 (131072)
        b17 = (16, 16, 1, 0) + (0,) * 12
        nb17, sc17, leg17 = o2048.move(b17, o2048.DIR_LEFT)
        self.assertTrue(leg17)
        self.assertEqual(sc17, 131072)
        self.assertEqual(nb17[:2], (17, 1))
        self.assertEqual(o2048.max_tile(nb17), 131072)
        with self.assertRaises(ValueError):
            o2048.board16_to_u64(nb17)

    def test_can_make_65536_and_terminal(self) -> None:
        self.assertTrue(o2048.can_make_65536(0x0000_0000_0000_F0F0))
        self.assertFalse(o2048.can_make_65536(0x0000_0000_0000_F1F0))
        self.assertTrue(o2048.can_make_65536(0x000F_0000_000F_0000))
        self.assertFalse(o2048.can_make_65536(0x0000_0000_0000_E0F0))

        # Checkerboard terminal board
        term = o2048.from_rows(
            [[1, 2, 1, 2], [2, 1, 2, 1], [1, 2, 1, 2], [2, 1, 2, 1]]
        )
        self.assertTrue(o2048.is_terminal(term))
        self.assertEqual(o2048.legal_mask(term), 0)

    def test_d4_group_and_min_u64_canon(self) -> None:
        rng = o2048.WyrandRng(42)
        for _ in range(100):
            cells = tuple(rng.below(15) + 1 if rng.below(5) > 0 else 0 for _ in range(16))
            b_u64 = o2048.board16_to_u64(cells)
            imgs = o2048.syms(b_u64)
            self.assertEqual(len(imgs), 8)
            self.assertEqual(o2048.fsym(b_u64, 0), b_u64)
            # Group closure and canonical invariance
            cb = o2048.canon_board(b_u64)
            self.assertEqual(cb, min(imgs))
            for k in range(8):
                img = o2048.fsym(b_u64, k)
                self.assertEqual(o2048.canon_board(img), cb)
                for k2 in range(8):
                    self.assertIn(o2048.fsym(img, k2), imgs)
            # Order-4 rotations k=5, k=6
            r = b_u64
            for _ in range(4):
                r = o2048.fsym(r, 5)
            self.assertEqual(r, b_u64)

            # Extended Board16 canonicalization matches u64 when e <= 15
            cb16 = o2048.canon_board(cells)
            self.assertEqual(o2048.board16_to_u64(cb16), cb)

            # Move mask mapping roundtrip
            lmask = o2048.legal_mask(b_u64)
            if lmask:
                cmask = o2048.canon_move_mask(b_u64, lmask)
                self.assertEqual(cmask, o2048.legal_mask(cb))
                rmask = o2048.map_move_mask_from_canon(b_u64, cmask)
                self.assertEqual(rmask, lmask)

    def test_wyrand_mix64_and_spawn_distribution(self) -> None:
        # Standard SplitMix64 finalizer (shifts 30, 27, 31)
        z = 0x123456789ABCDEF0
        expected = z
        expected = ((expected ^ (expected >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
        expected = ((expected ^ (expected >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
        expected = (expected ^ (expected >> 31)) & 0xFFFFFFFFFFFFFFFF
        self.assertEqual(o2048.mix64(z), expected)

        b0, _ = o2048.new_game_wyrand(12345)
        self.assertEqual(o2048.count_empty(b0), 14)
        self.assertIn(o2048.board_sum(b0), (4, 6, 8))

        # Empirical P(4) ~ 0.1 over 10,000 spawns
        rng = o2048.WyrandRng(9)
        n4 = 0
        n_trials = 10000
        for _ in range(n_trials):
            sb = rng.spawn(0)
            if o2048.board_sum(sb) == 4:
                n4 += 1
        p4_hat = n4 / n_trials
        se = math.sqrt(0.1 * 0.9 / n_trials)
        self.assertLess(abs(p4_hat - 0.1), 5.0 * se)

        choices = o2048.spawn_choices(0, p4=0.1)
        self.assertEqual(len(choices), 32)
        self.assertAlmostEqual(sum(p for _, p in choices), 1.0, places=12)

    def test_quad_companding_and_cole_hopf(self) -> None:
        self.assertEqual(o2048.encode_u8(0.0), 0)
        self.assertEqual(o2048.encode_u8(-0.5), 0)
        self.assertEqual(o2048.encode_u8(1.0), 255)
        self.assertEqual(o2048.encode_u8(1.5), 255)
        with self.assertRaises(ValueError):
            o2048.encode_u8(float("nan"))

        prev = -1.0
        for q in range(256):
            p = o2048.decode_u8(q)
            self.assertGreater(p, prev)
            self.assertEqual(o2048.encode_u8(p), q)
            prev = p
        self.assertEqual(o2048.decode_u8(0), 0.0)
        self.assertEqual(o2048.decode_u8(255), 1.0)
        self.assertAlmostEqual(o2048.decode_u8(254), 1.0 - (1.0 / 255.0) ** 2, places=12)

        self.assertEqual(o2048.q_u8_to_log_survival(0), -30.0)
        self.assertEqual(o2048.q_u8_to_log_survival(255), 0.0)
        self.assertAlmostEqual(
            o2048.q_u8_to_log_survival(1),
            math.log(1.0 - (254.0 / 255.0) ** 2),
            places=10,
        )

        # Cole-Hopf LSE with dead child (-inf) and all-dead children
        lse = o2048.cole_hopf_chance_backup([0.9, 0.1], [0.0, float("-inf")])
        self.assertAlmostEqual(lse, math.log(0.9), places=12)
        lse_all_dead = o2048.cole_hopf_chance_backup(
            [0.5, 0.5], [float("-inf"), float("-inf")]
        )
        self.assertEqual(lse_all_dead, -30.0)

    def test_highest_gap_gauge_bijection_and_guards(self) -> None:
        # 1. All 8 carries (49152 .. 65408): missing exponent in 7..14
        for gap in range(7, 15):
            exps = [15] + [e for e in range(7, 15) if e != gap] + [1, 2, 1, 0, 0, 0, 0, 0]
            b = tuple(exps[:16])
            mapped, in_k9, g_max = o2048.apply_highest_gap_gauge(b)
            self.assertFalse(in_k9)
            self.assertEqual(g_max, gap)
            self.assertLessEqual(max(mapped), 14)
            self.assertEqual(o2048.invert_highest_gap_gauge(mapped, g_max), b)
            # {2, 4} small tiles remain untouched
            self.assertEqual(mapped[8:], b[8:])

        # 2. K=9 final boss: all 7..15 present once each
        k9_board = tuple([15, 14, 13, 12, 11, 10, 9, 8, 7, 1, 2, 0, 0, 0, 0, 0])
        mapped_k9, in_k9, g_k9 = o2048.apply_highest_gap_gauge(k9_board)
        self.assertTrue(in_k9)
        self.assertIsNone(g_k9)
        self.assertEqual(mapped_k9, k9_board)

        # 3. Cascade guard: duplicate 16384 (14) above missing 8192 (13)
        dup_above = (15, 14, 14, 12, 11, 10, 9, 8, 7, 0, 0, 0, 0, 0, 0, 0)
        mapped_da, in_k9_da, g_da = o2048.apply_highest_gap_gauge(dup_above)
        self.assertFalse(in_k9_da)
        self.assertIsNone(g_da)
        self.assertEqual(mapped_da, dup_above)

        # 4. Duplicate below gap (e=10) still shifts cleanly
        dup_below = (15, 14, 12, 10, 10, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        mapped_db, in_k9_db, g_db = o2048.apply_highest_gap_gauge(dup_below)
        self.assertFalse(in_k9_db)
        self.assertEqual(g_db, 13)
        self.assertEqual(mapped_db[:5], (14, 13, 12, 10, 10))
        self.assertEqual(o2048.invert_highest_gap_gauge(mapped_db, g_db), dup_below)

        # 5. e >= 16 explicit handling (never truncated to 4 bits)
        b65k = (16, 14, 13, 0) + (0,) * 12
        mapped_65k, in_k9_65k, g_65k = o2048.apply_highest_gap_gauge(b65k)
        self.assertFalse(in_k9_65k)
        self.assertIsNone(g_65k)
        self.assertEqual(mapped_65k, b65k)

    def test_mivat_wilson_and_u64_fixtures(self) -> None:
        # Exact zero-mean Delta_luck across spawn_choices for arbitrary V_hat
        afterstate = (14, 13, 12, 11, 10, 9, 8, 7, 0, 0, 0, 0, 0, 0, 0, 0)
        choices = o2048.spawn_choices(afterstate)
        probs = [p for _, p in choices]
        vals = [math.sin(i + 1) * 0.37 + 0.5 for i in range(len(choices))]
        mean_luck = sum(p * o2048.mivat_delta_luck(v, probs, vals) for p, v in zip(probs, vals))
        self.assertAlmostEqual(mean_luck, 0.0, places=12)

        # Variance reduction with correlated control variate
        rng = random.Random(7)
        luck_sums = [rng.gauss(0.0, 0.2) for _ in range(2000)]
        outcomes = [0.88 + 0.9 * l + rng.gauss(0.0, 0.05) for l in luck_sums]
        beta = o2048.fit_mivat_beta(outcomes, luck_sums)
        est = o2048.mivat_estimate(outcomes, luck_sums, beta=beta)
        self.assertLess(est["se"], est["raw_se"] * 0.4)
        self.assertAlmostEqual(est["mean"], 0.88, delta=4.0 * est["se"])

        # Wilson 95% CI on published live WR 1315/1500 -> [0.8591, 0.8924]
        lo, hi = o2048.wilson_ci(1315, 1500)
        self.assertAlmostEqual(lo, 0.8591, delta=5e-4)
        self.assertAlmostEqual(hi, 0.8924, delta=5e-4)
        self.assertEqual(o2048.wilson_ci(0, 100)[0], 0.0)
        self.assertEqual(o2048.wilson_ci(100, 100)[1], 1.0)

        # max_layer_cap
        self.assertEqual(o2048.max_layer_cap(0), 0)
        self.assertEqual(o2048.max_layer_cap(4), math.ceil(4 * 1.1 + 3.72 * math.sqrt(0.36)))

        # Read real out/*.u64 fixtures
        for rel, min_sum in (
            ("out/d8_late_32512.u64", 32512),
            ("out/f94_late_32256.u64", 32256),
        ):
            p = _REPO_ROOT / rel
            boards = o2048.load_u64_boards(p, limit=16)
            self.assertEqual(len(boards), 16)
            for b in boards:
                self.assertEqual(o2048.max_exp(b), 14)
                self.assertGreaterEqual(o2048.board_sum(b), min_sum)

    def test_mivat_validation_and_bool_guards(self) -> None:
        # mivat_delta_luck must reject negative, NaN, inf probabilities and non-finite values
        for bad_probs, bad_vals in (
            ([1.5, -0.5], [1.0, 0.0]),
            ([float("nan"), 1.0], [1.0, 0.0]),
            ([float("inf"), 0.0], [1.0, 0.0]),
            ([0.5, 0.5], [float("nan"), 0.0]),
            ([0.5, 0.5], [float("-inf"), 0.0]),
            ([True, False], [1.0, 0.0]),
            ([0.5, 0.5], [True, 0.0]),
        ):
            with self.assertRaises(ValueError):
                o2048.mivat_delta_luck(0.5, bad_probs, bad_vals)

        for bad_v in (float("nan"), float("inf"), float("-inf"), True):
            with self.assertRaises(ValueError):
                o2048.mivat_delta_luck(bad_v, [0.5, 0.5], [1.0, 0.0])

        # bool-as-int guards across integer/numeric validators
        for fn, args in (
            (o2048.decode_u8, (True,)),
            (o2048.decode_u8, (False,)),
            (o2048.q_u8_to_log_survival, (False,)),
            (o2048.q_u8_to_log_survival, (True,)),
            (o2048.encode_u8, (True,)),
            (o2048.prob_to_log_survival, (False,)),
            (o2048.u64_to_board16, (True,)),
            (o2048.board16_to_u64, ((True,) + (0,) * 15,)),
            (o2048.fsym, (0, True)),
            (o2048.fsym, (True, 0)),
            (o2048.move, (0, True)),
            (o2048.move, (True, 0)),
            (o2048.max_layer_cap, (True,)),
            (o2048.wilson_ci, (True, 10)),
            (o2048.wilson_ci, (1, True)),
            (o2048.invert_highest_gap_gauge, (0, True)),
        ):
            with self.assertRaises(ValueError, msg=f"{fn.__name__}{args}"):
                fn(*args)


class TestBinaryCodecs(unittest.TestCase):
    def test_anon_atlas_meta_and_layers(self) -> None:
        # Exact match with blk_gpu 6 9 --sym --u8 --size (410,104,775 states)
        lengths = codecs.blk_layer_lengths(6, 9)
        self.assertEqual(len(lengths) - 1, 112)
        self.assertEqual(sum(lengths[1:]) * 1465, 410_104_775)

        # Parse positional --maskout meta.txt (without requiring quad_u8) and kv --v8out meta.txt
        pos_meta = codecs.parse_anon_meta("4 6 9 1 1465 0.0002\n007f,00bf\n", require_quad_u8=False)
        self.assertEqual((pos_meta.g, pos_meta.k, pos_meta.nl, pos_meta.usesym), (6, 9, 1465, True))
        with self.assertRaises(codecs.CodecError):
            codecs.parse_anon_meta("4 6 9 1 1465 0.0002\n007f\n", require_quad_u8=True)

        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "free7_test"
            nl = 1465
            u1 = bytes([o2048.encode_u8(0.5)] * (lengths[1] * nl))
            codecs.write_anon_dir(d, 6, 9, nl, True, {1: u1})
            meta, checked = codecs.validate_anon_dir(d, sample_hs=[1])
            self.assertEqual(meta.compand, "quad_u8")
            self.assertEqual(checked[1], lengths[1] * nl)
            q, p = codecs.read_anon_value(u1, 0, 0, nl)
            self.assertEqual(q, o2048.encode_u8(0.5))
            self.assertAlmostEqual(p, o2048.decode_u8(q), places=12)

            # Negative path: truncated U1.bin
            (d / "U1.bin").write_bytes(u1[:-1])
            with self.assertRaises(codecs.CodecError):
                codecs.validate_anon_dir(d, sample_hs=[1])

        # Negative paths for parse_anon_meta (kv & positional)
        for bad_meta in (
            "rows=4\ng=6\nk=9\nnl=1465\nusesym=1\nhmax=abc\ncompand=quad_u8\n",
            "rows=4\ng=6\nk=9\nnl=1465\nusesym=1\nh_start=abc\ncompand=quad_u8\n",
            "rows=4\ng=6\nk=9\nnl=-5\nusesym=1\ncompand=quad_u8\n",
            "rows=4\ng=6\nk=9\nnl=0\nusesym=1\ncompand=quad_u8\n",
            "rows=4\ng=2\nk=9\nnl=1465\nusesym=1\ncompand=quad_u8\n",
            "rows=4\ng=6\nk=0\nnl=1465\nusesym=1\ncompand=quad_u8\n",
            "rows=4\ng=6\nk=9\nnl=1465\nusesym=1\nh_start=-1\ncompand=quad_u8\n",
            "rows=4\ng=6\nk=9\nnl=1465\nusesym=1\nh_start=999\ncompand=quad_u8\n",
            "4 6 9 1 1465 badfloat\n007f\n",
            "4 6 9 1 0 0.0002\n007f\n",
            "4 6 9 1 1465 0.0002\nhmax=notint\n",
            "4 6 9 1 1465 0.0002\nh_start=999\n",
        ):
            with self.assertRaises(codecs.CodecError, msg=bad_meta):
                codecs.parse_anon_meta(bad_meta, require_quad_u8=False)

    def test_sro1_and_srob_roundtrip_and_negatives(self) -> None:
        c1 = codecs.Sro1Chunk(
            rung_id=254,
            l1_blocks=2,
            l2_blocks=3,
            seed_l1=0x1111222233334444,
            seed_l2=0x5555666677778888,
            f1_words=tuple(range(10)),
            r2_words=tuple(range(6)),
        )
        raw1 = codecs.pack_sro1(c1, align64=True)
        self.assertEqual(len(raw1) % 64, 0)
        self.assertEqual(codecs.unpack_sro1(raw1, allow_unpadded=False), c1)

        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sro1(b"BAD!" + raw1[4:])

        c2 = codecs.Sro1Chunk(
            rung_id=65408,
            l1_blocks=1,
            l2_blocks=1,
            seed_l1=1,
            seed_l2=2,
            f1_words=(1, 2, 3, 4, 5),
            r2_words=(6, 7),
        )
        bundle_bytes = codecs.pack_srob([(0, 254, 7, 7, c1), (3, 65408, 7, 9, c2)])
        bundle = codecs.unpack_srob(bundle_bytes)
        self.assertEqual(len(bundle.entries), 2)
        self.assertEqual(bundle.entries[0].byte_offset % 64, 0)
        self.assertEqual(bundle.entries[1].chunk, c2)

        # Negative: unaligned byte_offset
        bad = bytearray(bundle_bytes)
        struct.pack_into("<Q", bad, 16 + 16, bundle.entries[0].byte_offset + 1)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad))

        # Negative: entry.id != chunk.rung_id when parse_chunks=True
        bad_id = bytearray(bundle_bytes)
        struct.pack_into("<I", bad_id, 16 + 4, 999)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_id), parse_chunks=True)

        # Negative: pack_sro1 / pack_srob malformed inputs raise CodecError (not struct.error)
        with self.assertRaises(codecs.CodecError):
            codecs.pack_sro1(codecs.Sro1Chunk(rung_id=-1, l1_blocks=0, l2_blocks=0, seed_l1=0, seed_l2=0, f1_words=(), r2_words=()))
        with self.assertRaises(codecs.CodecError):
            codecs.pack_sro1(codecs.Sro1Chunk(rung_id=1, l1_blocks=0, l2_blocks=1, seed_l1=0, seed_l2=0, f1_words=(), r2_words=(-1, 0)))
        with self.assertRaises(codecs.CodecError):
            codecs.pack_srob([(0, -1, 7, 7, c1)])
        with self.assertRaises(codecs.CodecError):
            codecs.pack_srob([(True, 254, 7, 7, c1)])

    def test_vht2_roundtrip_d4_and_negatives(self) -> None:
        b1 = o2048.board16_to_u64((14, 13, 12, 11, 10, 9, 8, 7, 1, 2, 0, 0, 0, 0, 0, 0))
        b2 = (14, 13, 12, 11, 10, 9, 8, 7, 2, 1, 0, 0, 0, 0, 0, 0)  # Board16 tuple key
        q1, m1 = 240, 0b0011
        q2, m2 = 128, 0b0100
        raw = codecs.pack_vht2({b1: (q1, m1), b2: (q2, m2)}, num_slots=16)
        tbl = codecs.Vht2Table.from_bytes(raw)

        # Lookup succeeds across all 8 D4 symmetries
        for k in range(8):
            res = tbl.lookup(o2048.fsym(b1, k))
            self.assertIsNotNone(res)
            assert res is not None
            self.assertEqual(res[0], q1)
            self.assertEqual(res[1], m1)
            self.assertAlmostEqual(res[2], o2048.q_u8_to_log_survival(q1), places=12)
        res2 = tbl.lookup(b2)
        self.assertIsNotNone(res2)
        assert res2 is not None
        self.assertEqual(res2[:2], (q2, m2))

        self.assertIsNone(tbl.lookup(0x1234))

        # Context manager closes mmap deterministically
        with tempfile.TemporaryDirectory() as tmp:
            vpath = Path(tmp) / "test.vht2"
            vpath.write_bytes(raw)
            with codecs.Vht2Table.open(vpath) as mtbl:
                self.assertEqual(mtbl.lookup(b1)[:2], (q1, m1))
                buf_ref = mtbl._buf
            self.assertTrue(buf_ref.closed)

        # Negative: non-power-of-2 num_slots
        bad = bytearray(raw)
        struct.pack_into("<Q", bad, 8, 12)
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(bytes(bad))

        # Negative: pack_vht2 invalid board keys / values raise CodecError (not AssertionError/ValueError)
        for bad_entries in (
            {(16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0): (10, 1)},
            {(1, 2, 3): (10, 1)},
            {True: (10, 1)},
            {b1: (True, 1)},
            {b1: (10, True)},
        ):
            with self.assertRaises(codecs.CodecError):
                codecs.pack_vht2(bad_entries, num_slots=16)

    def test_sngp_roundtrip_and_negatives(self) -> None:
        self.assertEqual(codecs.SNGP_TENSOR_STRUCT.size, 64)

        raw = codecs.pack_sngp(
            lin_bits=21,
            emb_dim=64,
            mlp_dim=128,
            mlp_layers=4,
            tensors={
                "tup.weight": ((2, 4), [0x3F80] * 8),
                "head.bias": ((4,), [0x0000, 0x3C00, 0x4000, 0x4200]),
            },
        )
        parsed = codecs.unpack_sngp(raw)
        self.assertEqual(parsed.lin_bits, 21)
        self.assertEqual(len(parsed.tensors), 2)
        self.assertEqual(parsed.tensors[0].bf16_u16, (0x3F80,) * 8)

        # Negative 1: odd byte_len for bf16 (computed programmatically from struct sizes)
        bad_odd = bytearray(raw)
        byte_len_off = codecs.SNGP_HEADER_STRUCT.size + codecs.SNGP_TENSOR_STRUCT.size - 8
        struct.pack_into("<Q", bad_odd, byte_len_off, 15)
        with self.assertRaises(codecs.CodecError) as ctx_odd:
            codecs.unpack_sngp(bytes(bad_odd))
        self.assertIn("odd byte_len", str(ctx_odd.exception))

        # Negative 2: invalid UTF-8 tensor name -> CodecError (not UnicodeDecodeError)
        bad_utf8 = bytearray(raw)
        bad_utf8[32:36] = b"\xff\xfe\xfd\x00"
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(bad_utf8))

        # Negative 3: duplicate tensor names -> CodecError
        bad_dup = bytearray(raw)
        bad_dup[32 + 64 : 32 + 64 + 28] = b"tup.weight".ljust(28, b"\x00")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(bad_dup))

        # Negative 4: non-zero unused shape dim (tensor 1 has ndim=1; set s1=999)
        bad_dim = bytearray(raw)
        struct.pack_into("<I", bad_dim, 32 + 64 + 28 + 4 + 4, 999)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_sngp(bytes(bad_dim))

        # Negative 5: pack_sngp malformed inputs raise CodecError (not struct.error)
        with self.assertRaises(codecs.CodecError):
            codecs.pack_sngp(lin_bits=21, emb_dim=64, mlp_dim=128, mlp_layers=4, tensors={"x" * 29: ((1,), [0])})
        with self.assertRaises(codecs.CodecError):
            codecs.pack_sngp(lin_bits=21, emb_dim=64, mlp_dim=128, mlp_layers=4, tensors={"w": ((1,), [70000])})
        with self.assertRaises(codecs.CodecError):
            codecs.pack_sngp(lin_bits=21, emb_dim=64, mlp_dim=128, mlp_layers=4, tensors={"w": ((1,), [-1])})
        with self.assertRaises(codecs.CodecError):
            codecs.pack_sngp(lin_bits=True, emb_dim=64, mlp_dim=128, mlp_layers=4, tensors={"w": ((1,), [0])})

    def test_vrs1_replay_verification_and_negatives(self) -> None:
        # Build a valid synthetic game reaching 65536 (15+15 -> 16) and ending terminal
        # Construct an almost-full board with two 32768 tiles that merge on LEFT,
        # then a spawn fills the last cell making it terminal.
        init_cells = [
            15, 15, 1, 2,
            3, 4, 5, 6,
            7, 8, 9, 10,
            11, 12, 13, 14,
        ]
        init_b0 = o2048.board16_to_u64(init_cells)
        nb, sc, leg = o2048.move(init_b0, o2048.DIR_LEFT, max_exp_cap=None)
        self.assertTrue(leg)
        self.assertEqual(sc, 65536)
        # After LEFT on row 0: [16, 1, 2, 0]; spawn cell 3 with 4 (exp=2) -> terminal
        # Wait: check if row 0 [16, 1, 2, 2] can merge RIGHT/LEFT! Use exp=1 (2) so row 0=[16,1,2,1]
        # Let's check vertical matches: col 3 has [1, 6, 10, 14] -> distinct!
        ply = codecs.VrsPly(direction=o2048.DIR_LEFT, spawn_cell=3, spawn_val_is4=0)
        g1 = codecs.VrsGame(
            seed=99,
            init_b0=init_b0,
            final_score=65536,
            max_tile=65536,
            plies=(ply,),
        )
        raw = codecs.pack_vrs1([g1])
        rep = codecs.verify_vrs_archive(raw, require_terminal=True)
        self.assertEqual(rep.num_games, 1)
        self.assertEqual(rep.reached_32768, 1)
        self.assertEqual(rep.reached_65536, 1)
        self.assertEqual(rep.mean_score, 65536.0)

        # Also verify crc_include_header=True tolerance
        raw_hdr_crc = codecs.pack_vrs1([g1], crc_include_header=True)
        rep2 = codecs.verify_vrs_archive(raw_hdr_crc, require_terminal=True)
        self.assertEqual(rep2.reached_65536, 1)

        # Negative 1: corrupted CRC32
        bad_crc = bytearray(raw)
        bad_crc[32 + 32] ^= 0xFF
        with self.assertRaises(codecs.CodecError):
            codecs.verify_vrs_archive(bytes(bad_crc))

        # Negative 2: illegal move
        g_illegal = codecs.VrsGame(
            seed=99,
            init_b0=init_b0,
            final_score=0,
            max_tile=32768,
            plies=(codecs.VrsPly(direction=o2048.DIR_UP, spawn_cell=0, spawn_val_is4=0),),
        )
        with self.assertRaises(codecs.CodecError):
            codecs.verify_vrs_archive(codecs.pack_vrs1([g_illegal]), require_terminal=False)

        # Negative 3: spawn on occupied cell
        g_occ = codecs.VrsGame(
            seed=99,
            init_b0=init_b0,
            final_score=65536,
            max_tile=65536,
            plies=(codecs.VrsPly(direction=o2048.DIR_LEFT, spawn_cell=0, spawn_val_is4=0),),
        )
        with self.assertRaises(codecs.CodecError):
            codecs.verify_vrs_archive(codecs.pack_vrs1([g_occ]), require_terminal=False)

        # Negative 4: wrong final_score
        g_bad_score = codecs.VrsGame(
            seed=99,
            init_b0=init_b0,
            final_score=12345,
            max_tile=65536,
            plies=(ply,),
        )
        with self.assertRaises(codecs.CodecError):
            codecs.verify_vrs_archive(codecs.pack_vrs1([g_bad_score]), require_terminal=True)

        # Positive 5: full deterministic wyrand game replay (verify_wyrand=True)
        seed = 777
        b_cur, rng = o2048.new_game_wyrand(seed)
        init_wyrand = b_cur
        plies_w: list[codecs.VrsPly] = []
        score_w = 0
        for _ in range(25):
            lmask = o2048.legal_mask(b_cur)
            if lmask == 0:
                break
            d = next(dd for dd in range(4) if (lmask >> dd) & 1)
            nb, msc, _ = o2048.move(b_cur, d, max_exp_cap=None)
            score_w += msc
            empties = o2048.empty_cells(nb)
            r = rng.next_u64()
            k = ((r >> 32) * len(empties)) >> 32
            cell = empties[k]
            is4 = 1 if (r & 0xFFFF) < o2048.P4_NUMER else 0
            cells = list(nb)
            cells[cell] = 2 if is4 else 1
            b_cur = o2048.board16_to_u64(cells)
            plies_w.append(codecs.VrsPly(direction=d, spawn_cell=cell, spawn_val_is4=is4))
        gw = codecs.VrsGame(
            seed=seed,
            init_b0=init_wyrand,
            final_score=score_w,
            max_tile=o2048.max_tile(b_cur),
            plies=tuple(plies_w),
        )
        raw_w = codecs.pack_vrs1([gw])
        rep_w = codecs.verify_vrs_archive(raw_w, require_terminal=False, verify_wyrand=True)
        self.assertEqual(rep_w.total_plies, len(plies_w))
        # Negative 5: wrong seed fails verify_wyrand=True
        gw_bad_seed = codecs.VrsGame(
            seed=seed + 1,
            init_b0=init_wyrand,
            final_score=score_w,
            max_tile=o2048.max_tile(b_cur),
            plies=tuple(plies_w),
        )
        with self.assertRaises(codecs.CodecError):
            codecs.verify_vrs_archive(
                codecs.pack_vrs1([gw_bad_seed]), require_terminal=False, verify_wyrand=True
            )

        # Positive 6: VRS1 p4_numer=1, p4_denom=10 with verify_wyrand=True (seed=5 -> low16=1101 -> tile 4)
        for p4_n, p4_d in ((1, 10), (1000, 10000)):
            b_10, rng_10 = o2048.new_game_wyrand(5)
            init_10 = b_10
            lmask_10 = o2048.legal_mask(b_10)
            d_10 = next(dd for dd in range(4) if (lmask_10 >> dd) & 1)
            nb_10, sc_10, _ = o2048.move(b_10, d_10, max_exp_cap=None)
            empties_10 = o2048.empty_cells(nb_10)
            r_10 = rng_10.next_u64()
            self.assertEqual(r_10 & 0xFFFF, 1101)
            cell_10 = empties_10[((r_10 >> 32) * len(empties_10)) >> 32]
            cells_10 = list(nb_10)
            cells_10[cell_10] = 2  # 4-tile because 1101 * 10 < 65536
            b_end_10 = o2048.board16_to_u64(cells_10)
            g_10 = codecs.VrsGame(
                seed=5,
                init_b0=init_10,
                final_score=sc_10,
                max_tile=o2048.max_tile(b_end_10),
                plies=(codecs.VrsPly(direction=d_10, spawn_cell=cell_10, spawn_val_is4=1),),
            )
            raw_10 = codecs.pack_vrs1([g_10], p4_numer=p4_n, p4_denom=p4_d)
            rep_10 = codecs.verify_vrs_archive(raw_10, require_terminal=False, verify_wyrand=True)
            self.assertEqual(rep_10.total_plies, 1)

            # Wrong spawn_val_is4=0 must fail under p4=1/10
            cells_10_bad = list(nb_10)
            cells_10_bad[cell_10] = 1
            g_10_bad = codecs.VrsGame(
                seed=5,
                init_b0=init_10,
                final_score=sc_10,
                max_tile=o2048.max_tile(cells_10_bad),
                plies=(codecs.VrsPly(direction=d_10, spawn_cell=cell_10, spawn_val_is4=0),),
            )
            with self.assertRaises(codecs.CodecError):
                codecs.verify_vrs_archive(
                    codecs.pack_vrs1([g_10_bad], p4_numer=p4_n, p4_denom=p4_d),
                    require_terminal=False,
                    verify_wyrand=True,
                )

        # Negative 6: pack_vrs1 malformed inputs raise CodecError (not struct.error)
        with self.assertRaises(codecs.CodecError):
            codecs.pack_vrs1([codecs.VrsGame(seed=-1, init_b0=0, final_score=0, max_tile=0, plies=())])
        with self.assertRaises(codecs.CodecError):
            codecs.pack_vrs1([codecs.VrsGame(seed=0, init_b0=0, final_score=0, max_tile=1 << 40, plies=())])
        with self.assertRaises(codecs.CodecError):
            codecs.pack_vrs1([codecs.VrsGame(seed=0, init_b0=0, final_score=0, max_tile=0, plies=(codecs.VrsPly(direction=False, spawn_cell=0, spawn_val_is4=0),))])

    def test_hardened_anon_bounds_file_seek_and_utf8(self) -> None:
        lengths = codecs.blk_layer_lengths(3, 12)
        nl = 4
        row0 = bytes([10, 20, 30, 40])
        row1 = bytes([50, 60, 70, 80])
        layer = row0 + row1 + bytes(max(0, lengths[1] * nl - 8))

        # Positive in-memory & file-based reads
        q, p = codecs.read_anon_value(layer, 1, 2, nl)
        self.assertEqual(q, 70)
        self.assertAlmostEqual(p, o2048.decode_u8(70), places=12)

        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "anon_hardened"
            codecs.write_anon_dir(d, 3, 12, nl, True, {1: layer})
            u1_path = d / "U1.bin"
            qf, pf = codecs.read_anon_value_from_file(u1_path, 1, 2, nl)
            self.assertEqual(qf, q)
            self.assertEqual(pf, p)

            # Negative bounds / bool checks on both read_anon_value and read_anon_value_from_file
            bad_args = [
                (-1, nl, nl),     # p=-1, l=nl would alias idx=0 without strict checks
                (0, nl, nl),      # l >= nl wraps into p=1 without strict check
                (1, -1, nl),      # negative l
                (0, 0, 0),        # nl <= 0
                (0, 0, -4),       # negative nl
                (True, 0, nl),    # bool p
                (0, False, nl),   # bool l
                (0, 0, True),     # bool nl
                (lengths[1], 0, nl),  # OOB offset
            ]
            for bp, bl, bnl in bad_args:
                with self.assertRaises(codecs.CodecError, msg=f"read_anon_value({bp!r},{bl!r},{bnl!r})"):
                    codecs.read_anon_value(layer, bp, bl, bnl)  # type: ignore[arg-type]
                with self.assertRaises(codecs.CodecError, msg=f"read_anon_value_from_file({bp!r},{bl!r},{bnl!r})"):
                    codecs.read_anon_value_from_file(u1_path, bp, bl, bnl)  # type: ignore[arg-type]

            with self.assertRaises(codecs.CodecError):
                codecs.read_anon_value_from_file(d / "U999.bin", 0, 0, nl)

            # Corrupt UTF-8 meta.txt raises CodecError (not UnicodeDecodeError)
            (d / "meta.txt").write_bytes(b"\xff\xfe\xfd\x00rows=4\n")
            with self.assertRaises(codecs.CodecError):
                codecs.validate_anon_dir(d)

    def test_hardened_srob_open_inspect_and_pack_checks(self) -> None:
        c1 = codecs.Sro1Chunk(254, 1, 1, 11, 22, (1, 2, 3, 4, 5), (6, 7))
        c2 = codecs.Sro1Chunk(255, 2, 1, 33, 44, tuple(range(10)), (8, 9))

        # pack_srob must reject entry_id != chunk.rung_id
        with self.assertRaises(codecs.CodecError):
            codecs.pack_srob([(0, 253, 7, 7, c1)])

        raw = codecs.pack_srob([(0, 254, 7, 7, c1), (0, 255, 7, 7, c2)])
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "bundle.sro"
            p.write_bytes(raw)

            bundle_meta, sro1_hdrs = codecs.inspect_srob_header(p)
            self.assertEqual(len(bundle_meta.entries), 2)
            self.assertIsNone(bundle_meta.entries[0].chunk)
            self.assertEqual(sro1_hdrs[0].rung_id, 254)
            self.assertEqual(sro1_hdrs[1].l1_blocks, 2)

            with codecs.SrobBundle.open(p) as b_lazy:
                self.assertIsNone(b_lazy.entries[0].chunk)
                self.assertEqual(b_lazy.entries[1].id, 255)

            b_full = codecs.SrobBundle.open(p, parse_chunks=True)
            self.assertEqual(b_full.entries[0].chunk, c1)
            self.assertEqual(b_full.entries[1].chunk, c2)

            # Negative: huge num_entries exceeding fsize fails pre-allocation guard
            bad_n = bytearray(raw)
            struct.pack_into("<I", bad_n, 8, 0x7FFFFFFF)
            p_bad_n = Path(tmp) / "bad_n.sro"
            p_bad_n.write_bytes(bytes(bad_n))
            with self.assertRaises(codecs.CodecError):
                codecs.inspect_srob_header(p_bad_n)

            # Negative: entry.id != SRO1 chunk.rung_id detected by inspect_srob_header
            bad_rung = bytearray(raw)
            struct.pack_into("<I", bad_rung, bundle_meta.entries[0].byte_offset + 4, 123)
            p_bad_rung = Path(tmp) / "bad_rung.sro"
            p_bad_rung.write_bytes(bytes(bad_rung))
            with self.assertRaises(codecs.CodecError):
                codecs.SrobBundle.open(p_bad_rung)

            # Negative: byte_len inconsistent with SRO1 l1_blocks/l2_blocks
            bad_len = bytearray(raw)
            struct.pack_into("<Q", bad_len, 16 + 24, 40)  # less than u_len=96
            p_bad_len = Path(tmp) / "bad_len.sro"
            p_bad_len.write_bytes(bytes(bad_len))
            with self.assertRaises(codecs.CodecError):
                codecs.inspect_srob_header(p_bad_len)

    def test_hardened_sngp_nul_and_bf16_helpers(self) -> None:
        # Embedded NUL in tensor name must raise CodecError
        for bad_name in ("layer\x00evil", "\x00head", "a\x00"):
            with self.assertRaises(codecs.CodecError, msg=repr(bad_name)):
                codecs.pack_sngp(
                    lin_bits=21,
                    emb_dim=32,
                    mlp_dim=64,
                    mlp_layers=4,
                    tensors={bad_name: ((1,), [0x3F80])},
                )

        # bf16_u16_to_f32 / f32_to_bf16_u16 positive & edge cases
        for val in (-30.0, -1.5, -0.0, 0.0, 1.0, 3.25, 65536.0):
            u16 = codecs.f32_to_bf16_u16(val)
            rt = codecs.bf16_u16_to_f32(u16)
            if val == 0.0:
                self.assertEqual(rt, 0.0)
                self.assertEqual(math.copysign(1.0, rt), math.copysign(1.0, val))
            else:
                self.assertLessEqual(abs(rt - val) / abs(val), 2.0 ** -7)

        # RNE tie-to-even test: 1.0 + 2^-8 (0x3F808000 -> even LSB=0 -> 0x3F80) vs 1.0 + 3*2^-8 (0x3F818000 -> odd LSB=1 -> 0x3F82)
        even_tie = struct.unpack("<f", struct.pack("<I", 0x3F808000))[0]
        odd_tie = struct.unpack("<f", struct.pack("<I", 0x3F818000))[0]
        self.assertEqual(codecs.f32_to_bf16_u16(even_tie), 0x3F80)
        self.assertEqual(codecs.f32_to_bf16_u16(odd_tie), 0x3F82)

        self.assertEqual(codecs.f32_to_bf16_u16(float("inf")), 0x7F80)
        self.assertEqual(codecs.f32_to_bf16_u16(float("-inf")), 0xFF80)
        self.assertTrue(math.isinf(codecs.bf16_u16_to_f32(0x7F80)))
        nan_u16 = codecs.f32_to_bf16_u16(float("nan"))
        self.assertNotEqual(nan_u16 & 0x0040, 0)
        self.assertTrue(math.isnan(codecs.bf16_u16_to_f32(nan_u16)))

        for bad in (True, False, "1.0", 1e45):
            with self.assertRaises(codecs.CodecError, msg=repr(bad)):
                codecs.f32_to_bf16_u16(bad)  # type: ignore[arg-type]
        for bad_u16 in (-1, 65536, True, "0"):
            with self.assertRaises(codecs.CodecError, msg=repr(bad_u16)):
                codecs.bf16_u16_to_f32(bad_u16)  # type: ignore[arg-type]

    def test_hardened_streaming_vrs1_headers_games_and_negatives(self) -> None:
        # Build 2 valid deterministic terminal games
        games_in = []
        for seed in (101, 202):
            b_u64, rng = o2048.new_game_wyrand(seed)
            init_b0 = b_u64
            board: o2048.Board16 = o2048.u64_to_board16(b_u64)
            plies: list[codecs.VrsPly] = []
            score = 0
            while True:
                lmask = o2048.legal_mask(board, max_exp_cap=None)
                if lmask == 0:
                    break
                d = next(dd for dd in range(4) if (lmask >> dd) & 1)
                nb, msc, _ = o2048.move(board, d, max_exp_cap=None)
                score += msc
                empties = o2048.empty_cells(nb)
                r = rng.next_u64()
                cell = empties[((r >> 32) * len(empties)) >> 32]
                is4 = 1 if (r & 0xFFFF) < o2048.P4_NUMER else 0
                cells = list(nb)
                cells[cell] = 2 if is4 else 1
                board = tuple(cells)
                plies.append(codecs.VrsPly(direction=d, spawn_cell=cell, spawn_val_is4=is4))
            games_in.append(
                codecs.VrsGame(
                    seed=seed,
                    init_b0=init_b0,
                    final_score=score,
                    max_tile=o2048.max_tile(board),
                    plies=tuple(plies),
                )
            )

        raw = codecs.pack_vrs1(games_in)
        with tempfile.TemporaryDirectory() as tmp:
            vpath = Path(tmp) / "stream.vrs"
            vpath.write_bytes(raw)

            fhdr = codecs.read_vrs1_header(vpath)
            self.assertEqual((fhdr.version, fhdr.num_games), (1, 2))
            fhdr2, ghdrs = codecs.inspect_vrs1_headers(vpath)
            self.assertEqual(fhdr2, fhdr)
            self.assertEqual(len(ghdrs), 2)
            self.assertEqual([g.seed for g in ghdrs], [101, 202])

            hdr_sub = list(codecs.iter_vrs1_headers(vpath, indices=[1], limit=1))
            self.assertEqual(len(hdr_sub), 1)
            self.assertEqual(hdr_sub[0].seed, 202)

            streamed_no_plies = list(
                codecs.iter_vrs1_games(vpath, verify_crc=True, decode_plies=False, verify_replay=True, verify_wyrand=True)
            )
            self.assertEqual(len(streamed_no_plies), 2)
            self.assertEqual(streamed_no_plies[0].plies, ())

            streamed_idx1 = list(
                codecs.iter_vrs1_games(vpath, indices=[1], verify_crc=True, decode_plies=True, verify_replay=True, verify_wyrand=True)
            )
            self.assertEqual(len(streamed_idx1), 1)
            self.assertEqual(streamed_idx1[0].seed, 202)
            self.assertEqual(len(streamed_idx1[0].plies), len(games_in[1].plies))

            rep = codecs.verify_vrs_archive(vpath, require_terminal=True, verify_wyrand=True)
            self.assertEqual(rep.num_games, 2)
            self.assertEqual(rep.total_plies, len(games_in[0].plies) + len(games_in[1].plies))

            # Negative 1: duplicate offset in trailing index table
            bad_dup = bytearray(raw)
            struct.pack_into("<QQ", bad_dup, fhdr.index_offset, 32, 32)
            p_dup = Path(tmp) / "dup.vrs"
            p_dup.write_bytes(bytes(bad_dup))
            with self.assertRaises(codecs.CodecError):
                list(codecs.iter_vrs1_headers(p_dup))
            with self.assertRaises(codecs.CodecError):
                list(codecs.iter_vrs1_games(p_dup))

            # Negative 2: 0-game .vrs with trailing garbage
            p_empty_garb = Path(tmp) / "empty_garb.vrs"
            p_empty_garb.write_bytes(codecs.pack_vrs1([]) + b"\x00" * 16)
            with self.assertRaises(codecs.CodecError):
                codecs.read_vrs1_header(p_empty_garb)
            with self.assertRaises(codecs.CodecError):
                list(codecs.iter_vrs1_games(p_empty_garb))

            # Negative 3: out-of-range / bool indices
            with self.assertRaises(codecs.CodecError):
                list(codecs.iter_vrs1_games(vpath, indices=[2]))
            with self.assertRaises(codecs.CodecError):
                list(codecs.iter_vrs1_headers(vpath, indices=[True]))

            # Negative 4: replay score mismatch caught by streaming verify_vrs_archive(Path)
            bad_score = bytearray(raw)
            struct.pack_into("<Q", bad_score, 32 + 16, games_in[0].final_score + 4)
            p_bad_sc = Path(tmp) / "bad_sc.vrs"
            p_bad_sc.write_bytes(bytes(bad_score))
            with self.assertRaises(codecs.CodecError):
                codecs.verify_vrs_archive(p_bad_sc)


class TestTargetDiscoveryAndCli(unittest.TestCase):
    def test_target_discovery_and_cpu_blk_gpu_size(self) -> None:
        rep = target_discovery.discover_targets(probe_torch=False)
        self.assertTrue(Path(rep.repo_root).is_dir())
        self.assertTrue(rep.u64_fixtures["out/d8_late_32512.u64"].exists)
        blk = rep.rust_binaries["blk_gpu"]
        self.assertTrue(blk.exists and blk.executable)

        proc = subprocess.run(
            [blk.path, "7", "6", "--size"],
            capture_output=True,
            text=True,
            timeout=15,
            check=False,
        )
        self.assertEqual(proc.returncode, 0, msg=proc.stderr)
        self.assertIn("G=7, K=6", proc.stdout)

    def test_discover_targets_honors_alfayn_torch_python_without_probe(self) -> None:
        old = os.environ.get("ALFAYN_TORCH_PYTHON")
        try:
            os.environ["ALFAYN_TORCH_PYTHON"] = "/nonexistent/python_binary_xyz"
            rep_missing = target_discovery.discover_targets(probe_torch=False)
            self.assertFalse(rep_missing.torch_available)
            self.assertEqual(rep_missing.python_torch, "/nonexistent/python_binary_xyz")

            os.environ["ALFAYN_TORCH_PYTHON"] = sys.executable
            rep_valid = target_discovery.discover_targets(probe_torch=False)
            self.assertTrue(rep_valid.torch_available)
            self.assertEqual(rep_valid.python_torch, sys.executable)
        finally:
            if old is None:
                os.environ.pop("ALFAYN_TORCH_PYTHON", None)
            else:
                os.environ["ALFAYN_TORCH_PYTHON"] = old

    def test_run_e2e_full_fails_cleanly_when_targets_missing(self) -> None:
        # Isolate via env overrides to a nonexistent disk2 & repo targets
        with tempfile.TemporaryDirectory() as tmp:
            env = dict(os.environ)
            env["ALFAYN_DISK2_ROOT"] = str(Path(tmp) / "missing_disk2")
            proc = subprocess.run(
                [sys.executable, str(_THIS_DIR / "run_e2e.py"), "--mode", "full"],
                capture_output=True,
                text=True,
                timeout=15,
                env=env,
                check=False,
            )
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn("Missing required targets", proc.stderr)

    def test_run_e2e_selfcheck_discovered_by_feature_and_threshold_gate(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            json_out = Path(tmp) / "sc.json"
            proc = subprocess.run(
                [
                    sys.executable,
                    str(_THIS_DIR / "run_e2e.py"),
                    "--mode",
                    "selfcheck",
                    "--filter",
                    "TestOracle2048",
                    "--json-report",
                    str(json_out),
                ],
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, msg=proc.stderr or proc.stdout)
            doc = json.loads(json_out.read_text(encoding="utf-8"))
            self.assertIn("discovered_by_feature", doc)
            dbf = doc["discovered_by_feature"]
            self.assertNotIn("unassigned", dbf)
            for idx in range(1, 15):
                fkey = f"F{idx}"
                self.assertIn(fkey, dbf)
                entry = dbf[fkey]
                self.assertEqual(set(entry.keys()), {"T1", "T2", "T3", "T4", "total"})
                self.assertEqual(entry["total"], entry["T1"] + entry["T2"] + entry["T3"] + entry["T4"])

            # Verify full unfiltered tier discovery attribution across F1..F14
            full_tiers = run_e2e._discover_tier_tests(unittest.TestLoader())
            full_dbf = run_e2e._compute_discovered_by_feature(full_tiers)
            self.assertNotIn("unassigned", full_dbf)
            for idx in range(1, 15):
                fkey = f"F{idx}"
                self.assertGreaterEqual(full_dbf[fkey]["T1"], 5, f"{fkey} T1 < 5")
                self.assertGreaterEqual(full_dbf[fkey]["T2"], 5, f"{fkey} T2 < 5")

            # --require-tier-counts fails cleanly when --filter drops counts below threshold
            proc_low = subprocess.run(
                [
                    sys.executable,
                    str(_THIS_DIR / "run_e2e.py"),
                    "--mode",
                    "selfcheck",
                    "--require-tier-counts",
                    "--filter",
                    "__nonexistent_token__",
                ],
                capture_output=True,
                text=True,
                timeout=15,
                check=False,
            )
            self.assertNotEqual(proc_low.returncode, 0)
            self.assertIn("THRESHOLD ERROR", proc_low.stderr)


if __name__ == "__main__":
    unittest.main()
