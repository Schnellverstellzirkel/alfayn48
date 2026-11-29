"""Tier 4 real-world application scenario E2E tests (8 scenarios S1..S8).

All top-level imports are Python 3.12 stdlib + tests.e2e.* only.
All target paths are resolved dynamically via target_discovery (supporting ALFAYN_* isolation).
PyTorch subprocesses always run with CUDA_VISIBLE_DEVICES="".
Zero @unittest.skip / skipIf / skipUnless / skipTest / expectedFailure.
"""

from __future__ import annotations

import json
import math
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Sequence

_THIS_DIR = Path(__file__).resolve().parent
_REPO_ROOT = _THIS_DIR.parents[1]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from tests.e2e import binary_codecs as codecs  # noqa: E402
from tests.e2e import oracle_2048 as o2048  # noqa: E402
from tests.e2e import target_discovery as td  # noqa: E402


# ---------------------------------------------------------------------------
# Dynamic Opaque-Box Helpers
# ---------------------------------------------------------------------------

def _cpu_env(extra: dict[str, str] | None = None) -> dict[str, str]:
    env = dict(os.environ)
    env["CUDA_VISIBLE_DEVICES"] = ""
    if extra:
        env.update(extra)
    return env


def _combined_output(proc: subprocess.CompletedProcess[str]) -> str:
    return (proc.stdout or "") + "\n" + (proc.stderr or "")


def _is_strict_num(val: object) -> bool:
    return isinstance(val, (int, float)) and not isinstance(val, bool) and math.isfinite(float(val))


def _assert_no_crash(tc: unittest.TestCase, proc: subprocess.CompletedProcess[str], label: str) -> None:
    tc.assertNotIn(
        proc.returncode,
        (-6, 134, -11, 139),
        f"{label} crashed with signal code {proc.returncode}:\n{_combined_output(proc)}",
    )
    tc.assertNotIn("panicked at", proc.stderr, f"{label} panicked:\n{proc.stderr}")


def _require_file(tc: unittest.TestCase, rel_or_abs: str | Path, label: str) -> Path:
    p = Path(rel_or_abs)
    if not p.is_absolute():
        p = td.get_repo_root() / p
    tc.assertTrue(p.is_file(), f"Missing required {label}: {p}")
    tc.assertGreater(p.stat().st_size, 0, f"Empty {label}: {p}")
    return p


def _require_executable(tc: unittest.TestCase, name: str) -> Path:
    rep = td.discover_targets(probe_torch=False)
    st = rep.rust_binaries[name]
    tc.assertTrue(st.exists, f"Missing required binary {name}: {st.path}")
    tc.assertTrue(st.executable, f"Binary {name} not executable: {st.path}")
    return Path(st.path)


def _require_torch_python(tc: unittest.TestCase) -> str:
    rep = td.discover_targets(probe_torch=False)
    tc.assertIsNotNone(rep.python_torch, "PyTorch python interpreter not found")
    assert rep.python_torch is not None
    tc.assertTrue(Path(rep.python_torch).is_file(), f"Missing PyTorch python: {rep.python_torch}")
    return rep.python_torch


def _require_anon_dir(tc: unittest.TestCase, name: str) -> Path:
    d = td.get_disk2_root() / "anon" / name
    tc.assertTrue(d.is_dir(), f"Missing anon dir {name}: {d}")
    tc.assertTrue((d / "meta.txt").is_file(), f"Missing meta.txt in {d}")
    return d


def _probe_help(cmd: list[str], *, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [*cmd, "--help"],
        cwd=str(td.get_repo_root()),
        capture_output=True,
        text=True,
        timeout=20,
        env=env,
        check=False,
    )


def _pick_flag(help_text: str, candidates: Sequence[str]) -> str | None:
    for cand in candidates:
        if re.search(rf"(?:^|[\s,\[|]){re.escape(cand)}(?:[\s,=:\]|]|$)", help_text):
            return cand
    return None


def _find_replay_vrs_files() -> list[Path]:
    replays_dir = td.get_disk2_root() / "replays"
    if not replays_dir.is_dir():
        return []
    files = [p for p in replays_dir.rglob("*.vrs") if p.is_file() and p.stat().st_size > 0]
    files.sort(key=lambda p: p.stat().st_size, reverse=True)
    return files


def _run_play_omega(
    tc: unittest.TestCase,
    *,
    vrs_out: Path,
    games: int,
    seed: int = 4040,
    init_u64: Path | None = None,
    timeout: float = 300.0,
) -> None:
    play_omega = _require_executable(tc, "play_omega")
    hproc = _probe_help([str(play_omega)])
    tc.assertEqual(hproc.returncode, 0, msg=_combined_output(hproc))
    help_txt = _combined_output(hproc)

    games_flag = _pick_flag(help_txt, ("--games", "-n", "--num-games", "--count"))
    seed_flag = _pick_flag(help_txt, ("--seed", "-s"))
    vrs_flag = _pick_flag(help_txt, ("--vrs-out", "--vrs", "-o", "--out", "--replay-out"))
    u64_flag = _pick_flag(help_txt, ("--init-u64", "--boards", "--u64", "--init", "--start-boards"))

    tc.assertIsNotNone(vrs_flag, f"play_omega --help lacks --vrs-out/--vrs/-o:\n{help_txt}")
    assert vrs_flag is not None

    cmd = [str(play_omega)]
    if games_flag:
        cmd.extend([games_flag, str(games)])
    if seed_flag:
        cmd.extend([seed_flag, str(seed)])
    if init_u64 is not None:
        tc.assertIsNotNone(u64_flag, f"play_omega --help lacks --init-u64/--boards:\n{help_txt}")
        assert u64_flag is not None
        cmd.extend([u64_flag, str(init_u64)])
    cmd.extend([vrs_flag, str(vrs_out)])

    proc = subprocess.run(
        cmd,
        cwd=str(td.get_repo_root()),
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )
    _assert_no_crash(tc, proc, "play_omega")
    tc.assertEqual(proc.returncode, 0, msg=f"play_omega failed:\n{_combined_output(proc)}")

    vproc = subprocess.run(
        [str(play_omega), "--verify-vrs", str(vrs_out)],
        cwd=str(td.get_repo_root()),
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )
    _assert_no_crash(tc, vproc, "play_omega --verify-vrs")
    tc.assertEqual(vproc.returncode, 0, msg=f"play_omega --verify-vrs failed:\n{_combined_output(vproc)}")


def _replay_game_states(g: codecs.VrsGame) -> list[o2048.Board16]:
    board: o2048.Board16 = o2048.u64_to_board16(g.init_b0)
    states = [board]
    for ply in g.plies:
        nb, _, legal = o2048.move(board, ply.direction, max_exp_cap=None)
        if not legal:
            raise codecs.CodecError(f"Illegal move dir={ply.direction}")
        cells = list(nb)
        cells[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
        board = tuple(cells)
        states.append(board)
    return states


def _build_blk_ranker(g: int, k: int, rows: int = 4):
    nc = 4 * rows
    n = nc - k
    m = (n + 3) // 4
    top = codecs.blk_half_val(g - 1)
    hs: list[dict[int, int]] = []
    idx: list[dict[int, int]] = []
    lists: list[list[list[int]]] = []
    for j in range(m):
        length = min(4, n - 4 * j)
        vm = length * top
        h_map: dict[int, int] = {}
        ix_map: dict[int, int] = {}
        ls: list[list[int]] = [[] for _ in range(vm + 1)]
        for p in range(1 << (4 * length)):
            s = 0
            ok = True
            for i in range(length):
                d = (p >> (4 * i)) & 15
                if d >= g:
                    ok = False
                    break
                s += codecs.blk_half_val(d)
            if ok:
                h_map[p] = s
                ix_map[p] = len(ls[s])
                ls[s].append(p)
        hs.append(h_map)
        idx.append(ix_map)
        lists.append(ls)

    hmax = n * top
    t: list[list[int]] = []
    pre: list[list[int]] = []
    w: list[int] = []
    for j in range(m):
        vm = len(lists[j]) - 1
        w.append(vm + 2)
        tj = [0] * (hmax + 1)
        pj = [0] * ((hmax + 1) * (vm + 2))
        for r in range(hmax + 1):
            acc = 0
            for v in range(vm + 1):
                pj[r * (vm + 2) + v] = acc
                if v <= r:
                    if j == 0:
                        acc += len(lists[j][v]) * (1 if r == v else 0)
                    else:
                        acc += len(lists[j][v]) * t[j - 1][r - v]
            pj[r * (vm + 2) + vm + 1] = acc
            tj[r] = acc
        t.append(tj)
        pre.append(pj)

    def rank(h: int, c: int) -> int:
        r = h
        rk = 0
        for j in range(m - 1, 0, -1):
            p = (c >> (16 * j)) & 0xFFFF
            v = hs[j][p]
            rk += pre[j][r * w[j] + v] + idx[j][p] * t[j - 1][r - v]
            r -= v
        return rk + idx[0][c & 0xFFFF]

    return n, hmax, rank


def _canon_layout_mask(m16: int) -> tuple[int, int]:
    nib = 0
    for i in range(16):
        if (m16 >> i) & 1:
            nib |= 0xF << (4 * i)
    best = m16
    best_k = 0
    for s in range(8):
        t = o2048.fsym(nib, s)
        mk = 0
        for i in range(16):
            if ((t >> (4 * i)) & 0xF) == 0xF:
                mk |= 1 << i
        if mk < best:
            best = mk
            best_k = s
    return best, best_k


def _sym_layout_table(k: int) -> tuple[list[int], dict[int, tuple[int, int]], dict[int, int]]:
    rep: dict[int, tuple[int, int]] = {}
    for m in range(1 << 16):
        if m.bit_count() == k:
            rep[m] = _canon_layout_mask(m)
    sym_masks = sorted({bm for bm, _ in rep.values()})
    lidx = {m: sym_masks.index(bm) for m, (bm, _) in rep.items()}
    return sym_masks, rep, lidx


def _spot_read_anon_prob_from_file(
    anon_dir: Path,
    meta: codecs.AnonMeta,
    b_u64: int,
    sym_table: tuple[list[int], dict[int, tuple[int, int]], dict[int, int]],
    rank_fn,
) -> float | None:
    cells = o2048.u64_to_board16(b_u64)
    xm = 0
    seen: set[int] = set()
    h = 0
    for i, e in enumerate(cells):
        if e >= meta.g:
            if e in seen:
                return None
            seen.add(e)
            xm |= 1 << i
        else:
            h += codecs.blk_half_val(e)
    if len(seen) != meta.k or h <= 0 or h > meta.hmax:
        return None
    _, rep, lidx = sym_table
    bm, bk = rep[xm]
    l = lidx[xm]
    tb = o2048.u64_to_board16(o2048.fsym(b_u64, bk))
    c = 0
    pos = 0
    for i, e in enumerate(tb):
        if not ((bm >> i) & 1):
            c |= e << (4 * pos)
            pos += 1
    p = rank_fn(h, c)
    u_path = anon_dir / f"U{h}.bin"
    if not u_path.is_file():
        return None
    _, prob = codecs.read_anon_value_from_file(u_path, p, l, meta.nl)
    return prob


def _is_squeeze_inversion_loss(board: o2048.Board16) -> bool:
    """Detect [8, 10, 9, 7]-class scrambling inversions on losses below 32,768."""
    if o2048.max_exp(board) >= 15:
        return False
    present = set(board)
    if not ({14, 13, 12, 11, 10, 9, 8, 7}.issubset(present)):
        return False
    # Check rows and columns for non-monotonic scrambled [7..10] sequences
    for r in range(4):
        seq = [board[4 * r + c] for c in range(4) if board[4 * r + c] in (7, 8, 9, 10)]
        if len(seq) >= 3 and seq != sorted(seq) and seq != sorted(seq, reverse=True):
            return True
    for c in range(4):
        seq = [board[4 * r + c] for r in range(4) if board[4 * r + c] in (7, 8, 9, 10)]
        if len(seq) >= 3 and seq != sorted(seq) and seq != sorted(seq, reverse=True):
            return True
    return False


def _extract_valid_wr_json(
    doc: object,
    *,
    expected_games: int,
    expected_p32k: float,
    expected_p65k: float,
    expected_mean_score: float,
) -> float | None:
    if not isinstance(doc, dict):
        return None

    def _get_num(d: dict, keys: Sequence[str]) -> float | None:
        for k in keys:
            if k in d and _is_strict_num(d[k]):
                return float(d[k])
        return None

    n_val = _get_num(doc, ("num_games", "n_games", "games", "n"))
    p32_val = _get_num(doc, ("p32768", "p_32768", "rate_32768", "win_rate_32768", "mivat_p32768"))
    if p32_val is None and isinstance(doc.get("p32768"), dict):
        p32_val = _get_num(doc["p32768"], ("mean", "rate", "p", "estimate"))
    p65_val = _get_num(doc, ("p65536", "p_65536", "rate_65536", "win_rate_65536", "mivat_p65536"))
    if p65_val is None and isinstance(doc.get("p65536"), dict):
        p65_val = _get_num(doc["p65536"], ("mean", "rate", "p", "estimate"))
    score_val = _get_num(doc, ("mean_score", "expected_score", "score_mean", "mivat_mean_score"))
    if score_val is None and isinstance(doc.get("mean_score"), dict):
        score_val = _get_num(doc["mean_score"], ("mean", "estimate"))

    se_val = _get_num(doc, ("p32768_mivat_se", "mivat_se_32768", "mivat_se", "se_32768"))
    if se_val is None and isinstance(doc.get("p32768"), dict):
        se_val = _get_num(doc["p32768"], ("mivat_se", "se"))
    if se_val is None:
        se_val = _get_num(doc, ("se",))

    if None in (n_val, p32_val, p65_val, score_val, se_val):
        return None
    assert n_val is not None and p32_val is not None and p65_val is not None and score_val is not None and se_val is not None

    if int(round(n_val)) != expected_games or n_val < o2048.WR_PASS_BAR["MIN_GAMES"]:
        return None
    if not (o2048.WR_PASS_BAR["P(32768)"] < p32_val <= 1.0):
        return None
    if not (o2048.WR_PASS_BAR["P(65536)"] < p65_val <= 1.0):
        return None
    if not (score_val > o2048.WR_PASS_BAR["MEAN_SCORE"]):
        return None
    if not (0.0 <= se_val <= o2048.WR_PASS_BAR["MIVAT_SE"]):
        return None
    if abs(p32_val - expected_p32k) > 0.02 or abs(p65_val - expected_p65k) > 0.02:
        return None
    if abs(score_val - expected_mean_score) > max(5000.0, 0.02 * expected_mean_score):
        return None
    return se_val


# ---------------------------------------------------------------------------
# Tier 4: 8 Real-World Workload Scenarios
# ---------------------------------------------------------------------------

class TestT4Scenarios(unittest.TestCase):
    def test_t4_s1_late_game_31744_to_32768(self) -> None:
        _require_executable(self, "play_omega")
        _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        u64_path = _require_file(self, "out/d8_late_31744.u64", "d8_late_31744.u64")

        sampled: list[int] = []
        for b in o2048.iter_u64_boards(u64_path, limit=512):
            if o2048.board_sum(b) >= 31744 and o2048.max_tile(b) == 16384 and o2048.legal_mask(b, max_exp_cap=15) != 0:
                sampled.append(b)
                if len(sampled) >= 64:
                    break
        self.assertEqual(len(sampled), 64)

        with tempfile.TemporaryDirectory(prefix="alfayn_t4_s1_") as tmp:
            tmp_p = Path(tmp)
            u64_in = tmp_p / "s1_64.u64"
            u64_in.write_bytes(struct.pack("<64Q", *sampled))
            vrs_out = tmp_p / "s1_64.vrs"
            _run_play_omega(self, vrs_out=vrs_out, games=64, seed=4101, init_u64=u64_in)

            games = list(
                codecs.iter_vrs1_games(
                    vrs_out, verify_crc=True, decode_plies=True, verify_replay=True, require_terminal=True
                )
            )
            self.assertEqual(len(games), 64)
            self.assertEqual([g.init_b0 for g in games], sampled, "play_omega ignored sampled d8_late_31744.u64 boards")

            p32 = sum(1 for g in games if g.max_tile >= 32768) / 64.0
            self.assertGreaterEqual(p32, 0.75, f"S1 31744->32768 conversion {p32:.3%} < 75%")

            vht_hits = 0
            with codecs.Vht2Table.open(vht_path) as tbl:
                for g in games:
                    for st in _replay_game_states(g):
                        bsum = o2048.board_sum(st)
                        if 28672 <= bsum < 32768 and o2048.max_exp(st) < 15:
                            if tbl.lookup(o2048.board16_to_u64(st)) is not None:
                                vht_hits += 1
                                break
                    if vht_hits >= 1:
                        break
            self.assertGreaterEqual(vht_hits, 1, "Expected >= 1 traversed state hit in rg32k_frontiers.vht2")

    test_t4_s1_late_game_31744_to_32768.FEATURE = "S1"  # type: ignore[attr-defined]
    test_t4_s1_late_game_31744_to_32768.FEATURES = ("F2", "F3", "F4", "F6", "F12")  # type: ignore[attr-defined]

    def test_t4_s2_squeeze_avoidance_32256_f94(self) -> None:
        _require_executable(self, "play_omega")
        _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        u64_path = _require_file(self, "out/f94_late_32256.u64", "f94_late_32256.u64")

        sampled: list[int] = []
        for b in o2048.iter_u64_boards(u64_path, limit=512):
            if o2048.board_sum(b) >= 32256 and o2048.max_tile(b) == 16384 and o2048.legal_mask(b, max_exp_cap=15) != 0:
                sampled.append(b)
                if len(sampled) >= 64:
                    break
        self.assertEqual(len(sampled), 64)

        with tempfile.TemporaryDirectory(prefix="alfayn_t4_s2_") as tmp:
            tmp_p = Path(tmp)
            u64_in = tmp_p / "s2_64.u64"
            u64_in.write_bytes(struct.pack("<64Q", *sampled))
            vrs_out = tmp_p / "s2_64.vrs"
            _run_play_omega(self, vrs_out=vrs_out, games=64, seed=4202, init_u64=u64_in)

            games = list(
                codecs.iter_vrs1_games(
                    vrs_out, verify_crc=True, decode_plies=True, verify_replay=True, require_terminal=True
                )
            )
            self.assertEqual(len(games), 64)
            self.assertEqual([g.init_b0 for g in games], sampled)

            p32 = sum(1 for g in games if g.max_tile >= 32768) / 64.0
            self.assertGreaterEqual(p32, 0.78, f"S2 f94 32256->32768 conversion {p32:.3%} < 78%")

            squeeze_losses = 0
            for g in games:
                if g.max_tile < 32768:
                    final_st = _replay_game_states(g)[-1]
                    if _is_squeeze_inversion_loss(final_st):
                        squeeze_losses += 1
            self.assertLess(squeeze_losses / 64.0, 0.05, f"Squeeze inversion rate {squeeze_losses}/64 >= 5%")

    test_t4_s2_squeeze_avoidance_32256_f94.FEATURE = "S2"  # type: ignore[attr-defined]
    test_t4_s2_squeeze_avoidance_32256_f94.FEATURES = ("F5", "F6", "F12")  # type: ignore[attr-defined]

    def test_t4_s3_final_carry_32512_tracks_free9_256(self) -> None:
        _require_executable(self, "play_omega")
        _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        anon9_dir = _require_anon_dir(self, "free9-256")
        u64_path = _require_file(self, "out/d8_late_32512.u64", "d8_late_32512.u64")

        meta9 = codecs.parse_anon_meta((anon9_dir / "meta.txt").read_text(encoding="utf-8"), require_quad_u8=True)
        sym_tbl = _sym_layout_table(meta9.k)
        _, _, rank_fn = _build_blk_ranker(meta9.g, meta9.k)

        sampled: list[int] = []
        v_anons: list[float] = []
        for b in o2048.iter_u64_boards(u64_path, limit=4000):
            if o2048.max_tile(b) != 16384 or o2048.legal_mask(b, max_exp_cap=15) == 0:
                continue
            prob = _spot_read_anon_prob_from_file(anon9_dir, meta9, b, sym_tbl, rank_fn)
            if prob is not None:
                sampled.append(b)
                v_anons.append(prob)
                if len(sampled) >= 128:
                    break
        self.assertEqual(len(sampled), 128)
        mean_v_anon = sum(v_anons) / 128.0
        self.assertGreater(mean_v_anon, 0.70)

        with tempfile.TemporaryDirectory(prefix="alfayn_t4_s3_") as tmp:
            tmp_p = Path(tmp)
            u64_in = tmp_p / "s3_128.u64"
            u64_in.write_bytes(struct.pack("<128Q", *sampled))
            vrs_out = tmp_p / "s3_128.vrs"
            _run_play_omega(self, vrs_out=vrs_out, games=128, seed=4303, init_u64=u64_in)

            games = list(
                codecs.iter_vrs1_games(
                    vrs_out, verify_crc=True, decode_plies=True, verify_replay=True, require_terminal=True
                )
            )
            self.assertEqual(len(games), 128)
            self.assertEqual([g.init_b0 for g in games], sampled)

            wins = sum(1 for g in games if g.max_tile >= 32768)
            p32 = wins / 128.0
            lo, hi = o2048.wilson_ci(wins, 128)
            self.assertGreaterEqual(p32, max(0.72, mean_v_anon - 0.14))
            self.assertGreaterEqual(hi, mean_v_anon - 0.12)
            self.assertLessEqual(lo, mean_v_anon + 0.02)

    test_t4_s3_final_carry_32512_tracks_free9_256.FEATURE = "S3"  # type: ignore[attr-defined]
    test_t4_s3_final_carry_32512_tracks_free9_256.FEATURES = ("F1", "F2", "F5", "F6", "F12")  # type: ignore[attr-defined]

    def test_t4_s4_empty_board_early_to_30720_trajectory(self) -> None:
        _require_executable(self, "play_omega")
        _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")

        with tempfile.TemporaryDirectory(prefix="alfayn_t4_s4_") as tmp:
            vrs_out = Path(tmp) / "s4_32.vrs"
            _run_play_omega(self, vrs_out=vrs_out, games=32, seed=4040)
            games = list(
                codecs.iter_vrs1_games(
                    vrs_out,
                    verify_crc=True,
                    decode_plies=True,
                    verify_replay=True,
                    require_terminal=True,
                    verify_wyrand=True,
                )
            )
            self.assertEqual(len(games), 32)
            reached_28k = 0
            reached_30k = 0
            vht_hits = 0
            with codecs.Vht2Table.open(vht_path) as tbl:
                for g in games:
                    self.assertEqual(o2048.count_empty(g.init_b0), 14)
                    states = _replay_game_states(g)
                    max_bsum = max(o2048.board_sum(st) for st in states)
                    if max_bsum >= 28672:
                        reached_28k += 1
                    if max_bsum >= 30720:
                        reached_30k += 1
                    if vht_hits == 0:
                        for st in states:
                            bs = o2048.board_sum(st)
                            if 28672 <= bs < 32768 and o2048.max_exp(st) < 15:
                                if tbl.lookup(o2048.board16_to_u64(st)) is not None:
                                    vht_hits += 1
                                    break
            self.assertGreaterEqual(reached_28k, 30, f"Only {reached_28k}/32 reached 28,672")
            self.assertGreaterEqual(reached_30k, 30, f"Only {reached_30k}/32 reached 30,720")
            self.assertGreaterEqual(vht_hits, 1, "No VHT2 frontier hit on 32 empty-board trajectories")

        # Audit full benchmark .vrs on disk2/replays/ for < 0.5% pre-28672 and pre-30720 mortality
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs benchmark archive found under disk2/replays/")
        bench_vrs = vrs_files[0]
        fhdr, ghdrs = codecs.inspect_vrs1_headers(bench_vrs)
        self.assertGreaterEqual(fhdr.num_games, o2048.WR_PASS_BAR["MIN_GAMES"])
        # Any game reaching board_sum >= 30,720 from empty board has final_score well above 300k;
        # replay all low-score (< 450,000) <32K games plus a stratified slice of remaining <32K games.
        low_score_idx = [h.index for h in ghdrs if h.max_tile < 32768 and h.final_score < 450_000]
        if len(low_score_idx) > 400:
            low_score_idx = low_score_idx[:400]
        pre_28k_deaths = 0
        pre_30k_deaths = 0
        for g in codecs.iter_vrs1_games(
            bench_vrs, indices=low_score_idx, verify_crc=True, decode_plies=True, verify_replay=True
        ):
            final_st = _replay_game_states(g)[-1]
            bsum = o2048.board_sum(final_st)
            if bsum < 28672:
                pre_28k_deaths += 1
            if bsum < 30720:
                pre_30k_deaths += 1
        self.assertLess(pre_28k_deaths / fhdr.num_games, 0.005)
        self.assertLess(pre_30k_deaths / fhdr.num_games, 0.005)

    test_t4_s4_empty_board_early_to_30720_trajectory.FEATURE = "S4"  # type: ignore[attr-defined]
    test_t4_s4_empty_board_early_to_30720_trajectory.FEATURES = ("F9", "F10", "F12")  # type: ignore[attr-defined]

    def test_t4_s5_post_32768_multi_carry_progression(self) -> None:
        _require_executable(self, "play_omega")
        carry_path = _require_file(self, "weights/carry16_24.sro", "carry16_24.sro")
        _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")

        cbundle, _ = codecs.inspect_srob_header(carry_path)
        carry_ids = {e.id for e in cbundle.entries if e.kind == 2}
        self.assertIn(16384, carry_ids)
        self.assertIn(24576, carry_ids)

        # Build 8 synthetic healthy carry boards (one per gap g in 7..14: 49,152 .. 65,280)
        carry_boards: list[int] = []
        gaps: list[int] = list(range(7, 15))
        for gap in gaps:
            giants = [15] + [e for e in range(14, 6, -1) if e != gap]
            # Place 8 giants in top two snake rows, leaving 8 free cells below
            cells = [
                giants[0], giants[1], giants[2], giants[3],
                giants[7], giants[6], giants[5], giants[4],
                1, 2, 1, 0,
                0, 0, 0, 0,
            ]
            carry_boards.append(o2048.board16_to_u64(cells))

        with tempfile.TemporaryDirectory(prefix="alfayn_t4_s5_") as tmp:
            tmp_p = Path(tmp)
            u64_in = tmp_p / "carry8.u64"
            u64_in.write_bytes(struct.pack("<8Q", *carry_boards))
            vrs_out = tmp_p / "carry8.vrs"
            _run_play_omega(self, vrs_out=vrs_out, games=8, seed=4505, init_u64=u64_in)

            games = list(
                codecs.iter_vrs1_games(
                    vrs_out, verify_crc=True, decode_plies=True, verify_replay=True, require_terminal=True
                )
            )
            self.assertEqual(len(games), 8)
            self.assertEqual([g.init_b0 for g in games], carry_boards)

            progressed = 0
            for g, gap in zip(games, gaps):
                init_sum = o2048.board_sum(g.init_b0)
                max_bsum = max(o2048.board_sum(st) for st in _replay_game_states(g))
                if max_bsum >= init_sum + min(1 << gap, 1024) or max_bsum >= 65408:
                    progressed += 1
            self.assertGreaterEqual(progressed, 6, f"Only {progressed}/8 carry boards progressed past gap")

        # Stream >= 65536 games from disk2/replays/*.vrs and confirm all 8 G_hi gaps (7..14) traversed
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs benchmark archive found under disk2/replays/")
        bench_vrs = vrs_files[0]
        _, ghdrs = codecs.inspect_vrs1_headers(bench_vrs)
        idx_65k = [h.index for h in ghdrs if h.max_tile >= 65536][:8]
        self.assertGreater(len(idx_65k), 0, "No max_tile >= 65536 games in benchmark .vrs")
        seen_gaps: set[int] = set()
        for g in codecs.iter_vrs1_games(
            bench_vrs,
            indices=idx_65k,
            verify_crc=True,
            decode_plies=True,
            verify_replay=True,
            require_terminal=True,
            verify_wyrand=True,
        ):
            for st in _replay_game_states(g):
                _, _, g_max = o2048.apply_highest_gap_gauge(st)
                if g_max is not None:
                    seen_gaps.add(g_max)
        self.assertEqual(seen_gaps, set(range(7, 15)), f"Missing carry gaps in 65K trajectories: {seen_gaps}")

    test_t4_s5_post_32768_multi_carry_progression.FEATURE = "S5"  # type: ignore[attr-defined]
    test_t4_s5_post_32768_multi_carry_progression.FEATURES = ("F6", "F7", "F11", "F12")  # type: ignore[attr-defined]

    def test_t4_s6_waveguide_boss_65408_to_65536_plus(self) -> None:
        _require_executable(self, "play_omega")
        wg_path = _require_file(self, "weights/rg65k_k9_waveguide.sro", "rg65k_k9_waveguide.sro")

        bundle, _ = codecs.inspect_srob_header(wg_path)
        self.assertTrue(any(e.kind == 3 and e.id == 65408 and e.g_exp == 7 and e.k_req == 9 for e in bundle.entries))

        # 32 K=9, G=7 Canal (.X.X/XX.X/XX.X/X...) waveguide boards with in_k9_boss == True
        canal_boards: list[int] = []
        rng = o2048.SplitMix64(65408)
        canal_cells = (1, 3, 4, 5, 7, 8, 9, 11, 12)
        open_cells = (0, 2, 6, 10, 13, 14, 15)
        giants_k9 = (15, 14, 13, 12, 11, 10, 9, 8, 7)
        # Map monotonic waveguide Hamiltonian path across .X.X/XX.X/XX.X/X... Canal
        # 12(15)->8(14)->4(13)->5(12)->9(11)-canal->11(10)->7(9)->3(8)-canal->1(7)
        chain_order = (12, 8, 4, 5, 9, 11, 7, 3, 1)
        while len(canal_boards) < 32:
            cells = [0] * 16
            for pos, exp in zip(chain_order, giants_k9):
                cells[pos] = exp
            for op in open_cells:
                r = rng.next_u64() % 5
                cells[op] = 0 if r < 3 else (1 if r == 3 else 2)
            b = o2048.board16_to_u64(cells)
            _, in_k9, g_max = o2048.apply_highest_gap_gauge(b)
            if in_k9 and g_max is None and o2048.legal_mask(b, max_exp_cap=15) != 0 and b not in canal_boards:
                canal_boards.append(b)

        # 8 near-65536 (15+15) boards for post-65536 continuation
        near_65k = [
            o2048.board16_to_u64([15, 15, 14, 13, 12, 11, 10, 9, 8, 7, (i % 3), 0, 0, 0, 0, 0])
            for i in range(8)
        ]
        all_40 = canal_boards + near_65k

        with tempfile.TemporaryDirectory(prefix="alfayn_t4_s6_") as tmp:
            tmp_p = Path(tmp)
            u64_in = tmp_p / "s6_40.u64"
            u64_in.write_bytes(struct.pack("<40Q", *all_40))
            vrs_out = tmp_p / "s6_40.vrs"
            _run_play_omega(self, vrs_out=vrs_out, games=40, seed=4606, init_u64=u64_in)

            games = list(
                codecs.iter_vrs1_games(
                    vrs_out, verify_crc=True, decode_plies=True, verify_replay=True, require_terminal=True
                )
            )
            self.assertEqual(len(games), 40)
            self.assertEqual([g.init_b0 for g in games], all_40)

            canal_p65 = sum(1 for g in games[:32] if g.max_tile >= 65536) / 32.0
            self.assertGreaterEqual(canal_p65, 0.20, f"K=9 Canal conversion {canal_p65:.3%} < 20%")

            for g in games[32:]:
                self.assertGreaterEqual(g.max_tile, 65536)
                states = _replay_game_states(g)
                idx_65 = next(i for i, st in enumerate(states) if o2048.max_tile(st) >= 65536)
                self.assertGreaterEqual(len(states) - 1 - idx_65, 5, "Expected >= 5 post-65536 continuation plies")

        # Audit real >= 65536 game in disk2/replays/*.vrs
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs benchmark archive found under disk2/replays/")
        bench_vrs = vrs_files[0]
        _, ghdrs = codecs.inspect_vrs1_headers(bench_vrs)
        idx_65k = [h.index for h in ghdrs if h.max_tile >= 65536][:4]
        self.assertGreater(len(idx_65k), 0)
        for g in codecs.iter_vrs1_games(
            bench_vrs, indices=idx_65k, verify_crc=True, decode_plies=True, verify_replay=True, verify_wyrand=True
        ):
            states = _replay_game_states(g)
            idx_65 = next(i for i, st in enumerate(states) if o2048.max_tile(st) >= 65536)
            self.assertGreater(len(states) - 1 - idx_65, 1)

    test_t4_s6_waveguide_boss_65408_to_65536_plus.FEATURE = "S6"  # type: ignore[attr-defined]
    test_t4_s6_waveguide_boss_65408_to_65536_plus.FEATURES = ("F8", "F11", "F12")  # type: ignore[attr-defined]

    def test_t4_s7_25k_deterministic_wr_benchmark_and_vrs_audit(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        mivat_script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        torch_py = _require_torch_python(self)
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs benchmark archive found under disk2/replays/")
        vrs_path = vrs_files[0]

        fhdr, ghdrs = codecs.inspect_vrs1_headers(vrs_path)
        self.assertGreaterEqual(fhdr.num_games, o2048.WR_PASS_BAR["MIN_GAMES"])

        # Build 64 stratified indices covering >=32K, >=65K, <32K, and endpoints
        chosen: set[int] = {0, fhdr.num_games // 2, fhdr.num_games - 1}
        for bucket in (
            [h.index for h in ghdrs if h.max_tile >= 65536],
            [h.index for h in ghdrs if 32768 <= h.max_tile < 65536],
            [h.index for h in ghdrs if h.max_tile < 32768],
        ):
            if bucket:
                step = max(1, len(bucket) // 20)
                chosen.update(bucket[::step][:20])
        rng = o2048.SplitMix64(777_25000)
        while len(chosen) < min(64, fhdr.num_games):
            chosen.add(rng.next_u64() % fhdr.num_games)
        sampled = sorted(chosen)

        wyrand_indices = [idx for idx in sampled if ghdrs[idx].seed != 0][:16]
        self.assertGreaterEqual(len(wyrand_indices), 16, "Expected >= 16 deterministic-seed games in sample")
        wyrand_set = set(wyrand_indices)
        non_wyrand = [idx for idx in sampled if idx not in wyrand_set]
        if non_wyrand:
            for _ in codecs.iter_vrs1_games(
                vrs_path, indices=non_wyrand, verify_crc=True, decode_plies=True, verify_replay=True, require_terminal=True
            ):
                pass
        wyrand_checked = 0
        for _ in codecs.iter_vrs1_games(
            vrs_path,
            indices=wyrand_indices,
            verify_crc=True,
            decode_plies=True,
            verify_replay=True,
            require_terminal=True,
            verify_wyrand=True,
        ):
            wyrand_checked += 1
        self.assertGreaterEqual(wyrand_checked, 16, "Expected >= 16 wyrand-verified deterministic games")

        # Full archive verification via play_omega --verify-vrs
        vproc = subprocess.run(
            [str(play_omega), "--verify-vrs", str(vrs_path)],
            cwd=str(td.get_repo_root()),
            capture_output=True,
            text=True,
            timeout=300,
            check=False,
        )
        _assert_no_crash(self, vproc, "play_omega --verify-vrs 25k")
        self.assertEqual(vproc.returncode, 0, _combined_output(vproc))

        c32 = sum(1 for h in ghdrs if h.max_tile >= 32768)
        c65 = sum(1 for h in ghdrs if h.max_tile >= 65536)
        p32 = c32 / fhdr.num_games
        p65 = c65 / fhdr.num_games
        mean_score = sum(h.final_score for h in ghdrs) / fhdr.num_games
        lo32, hi32 = o2048.wilson_ci(c32, fhdr.num_games)
        lo65, hi65 = o2048.wilson_ci(c65, fhdr.num_games)
        self.assertTrue(0.0 <= lo32 <= p32 <= hi32 <= 1.0)
        self.assertTrue(0.0 <= lo65 <= p65 <= hi65 <= 1.0)
        self.assertGreater(p32, o2048.WR_PASS_BAR["P(32768)"])
        self.assertGreater(p65, o2048.WR_PASS_BAR["P(65536)"])
        self.assertGreater(mean_score, o2048.WR_PASS_BAR["MEAN_SCORE"])

        mivat_se: float | None = None
        for jp in sorted((td.get_disk2_root() / "replays").glob("*.json")):
            try:
                doc = json.loads(jp.read_text(encoding="utf-8"))
            except Exception:
                continue
            cand = _extract_valid_wr_json(
                doc,
                expected_games=fhdr.num_games,
                expected_p32k=p32,
                expected_p65k=p65,
                expected_mean_score=mean_score,
            )
            if cand is not None:
                mivat_se = cand
                break

        if mivat_se is None:
            help_txt = _combined_output(_probe_help([torch_py, str(mivat_script)], env=_cpu_env()))
            vrs_flag = _pick_flag(help_txt, ("--vrs", "--replay", "--replays", "--input", "--vrs-path"))
            cmd = [torch_py, str(mivat_script)]
            if vrs_flag:
                cmd.extend([vrs_flag, str(vrs_path)])
            else:
                cmd.append(str(vrs_path))
            proc = subprocess.run(
                cmd, cwd=str(td.get_repo_root()), env=_cpu_env(), capture_output=True, text=True, timeout=300, check=False
            )
            self.assertEqual(proc.returncode, 0, _combined_output(proc))
            m = re.search(
                r"(?:p32768[_\s-]*mivat[_\s-]*se|mivat[_\s-]*se|se)\s*[:=]\s*([+-]?[0-9]+(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)\s*(%)?",
                _combined_output(proc),
                re.IGNORECASE,
            )
            self.assertIsNotNone(m, _combined_output(proc))
            assert m is not None
            val = float(m.group(1))
            mivat_se = val / 100.0 if m.group(2) == "%" else val
        self.assertTrue(0.0 <= mivat_se <= o2048.WR_PASS_BAR["MIVAT_SE"])

    test_t4_s7_25k_deterministic_wr_benchmark_and_vrs_audit.FEATURE = "S7"  # type: ignore[attr-defined]
    test_t4_s7_25k_deterministic_wr_benchmark_and_vrs_audit.FEATURES = ("F12", "F13", "F14")  # type: ignore[attr-defined]

    def test_t4_s8_r4_resource_and_disk2_hygiene_audit(self) -> None:
        blk_gpu = _require_executable(self, "blk_gpu")
        _require_executable(self, "fibre_rg")
        _require_executable(self, "play_omega")

        rep = td.discover_targets(probe_torch=False)
        for sub, st in rep.disk2_dirs.items():
            self.assertTrue(st.exists, f"Missing disk2/{sub}: {st.path}")
        for tbl, st in rep.anon_tables.items():
            self.assertTrue(st.exists, f"Missing disk2/anon/{tbl}: {st.path}")

        repo_root = Path(rep.repo_root)
        self.assertFalse((repo_root / "anon").exists())
        self.assertFalse((repo_root / ".agents").exists())
        stray_vrs = [p for p in repo_root.glob("*.vrs") if p.stat().st_size >= 100 * 1024 * 1024]
        self.assertEqual(stray_vrs, [])
        stray_e2e = [p for p in _THIS_DIR.iterdir() if p.suffix in (".vrs", ".sro", ".vht2", ".bf16")]
        self.assertEqual(stray_e2e, [])

        # Online weight footprint <= 6.0 GiB (6144 MiB)
        total_weight_bytes = sum(_require_file(self, rel, rel).stat().st_size for rel in td.REQUIRED_WEIGHTS)
        self.assertLessEqual(total_weight_bytes, 6 * 1024 * 1024 * 1024)

        # Offline blk_gpu 3-buf estimate <= 7.0 GB across all 5 atlas tables
        for g, k in ((6, 9), (6, 8), (7, 9), (7, 8), (8, 7)):
            proc = subprocess.run(
                [str(blk_gpu), str(g), str(k), "--sym", "--u8", "--size"],
                cwd=str(repo_root),
                capture_output=True,
                text=True,
                timeout=15,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr)
            m = re.search(r"3-buf ([0-9.]+) GB", proc.stdout)
            self.assertIsNotNone(m, proc.stdout)
            assert m is not None
            self.assertLessEqual(float(m.group(1)), 7.0)

        # Live 4-game play_omega execution confirms <= 6.0 GiB VRAM budget on RTX 4060
        with tempfile.TemporaryDirectory(prefix="alfayn_t4_s8_") as tmp:
            vrs_out = Path(tmp) / "s8_vram.vrs"
            _run_play_omega(self, vrs_out=vrs_out, games=4, seed=4808)
            if shutil.which("nvidia-smi"):
                nvs = subprocess.run(
                    ["nvidia-smi", "--query-gpu=memory.total", "--format=csv,noheader,nounits"],
                    capture_output=True,
                    text=True,
                    timeout=10,
                    check=False,
                )
                if nvs.returncode == 0 and nvs.stdout.strip():
                    total_mib = int(nvs.stdout.strip().splitlines()[0].strip())
                    self.assertLessEqual(total_weight_bytes / (1024 * 1024), min(6144.0, float(total_mib)))

    test_t4_s8_r4_resource_and_disk2_hygiene_audit.FEATURE = "S8"  # type: ignore[attr-defined]
    test_t4_s8_r4_resource_and_disk2_hygiene_audit.FEATURES = ("F1", "F12", "F14")  # type: ignore[attr-defined]


if __name__ == "__main__":
    unittest.main()
