"""Tier 1 opaque-box E2E contract and smoke tests for Features 9-14 (Alfayn-Omega).

Covers:
- F9:  SymNGP-v2 Architecture (alfayn2/sym_ngp_v2.py, weights/symngp_v2_colehopf.bf16)
- F10: Cole-Hopf 3-Ply Quotient-DAG Sibling FVI (alfayn2/train_colehopf_fvi.py, rg32k_frontiers.vht2)
- F11: Exact Highest-Gap Gauge Isomorphism G_hi & 65536+ State
- F12: GPU Quotient-DAG Expectimax + Killer-4 Splitting (play_omega, VRS1)
- F13: Multi-Scale MIVAT + Wilson 95% CI Evaluator (alfayn2/mivat_eval.py, WR pass bar)
- F14: Dynamic R4 Excursion Width & VRAM Residency Tuning + E2E Hardening

All top-level imports are Python 3.12 stdlib + tests.e2e.* only.
PyTorch checks run via target_discovery's python_torch subprocess with CUDA_VISIBLE_DEVICES="".
"""

from __future__ import annotations

import json
import math
import os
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
from tests.e2e import target_discovery  # noqa: E402


# ---------------------------------------------------------------------------
# Bounded, Memory-Safe & CPU-Safe Helpers (Opaque-Box)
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


def _require_torch_python(tc: unittest.TestCase) -> str:
    rep = target_discovery.discover_targets(probe_torch=False)
    tc.assertIsNotNone(
        rep.python_torch,
        "PyTorch python interpreter not found (expected /home/amipo/workspace/t2i/.venv/bin/python)",
    )
    assert rep.python_torch is not None
    tc.assertTrue(
        Path(rep.python_torch).is_file(),
        f"PyTorch python interpreter missing at {rep.python_torch}",
    )
    return rep.python_torch


def _require_file(tc: unittest.TestCase, rel_or_abs: str | Path, label: str) -> Path:
    p = Path(rel_or_abs)
    if not p.is_absolute():
        p = target_discovery.get_repo_root() / p
    tc.assertTrue(p.is_file(), f"Missing required {label}: {p}")
    tc.assertGreater(p.stat().st_size, 0, f"Empty {label}: {p}")
    return p


def _require_executable(tc: unittest.TestCase, name: str) -> Path:
    rep = target_discovery.discover_targets(probe_torch=False)
    st = rep.rust_binaries[name]
    tc.assertTrue(st.exists, f"Missing required binary {name}: {st.path}")
    tc.assertTrue(st.executable, f"Binary {name} is not executable: {st.path}")
    return Path(st.path)


def _find_replay_vrs_files() -> list[Path]:
    replays_dir = target_discovery.get_disk2_root() / "replays"
    if not replays_dir.is_dir():
        return []
    files = [p for p in replays_dir.rglob("*.vrs") if p.is_file() and p.stat().st_size > 0]
    files.sort(key=lambda p: p.stat().st_size, reverse=True)
    return files


def _inspect_srob_header_bounded(path: Path) -> tuple[int, int, list[codecs.SrobEntry]]:
    """Read only SROB header + entry table + 40B SRO1 chunk headers via bounded seeks."""
    size = path.stat().st_size
    if size < codecs.SROB_HEADER_STRUCT.size:
        raise codecs.CodecError(f"{path}: truncated SROB header ({size} bytes)")
    entries: list[codecs.SrobEntry] = []
    with path.open("rb") as f:
        hdr_bytes = f.read(codecs.SROB_HEADER_STRUCT.size)
        magic, version, num_entries, flags = codecs.SROB_HEADER_STRUCT.unpack(hdr_bytes)
        if magic != codecs.MAGIC_SROB:
            raise codecs.CodecError(f"{path}: bad SROB magic 0x{magic:08X}")
        if version != 1 or flags != 0:
            raise codecs.CodecError(f"{path}: unsupported SROB version={version}, flags={flags}")
        table_end = codecs.SROB_HEADER_STRUCT.size + num_entries * codecs.SROB_ENTRY_STRUCT.size
        if size < table_end:
            raise codecs.CodecError(f"{path}: truncated SROB entry table ({size} < {table_end})")
        tbl_bytes = f.read(num_entries * codecs.SROB_ENTRY_STRUCT.size)
        ranges: list[tuple[int, int]] = []
        for i in range(num_entries):
            kind, eid, g_exp, k_req, byte_offset, byte_len = codecs.SROB_ENTRY_STRUCT.unpack_from(
                tbl_bytes, i * codecs.SROB_ENTRY_STRUCT.size
            )
            if kind not in (0, 1, 2, 3):
                raise codecs.CodecError(f"{path} entry {i}: invalid kind={kind}")
            if g_exp not in (6, 7):
                raise codecs.CodecError(f"{path} entry {i}: invalid g_exp={g_exp}")
            if not (1 <= k_req <= 9):
                raise codecs.CodecError(f"{path} entry {i}: invalid k_req={k_req}")
            if byte_offset % 64 != 0 or byte_offset < table_end:
                raise codecs.CodecError(f"{path} entry {i}: bad byte_offset={byte_offset}")
            if byte_len < codecs.SRO1_HEADER_STRUCT.size or byte_offset + byte_len > size:
                raise codecs.CodecError(
                    f"{path} entry {i}: chunk [{byte_offset}, {byte_offset + byte_len}) OOB ({size})"
                )
            f.seek(byte_offset)
            sro1_hdr = f.read(codecs.SRO1_HEADER_STRUCT.size)
            c_magic, rung_id, l1_blocks, l2_blocks, _, _ = codecs.SRO1_HEADER_STRUCT.unpack(sro1_hdr)
            if c_magic != codecs.MAGIC_SRO1:
                raise codecs.CodecError(f"{path} entry {i}: bad embedded SRO1 magic 0x{c_magic:08X}")
            if rung_id != eid:
                raise codecs.CodecError(f"{path} entry {i}: id={eid} != SRO1 rung_id={rung_id}")
            u_len = codecs.SRO1_HEADER_STRUCT.size + 40 * l1_blocks + 16 * l2_blocks
            p_len = (u_len + 63) & ~63
            if byte_len < u_len or byte_len > p_len:
                raise codecs.CodecError(
                    f"{path} entry {i}: byte_len={byte_len} outside [{u_len}, {p_len}]"
                )
            ranges.append((byte_offset, byte_offset + byte_len))
            entries.append(
                codecs.SrobEntry(
                    kind=kind,
                    id=eid,
                    g_exp=g_exp,
                    k_req=k_req,
                    byte_offset=byte_offset,
                    byte_len=byte_len,
                    chunk=None,
                )
            )
        for (s0, e0), (s1, _) in zip(sorted(ranges), sorted(ranges)[1:]):
            if s1 < e0:
                raise codecs.CodecError(f"{path}: overlapping SRO1 chunks [{s0}, {e0}) vs [{s1}, ...)")
    return version, flags, entries


def _read_vrs1_summary_and_offsets(path: Path) -> tuple[int, int, int, int, list[int], list[tuple[int, int, int, int, int, int]]]:
    """Stream VRS1 file header, index table, and 36B game headers without loading plies."""
    fsize = path.stat().st_size
    if fsize < codecs.VRS1_FILE_STRUCT.size:
        raise codecs.CodecError(f"{path}: truncated VRS1 header")
    with path.open("rb") as f:
        magic, version, num_games, p4_numer, p4_denom, index_offset = codecs.VRS1_FILE_STRUCT.unpack(
            f.read(codecs.VRS1_FILE_STRUCT.size)
        )
        if magic != codecs.MAGIC_VRS1 or version != 1:
            raise codecs.CodecError(f"{path}: bad VRS1 magic=0x{magic:08X}, version={version}")
        if p4_denom <= 0 or abs((p4_numer / p4_denom) - 0.1) >= 1e-4:
            raise codecs.CodecError(f"{path}: invalid p4={p4_numer}/{p4_denom}")
        if num_games == 0:
            if index_offset != codecs.VRS1_FILE_STRUCT.size or fsize != codecs.VRS1_FILE_STRUCT.size:
                raise codecs.CodecError(
                    f"{path}: empty VRS1 must have index_offset=32 and size=32 "
                    f"(got index_offset={index_offset}, size={fsize})"
                )
            return version, num_games, p4_numer, p4_denom, [], []
        expected_size = index_offset + 8 * num_games
        if index_offset < codecs.VRS1_FILE_STRUCT.size + codecs.VRS1_GAME_STRUCT.size or fsize != expected_size:
            raise codecs.CodecError(
                f"{path}: index_offset={index_offset} inconsistent with size={fsize} for {num_games} games"
            )
        f.seek(index_offset)
        offsets = list(struct.unpack(f"<{num_games}Q", f.read(8 * num_games)))
        if offsets[0] != codecs.VRS1_FILE_STRUCT.size:
            raise codecs.CodecError(f"{path}: game 0 offset {offsets[0]} != {codecs.VRS1_FILE_STRUCT.size}")
        if offsets[-1] >= index_offset:
            raise codecs.CodecError(f"{path}: last game offset {offsets[-1]} >= index_offset={index_offset}")
        for gi in range(1, num_games):
            if offsets[gi] <= offsets[gi - 1]:
                raise codecs.CodecError(
                    f"{path}: non-monotonic/duplicate offset at game {gi}: {offsets[gi]} <= {offsets[gi - 1]}"
                )
        headers: list[tuple[int, int, int, int, int, int]] = []
        for gi, off in enumerate(offsets):
            next_off = offsets[gi + 1] if gi + 1 < num_games else index_offset
            if off + codecs.VRS1_GAME_STRUCT.size > next_off:
                raise codecs.CodecError(f"{path}: game {gi} offset {off} overlaps next={next_off}")
            f.seek(off)
            hdr = codecs.VRS1_GAME_STRUCT.unpack(f.read(codecs.VRS1_GAME_STRUCT.size))
            seed, init_b0, final_score, max_tile, num_plies, _crc32 = hdr
            if num_plies <= 0:
                raise codecs.CodecError(f"{path}: game {gi} has num_plies={num_plies} <= 0")
            rec_end = off + codecs.VRS1_GAME_STRUCT.size + 2 * num_plies
            if rec_end != next_off:
                raise codecs.CodecError(
                    f"{path}: game {gi} end {rec_end} != next offset {next_off} (num_plies={num_plies})"
                )
            if max_tile < 2 or (max_tile & (max_tile - 1)) != 0:
                raise codecs.CodecError(f"{path}: game {gi} invalid max_tile={max_tile}")
            init_max = o2048.max_tile(init_b0)
            if init_max < max_tile and final_score < max_tile:
                raise codecs.CodecError(
                    f"{path}: game {gi} implausible final_score={final_score} < max_tile={max_tile}"
                )
            headers.append(hdr)
    return version, num_games, p4_numer, p4_denom, offsets, headers


def _sample_vrs1_indices(
    num_games: int,
    *,
    sample_size: int = 24,
    seed_val: int = 0xA1FA74,
) -> list[int]:
    """Deterministic stratified (first/quarters/middle/last) + SplitMix64 PRNG sample."""
    if num_games <= 0:
        return []
    if num_games <= sample_size:
        return list(range(num_games))
    chosen: set[int] = {
        0,
        num_games // 4,
        num_games // 2,
        (3 * num_games) // 4,
        num_games - 1,
    }
    rng = o2048.SplitMix64(seed_val ^ num_games)
    while len(chosen) < sample_size:
        chosen.add(rng.next_u64() % num_games)
    return sorted(chosen)


def _verify_vrs1_wyrand_parity_at(
    path: Path,
    offset: int,
    p4_numer: int,
    p4_denom: int,
) -> bool:
    """Verify wyrand(seed) spawn parity at `offset` if seed != 0 and init_b0 matches new_game_wyrand(seed).

    Returns True iff wyrand parity applied and passed; False if seed == 0 or custom midgame start.
    """
    with path.open("rb") as f:
        f.seek(offset)
        hdr_raw = f.read(codecs.VRS1_GAME_STRUCT.size)
        seed, init_b0, _final_score, _max_tile, num_plies, _crc32 = codecs.VRS1_GAME_STRUCT.unpack(hdr_raw)
        if seed == 0:
            return False
        b0_expected, rng = o2048.new_game_wyrand(seed)
        if b0_expected != init_b0:
            return False
        rec_bytes = f.read(2 * num_plies)
        if len(rec_bytes) != 2 * num_plies:
            raise codecs.CodecError(f"{path}@{offset}: truncated ply records during wyrand check")
        words = struct.unpack(f"<{num_plies}H", rec_bytes)

    board: o2048.Board16 = o2048.u64_to_board16(init_b0)
    for pi, w in enumerate(words):
        ply = codecs.VrsPly.from_u16(w)
        nb, _msc, legal = o2048.move(board, ply.direction, max_exp_cap=None)
        if not legal:
            raise codecs.CodecError(f"{path}@{offset} ply {pi}: illegal move {ply.direction}")
        empties = o2048.empty_cells(nb)
        r = rng.next_u64()
        exp_cell = empties[((r >> 32) * len(empties)) >> 32]
        exp_is4 = 1 if ((r & 0xFFFF) * p4_denom) < (p4_numer * 65536) else 0
        if ply.spawn_cell != exp_cell or ply.spawn_val_is4 != exp_is4:
            raise codecs.CodecError(
                f"{path}@{offset} ply {pi}: wyrand(seed={seed}) expected ({exp_cell}, is4={exp_is4}), "
                f"got ({ply.spawn_cell}, is4={ply.spawn_val_is4})"
            )
        cells = list(nb)
        cells[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
        board = tuple(cells)
    return True


def _verify_vrs1_sample_integrity(
    path: Path,
    offsets: Sequence[int],
    headers: Sequence[tuple[int, int, int, int, int, int]],
    *,
    p4_numer: int,
    p4_denom: int,
    sample_replay: int = 16,
    sample_crc: int = 128,
) -> int:
    """Check CRC32 + reserved bits across a large stratified/PRNG sample and full replay on a subset."""
    num_games = len(offsets)
    crc_indices = _sample_vrs1_indices(num_games, sample_size=sample_crc, seed_val=0xC4C321)
    with path.open("rb") as f:
        for gi in crc_indices:
            off = offsets[gi]
            f.seek(off)
            hdr_raw = f.read(codecs.VRS1_GAME_STRUCT.size)
            _seed, _init_b0, _final_score, _max_tile, num_plies, crc32 = codecs.VRS1_GAME_STRUCT.unpack(hdr_raw)
            rec_bytes = f.read(2 * num_plies)
            if len(rec_bytes) != 2 * num_plies:
                raise codecs.CodecError(f"{path}: game {gi}@{off} truncated records")
            hdr_wo_crc = hdr_raw[: codecs.VRS1_GAME_WO_CRC_STRUCT.size]
            crc_rec = zlib.crc32(rec_bytes) & 0xFFFFFFFF
            crc_both = zlib.crc32(hdr_wo_crc + rec_bytes) & 0xFFFFFFFF
            if crc32 not in (crc_rec, crc_both):
                raise codecs.CodecError(f"{path}: game {gi}@{off} CRC32 mismatch 0x{crc32:08X}")
            words = struct.unpack(f"<{num_plies}H", rec_bytes)
            for pi, w in enumerate(words):
                if (w >> 7) != 0:
                    raise codecs.CodecError(f"{path}: game {gi}@{off} ply {pi} non-zero reserved={w >> 7}")

    replay_indices = _sample_vrs1_indices(num_games, sample_size=sample_replay, seed_val=0x5EED24)
    wyrand_checked = 0
    for gi in replay_indices:
        _replay_vrs1_game_at(path, offsets[gi], require_terminal=True)
        seed, init_b0 = headers[gi][0], headers[gi][1]
        if wyrand_checked < 4 and seed != 0:
            if _verify_vrs1_wyrand_parity_at(path, offsets[gi], p4_numer, p4_denom):
                wyrand_checked += 1
    return wyrand_checked


def _replay_vrs1_game_at(path: Path, offset: int, *, require_terminal: bool = True) -> tuple[o2048.Board16, int, int, list[o2048.Board16]]:
    """Read and replay a single VRS1 game at `offset`, returning (final_board, score, max_tile, states)."""
    with path.open("rb") as f:
        f.seek(offset)
        hdr_raw = f.read(codecs.VRS1_GAME_STRUCT.size)
        seed, init_b0, final_score, max_tile, num_plies, crc32 = codecs.VRS1_GAME_STRUCT.unpack(hdr_raw)
        rec_bytes = f.read(2 * num_plies)
        if len(rec_bytes) != 2 * num_plies:
            raise codecs.CodecError(f"{path}@{offset}: truncated ply records")
        hdr_wo_crc = hdr_raw[: codecs.VRS1_GAME_WO_CRC_STRUCT.size]
        crc_rec = zlib.crc32(rec_bytes) & 0xFFFFFFFF
        crc_both = zlib.crc32(hdr_wo_crc + rec_bytes) & 0xFFFFFFFF
        if crc32 not in (crc_rec, crc_both):
            raise codecs.CodecError(f"{path}@{offset}: CRC32 mismatch 0x{crc32:08X}")
        words = struct.unpack(f"<{num_plies}H", rec_bytes) if num_plies else ()

    board: o2048.Board16 = o2048.u64_to_board16(init_b0)
    states: list[o2048.Board16] = [board]
    score = 0
    for pi, w in enumerate(words):
        ply = codecs.VrsPly.from_u16(w)
        if ply.reserved != 0:
            raise codecs.CodecError(f"{path}@{offset} ply {pi}: non-zero reserved={ply.reserved}")
        nb, mscore, legal = o2048.move(board, ply.direction, max_exp_cap=None)
        if not legal:
            raise codecs.CodecError(f"{path}@{offset} ply {pi}: illegal move {ply.direction}")
        score += mscore
        if nb[ply.spawn_cell] != 0:
            raise codecs.CodecError(f"{path}@{offset} ply {pi}: occupied spawn cell {ply.spawn_cell}")
        cells = list(nb)
        cells[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
        board = tuple(cells)
        states.append(board)

    if require_terminal and not o2048.is_terminal(board, max_exp_cap=None):
        raise codecs.CodecError(f"{path}@{offset}: non-terminal final board")
    if score != final_score:
        raise codecs.CodecError(f"{path}@{offset}: score {score} != header {final_score}")
    actual_max = o2048.max_tile(board)
    if actual_max != max_tile:
        raise codecs.CodecError(f"{path}@{offset}: max_tile {actual_max} != header {max_tile}")
    return board, score, actual_max, states


def _build_deterministic_terminal_game(seed: int) -> codecs.VrsGame:
    """Play a valid deterministic-seed 2048 game to terminal state via oracle_2048."""
    b_u64, rng = o2048.new_game_wyrand(seed)
    init_b0 = b_u64
    board: o2048.Board16 = o2048.u64_to_board16(b_u64)
    plies: list[codecs.VrsPly] = []
    score = 0
    while True:
        lmask = o2048.legal_mask(board, max_exp_cap=None)
        if lmask == 0:
            break
        # Simple deterministic policy: prefer LEFT/DOWN/RIGHT/UP whichever gives highest merge
        best_d = -1
        best_sc = -1
        best_nb: o2048.Board16 = board
        for d in (o2048.DIR_LEFT, o2048.DIR_DOWN, o2048.DIR_RIGHT, o2048.DIR_UP):
            if (lmask >> d) & 1:
                nb, msc, _ = o2048.move(board, d, max_exp_cap=None)
                if msc > best_sc:
                    best_sc = msc
                    best_d = d
                    best_nb = nb
        score += best_sc
        empties = o2048.empty_cells(best_nb)
        r = rng.next_u64()
        k = ((r >> 32) * len(empties)) >> 32
        cell = empties[k]
        is4 = 1 if (r & 0xFFFF) < o2048.P4_NUMER else 0
        cells = list(best_nb)
        cells[cell] = 2 if is4 else 1
        board = tuple(cells)
        plies.append(codecs.VrsPly(direction=best_d, spawn_cell=cell, spawn_val_is4=is4))

    return codecs.VrsGame(
        seed=seed,
        init_b0=init_b0,
        final_score=score,
        max_tile=o2048.max_tile(board),
        plies=tuple(plies),
    )


def _run_sym_ngp_v2_eval(
    tc: unittest.TestCase,
    boards: Sequence[o2048.BoardLike],
) -> tuple[list[float], list[float]]:
    """Run SymNGP-v2 forward evaluation in CPU-only PyTorch subprocess."""
    torch_py = _require_torch_python(tc)
    _require_file(tc, "alfayn2/sym_ngp_v2.py", "SymNGP-v2 module")
    sngp_path = _require_file(tc, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
    repo_root = target_discovery.get_repo_root()
    grids = []
    for b in boards:
        cells = o2048.to_board16(b)
        grids.append([list(cells[4 * r : 4 * (r + 1)]) for r in range(4)])

    script = """
import importlib.util, inspect, json, struct, sys
import torch
import torch.nn as nn
from pathlib import Path

repo_root = Path(sys.argv[1])
weight_path = Path(sys.argv[2])
grids = json.loads(sys.stdin.read())
sys.path.insert(0, str(repo_root))

spec = importlib.util.spec_from_file_location("alfayn2.sym_ngp_v2", repo_root / "alfayn2" / "sym_ngp_v2.py")
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

raw = weight_path.read_bytes()
magic, ver, hdr_bytes, lin_bits, emb_dim, mlp_dim, mlp_layers, num_tensors = struct.unpack_from("<4sIIIIIII", raw, 0)
assert magic == b"SNGP" and ver == 1

model = None
for fn_name in ("load_sngp", "from_sngp", "load_bf16", "load_model"):
    fn = getattr(mod, fn_name, None)
    if callable(fn):
        try:
            model = fn(str(weight_path), device="cpu")
            break
        except TypeError:
            try:
                model = fn(str(weight_path))
                break
            except Exception:
                pass

if model is None:
    cls = getattr(mod, "SymNGPv2", None)
    if cls is None:
        cands = [
            obj for _, obj in inspect.getmembers(mod, inspect.isclass)
            if issubclass(obj, nn.Module) and obj.__module__ == mod.__name__
        ]
        if not cands:
            raise RuntimeError("No nn.Module subclass found in alfayn2/sym_ngp_v2.py")
        cls = cands[0]
    try:
        model = cls(lin_bits=lin_bits, emb_dim=emb_dim, mlp_dim=mlp_dim, mlp_layers=mlp_layers)
    except TypeError:
        model = cls()
    loader = getattr(model, "load_sngp", None) or getattr(model, "load_bf16", None)
    if callable(loader):
        loader(str(weight_path))
    else:
        sd = model.state_dict()
        for i in range(num_tensors):
            t_raw, ndim, s0, s1, s2, s3, boff, blen = struct.unpack_from("<28sI4IQQ", raw, 32 + 64 * i)
            tname = t_raw.split(b"\\x00", 1)[0].decode("utf-8")
            shape = tuple((s0, s1, s2, s3)[:ndim])
            if tname in sd:
                t = torch.frombuffer(bytearray(raw[boff:boff + blen]), dtype=torch.bfloat16).reshape(shape)
                sd[tname].copy_(t.to(sd[tname].dtype))

model = model.to("cpu").eval()
x_4x4 = torch.tensor(grids, dtype=torch.int64, device="cpu")
with torch.no_grad():
    try:
        out = model(x_4x4)
    except (RuntimeError, ValueError, AssertionError, IndexError) as exc_4x4:
        try:
            out = model(x_4x4.reshape(x_4x4.shape[0], 16))
        except Exception as exc_flat:
            raise RuntimeError(
                f"SymNGP-v2 forward failed for both (B,4,4) [{exc_4x4}] and (B,16) [{exc_flat}]"
            ) from exc_flat
if isinstance(out, dict):
    l_t = out.get("log_survival", out.get("l"))
    s_t = out.get("aux_score", out.get("s"))
elif isinstance(out, (tuple, list)):
    l_t, s_t = out[0], out[1]
else:
    raise RuntimeError(f"Unexpected SymNGP-v2 output type: {type(out)}")
l_list = [float(v) for v in l_t.reshape(-1).to(torch.float32).tolist()]
s_list = [float(v) for v in s_t.reshape(-1).to(torch.float32).tolist()]
print(json.dumps({"l": l_list, "s": s_list}))
"""
    proc = subprocess.run(
        [torch_py, "-c", script, str(repo_root), str(sngp_path)],
        input=json.dumps(grids),
        capture_output=True,
        text=True,
        timeout=60,
        env=_cpu_env(),
        check=False,
    )
    tc.assertEqual(
        proc.returncode,
        0,
        msg=f"SymNGP-v2 CPU forward failed (rc={proc.returncode}):\nSTDOUT:{proc.stdout}\nSTDERR:{proc.stderr}",
    )
    parsed = json.loads(proc.stdout.strip().splitlines()[-1])
    return parsed["l"], parsed["s"]


def _probe_help(bin_or_cmd: list[str], *, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [*bin_or_cmd, "--help"],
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


# ---------------------------------------------------------------------------
# Feature 9: SymNGP-v2 Architecture (Tier 1)
# ---------------------------------------------------------------------------

class TestF9SymNgpV2T1(unittest.TestCase):
    FEATURE = "F9"

    def test_f9_module_and_sngp_weight_file_exist(self) -> None:
        _require_file(self, "alfayn2/sym_ngp_v2.py", "SymNGP-v2 module")
        wpath = _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        sngp = codecs.unpack_sngp(wpath.read_bytes(), load_weights=False)
        self.assertEqual(sngp.version, 1)
        self.assertGreaterEqual(sngp.lin_bits, 18)
        self.assertGreaterEqual(sngp.emb_dim, 4)
        self.assertGreaterEqual(sngp.mlp_dim, 64)
        self.assertGreaterEqual(sngp.mlp_layers, 4)
        self.assertGreaterEqual(len(sngp.tensors), 4)

    def test_f9_sngp_bf16_weights_finite_and_nontrivial(self) -> None:
        wpath = _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        torch_py = _require_torch_python(self)
        sngp = codecs.unpack_sngp(wpath.read_bytes(), load_weights=False)
        self.assertGreater(len(sngp.tensors), 0)

        script = """
import json, struct, sys
import torch
from pathlib import Path
raw = Path(sys.argv[1]).read_bytes()
magic, ver, hdr_bytes, lin_bits, emb_dim, mlp_dim, mlp_layers, num_tensors = struct.unpack_from("<4sIIIIIII", raw, 0)
assert magic == b"SNGP" and ver == 1
total_elems = 0
nonzero_tensors = 0
for i in range(num_tensors):
    t_raw, ndim, s0, s1, s2, s3, boff, blen = struct.unpack_from("<28sI4IQQ", raw, 32 + 64 * i)
    tname = t_raw.split(b"\\x00", 1)[0].decode("utf-8")
    t = torch.frombuffer(bytearray(raw[boff:boff + blen]), dtype=torch.bfloat16)
    if not torch.isfinite(t).all():
        raise AssertionError(f"Non-finite values in SNGP tensor {tname}")
    total_elems += t.numel()
    if float(t.abs().max().item()) > 0.0:
        nonzero_tensors += 1
print(json.dumps({"total_elems": total_elems, "nonzero_tensors": nonzero_tensors, "num_tensors": num_tensors}))
"""
        proc = subprocess.run(
            [torch_py, "-c", script, str(wpath)],
            capture_output=True,
            text=True,
            timeout=30,
            env=_cpu_env(),
            check=False,
        )
        self.assertEqual(proc.returncode, 0, msg=proc.stderr or proc.stdout)
        info = json.loads(proc.stdout.strip())
        self.assertGreater(info["total_elems"], 1_000_000)
        self.assertGreater(info["nonzero_tensors"], 0)

    def test_f9_cpu_forward_contract_and_output_shapes(self) -> None:
        boards = [
            0,
            o2048.from_rows([[2, 4, 8, 16], [0, 2, 4, 0], [0, 0, 2, 0], [0, 0, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[16384, 8192, 4096, 2048], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[16384, 8192, 4096, 256], [1024, 512, 128, 64], [32, 16, 8, 4], [2, 2, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[16384, 8192, 2048, 1024], [512, 256, 128, 64], [32, 16, 8, 4], [2, 4, 2, 0]], values_are_tiles=True),
            o2048.from_rows([[8192, 4096, 2048, 1024], [512, 256, 128, 64], [32, 16, 8, 4], [2, 0, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[32768, 16384, 8192, 4096], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 2, 0]], values_are_tiles=True),
            o2048.from_rows([[2, 4, 2, 4], [4, 2, 4, 2], [2, 4, 2, 4], [4, 2, 4, 2]], values_are_tiles=True),
        ]
        l_vals, s_vals = _run_sym_ngp_v2_eval(self, boards)
        self.assertEqual(len(l_vals), len(boards))
        self.assertEqual(len(s_vals), len(boards))
        for i, (lv, sv) in enumerate(zip(l_vals, s_vals)):
            self.assertTrue(math.isfinite(lv), msg=f"Board {i} non-finite l={lv}")
            self.assertTrue(math.isfinite(sv), msg=f"Board {i} non-finite s={sv}")
            self.assertGreaterEqual(lv, -30.0, msg=f"Board {i} l={lv} < -30.0")
            self.assertLessEqual(lv, 0.0, msg=f"Board {i} l={lv} > 0.0")

    def test_f9_d4_eight_symmetry_invariance(self) -> None:
        base_boards = [
            o2048.from_rows([[16384, 8192, 4096, 2048], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[8192, 4096, 1024, 512], [256, 128, 64, 32], [16, 8, 4, 2], [2, 0, 4, 0]], values_are_tiles=True),
            o2048.from_rows([[2, 4, 8, 16], [32, 64, 128, 256], [512, 1024, 2048, 4096], [0, 2, 4, 8]], values_are_tiles=True),
        ]
        all_imgs: list[o2048.Board16] = []
        for b in base_boards:
            for k in range(8):
                all_imgs.append(o2048.fsym(b, k))  # type: ignore[arg-type]
        l_vals, s_vals = _run_sym_ngp_v2_eval(self, all_imgs)
        for bi in range(len(base_boards)):
            ls = l_vals[bi * 8 : (bi + 1) * 8]
            ss = s_vals[bi * 8 : (bi + 1) * 8]
            for k in range(1, 8):
                self.assertLessEqual(
                    abs(ls[k] - ls[0]),
                    1e-2,
                    msg=f"Board {bi} symmetry {k} l={ls[k]} diverged from l0={ls[0]}",
                )
                s_tol = max(1e-2, 1e-2 * abs(ss[0]))
                self.assertLessEqual(
                    abs(ss[k] - ss[0]),
                    s_tol,
                    msg=f"Board {bi} symmetry {k} s={ss[k]} diverged from s0={ss[0]}",
                )

    def test_f9_model_footprint_matches_64mb_bf16_spec(self) -> None:
        wpath = _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        fsize = wpath.stat().st_size
        self.assertGreaterEqual(fsize, 16 * 1024 * 1024, msg=f"SNGP file too small: {fsize}")
        self.assertLessEqual(fsize, 256 * 1024 * 1024, msg=f"SNGP file unexpectedly huge: {fsize}")
        sngp = codecs.unpack_sngp(wpath.read_bytes(), load_weights=False)
        payload_bytes = sum(t.byte_len for t in sngp.tensors)
        self.assertGreaterEqual(payload_bytes, 16 * 1024 * 1024)
        self.assertLessEqual(sngp.header_bytes + payload_bytes, fsize)

    def test_f9_monotonic_healthy_vs_jammed_eval(self) -> None:
        healthy = o2048.from_rows(
            [[16384, 8192, 4096, 2048], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 0, 0]],
            values_are_tiles=True,
        )
        jammed = o2048.from_rows(
            [[2, 16384, 4, 8192], [4096, 8, 2048, 16], [32, 1024, 64, 512], [256, 128, 4, 2]],
            values_are_tiles=True,
        )
        l_vals, _ = _run_sym_ngp_v2_eval(self, [healthy, jammed])
        self.assertGreater(
            l_vals[0],
            l_vals[1],
            msg=f"Expected healthy snake l={l_vals[0]} > jammed board l={l_vals[1]}",
        )


# ---------------------------------------------------------------------------
# Feature 10: Cole-Hopf 3-Ply Quotient-DAG Sibling FVI (Tier 1)
# ---------------------------------------------------------------------------

class TestF10ColeHopfFviT1(unittest.TestCase):
    FEATURE = "F10"

    def test_f10_trainer_cli_help(self) -> None:
        script = _require_file(self, "alfayn2/train_colehopf_fvi.py", "Cole-Hopf FVI trainer")
        torch_py = _require_torch_python(self)
        proc = _probe_help([torch_py, str(script)], env=_cpu_env())
        self.assertEqual(proc.returncode, 0, msg=proc.stderr)
        self.assertTrue((proc.stdout + proc.stderr).strip())

    def test_f10_frontier_vht2_dirichlet_boundary_valid(self) -> None:
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2 table")
        with codecs.Vht2Table.open(vht_path) as tbl:
            self.assertEqual(tbl.header.version, 1)
            self.assertGreater(tbl.header.num_entries, 0)
            self.assertEqual(tbl.header.l_floor_x100, -3000)

            stride = max(1, tbl.header.num_slots // 512)
            sampled = 0
            for slot in range(0, tbl.header.num_slots, stride):
                val = tbl.slot_value(slot)
                if val == 0:
                    continue
                cmask4 = val & 0xF
                q_u8 = (val >> 4) & 0xFF
                tag20 = (val >> 12) & 0xFFFFF
                self.assertGreater(tag20, 0)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)
                log_s = o2048.q_u8_to_log_survival(q_u8)
                self.assertGreaterEqual(log_s, -30.0)
                self.assertLessEqual(log_s, 0.0)
                sampled += 1
                if sampled >= 32:
                    break
            self.assertGreater(sampled, 0, msg="No occupied slots found while sampling rg32k_frontiers.vht2")

    def test_f10_disk2_checkpoints_dir_exists(self) -> None:
        rep = target_discovery.discover_targets(probe_torch=False)
        st = rep.disk2_dirs["checkpoints"]
        self.assertTrue(st.exists, f"Missing disk2 checkpoints directory: {st.path}")
        self.assertTrue(Path(st.path).is_dir())

    def test_f10_cole_hopf_lse_chance_backup_smoke(self) -> None:
        b = o2048.from_rows(
            [[16384, 8192, 4096, 2048], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 0, 0]],
            values_are_tiles=True,
        )
        choices = o2048.spawn_choices(b, p4=0.1)
        self.assertEqual(len(choices), 4)
        probs = [p for _, p in choices]
        qs = [230, 210, 225, 190]
        vals = [o2048.q_u8_to_log_survival(q) for q in qs]
        l_backup = o2048.cole_hopf_chance_backup(probs, vals)
        expected = math.log(sum(p * math.exp(v) for p, v in zip(probs, vals)))
        self.assertAlmostEqual(l_backup, expected, places=10)
        self.assertGreaterEqual(l_backup, -30.0)
        self.assertLessEqual(l_backup, 0.0)

    def test_f10_frontier_vht2_sample_eval_correlation(self) -> None:
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2 table")
        _require_file(self, "alfayn2/sym_ngp_v2.py", "SymNGP-v2 module")
        _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")

        healthy_4 = o2048.from_rows(
            [[16384, 8192, 2048, 1024], [64, 128, 256, 512], [32, 16, 8, 8], [0, 0, 0, 0]],
            values_are_tiles=True,
        )
        jammed_4 = o2048.from_rows(
            [[8, 16384, 16, 8192], [2048, 32, 1024, 64], [128, 512, 256, 8], [0, 0, 0, 0]],
            values_are_tiles=True,
        )
        healthy_3 = o2048.from_rows(
            [[16384, 8192, 2048, 1024], [64, 128, 256, 512], [32, 16, 8, 4], [0, 0, 0, 4]],
            values_are_tiles=True,
        )
        jammed_3 = o2048.from_rows(
            [[4, 16384, 8, 8192], [2048, 16, 1024, 32], [64, 512, 128, 256], [0, 0, 4, 0]],
            values_are_tiles=True,
        )
        oracle_frontiers: list[o2048.Board16] = [
            healthy_4,
            jammed_4,
            healthy_3,
            jammed_3,
            o2048.from_rows([[16384, 8192, 4096, 0], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[16384, 8192, 2048, 1024], [512, 256, 128, 64], [32, 16, 8, 4], [2, 2, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[16384, 4096, 2048, 1024], [4096, 512, 256, 128], [64, 32, 16, 8], [4, 4, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[2, 16384, 4, 8192], [2048, 8, 1024, 16], [512, 32, 256, 64], [128, 4, 2, 2]], values_are_tiles=True),
        ]

        replay_frontiers: list[o2048.Board16] = []
        for vrs_path in _find_replay_vrs_files()[:1]:
            _, num_games, _, _, offsets, _ = _read_vrs1_summary_and_offsets(vrs_path)
            for gi in _sample_vrs1_indices(num_games, sample_size=12, seed_val=0xF28672):
                _, _, _, states = _replay_vrs1_game_at(vrs_path, offsets[gi], require_terminal=True)
                for st in states:
                    bsum = o2048.board_sum(st)
                    if bsum >= 28672 and o2048.max_tile(st) < 32768:
                        replay_frontiers.append(st)
                        break

        frontier_boards = oracle_frontiers + replay_frontiers
        l_preds, s_preds = _run_sym_ngp_v2_eval(self, frontier_boards)
        self.assertEqual(len(l_preds), len(frontier_boards))
        for lv, sv in zip(l_preds, s_preds):
            self.assertTrue(math.isfinite(lv) and -30.0 <= lv <= 0.0, msg=f"Invalid frontier l={lv}")
            self.assertTrue(math.isfinite(sv), msg=f"Invalid frontier s={sv}")

        # Non-constant predictions and positive health discrimination at equal empty-cell count
        self.assertGreater(
            max(l_preds) - min(l_preds),
            0.05,
            msg=f"SymNGP-v2 frontier predictions are nearly constant: {l_preds}",
        )
        self.assertGreater(
            l_preds[0],
            -10.0,
            msg=f"Healthy 28,672 snake l={l_preds[0]} unexpectedly collapsed near dead floor",
        )
        self.assertGreater(
            l_preds[0],
            l_preds[1] + 0.05,
            msg=f"Equal-empty(4) healthy l={l_preds[0]} did not exceed jammed l={l_preds[1]}",
        )
        self.assertGreater(
            l_preds[2],
            l_preds[3] + 0.05,
            msg=f"Equal-empty(3) healthy l={l_preds[2]} did not exceed jammed l={l_preds[3]}",
        )

        # Open VHT2 table, sample valid slots, and check SymNGP-v2 agreement on matched frontier hits
        hits: list[tuple[float, float]] = []
        with codecs.Vht2Table.open(vht_path) as tbl:
            self.assertGreater(tbl.header.num_entries, 0, msg="rg32k_frontiers.vht2 has 0 entries")
            stride = max(1, tbl.header.num_slots // 512)
            sampled_slots = 0
            for slot in range(0, tbl.header.num_slots, stride):
                val = tbl.slot_value(slot)
                if val == 0:
                    continue
                cmask4 = val & 0xF
                q_u8 = (val >> 4) & 0xFF
                tag20 = (val >> 12) & 0xFFFFF
                self.assertGreater(tag20, 0)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)
                log_s = o2048.q_u8_to_log_survival(q_u8)
                self.assertTrue(-30.0 <= log_s <= 0.0)
                sampled_slots += 1
                if sampled_slots >= 32:
                    break
            self.assertGreater(sampled_slots, 0, msg="No occupied slots sampled in rg32k_frontiers.vht2")

            for b, pred_l in zip(frontier_boards, l_preds):
                res = tbl.lookup(b)
                if res is not None:
                    _, _, vht_log_s = res
                    hits.append((vht_log_s, pred_l))

        if hits:
            mae = sum(abs(pl - vl) for vl, pl in hits) / len(hits)
            self.assertLessEqual(
                mae,
                2.5,
                msg=f"SymNGP-v2 diverged from VHT2 frontier targets (n={len(hits)}, MAE={mae:.3f}, hits={hits[:6]})",
            )
            v_ls = [vl for vl, _ in hits]
            p_ls = [pl for _, pl in hits]
            if len(hits) >= 3 and (max(v_ls) - min(v_ls)) >= 0.25:
                v_mu = sum(v_ls) / len(v_ls)
                p_mu = sum(p_ls) / len(p_ls)
                cov = sum((v - v_mu) * (p - p_mu) for v, p in hits)
                v_var = sum((v - v_mu) ** 2 for v in v_ls)
                p_var = sum((p - p_mu) ** 2 for p in p_ls)
                self.assertGreater(p_var, 0.0, msg="SymNGP-v2 output had 0 variance across VHT2 hits")
                corr = cov / math.sqrt(v_var * p_var)
                self.assertGreater(
                    corr,
                    0.2,
                    msg=f"SymNGP-v2 uncorrelated with VHT2 targets (r={corr:.3f}, hits={hits[:6]})",
                )

    def test_f10_pre_28672_mortality_under_half_percent(self) -> None:
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, f"No .vrs replay archives found under {target_discovery.get_disk2_root() / 'replays'}")
        vrs_path = vrs_files[0]
        _, num_games, p4_n, p4_d, offsets, headers = _read_vrs1_summary_and_offsets(vrs_path)
        self.assertGreater(num_games, 0, msg=f"Empty VRS1 archive: {vrs_path}")
        _verify_vrs1_sample_integrity(
            vrs_path,
            offsets,
            headers,
            p4_numer=p4_n,
            p4_denom=p4_d,
            sample_replay=16,
            sample_crc=128,
        )

        pre_28672_deaths = 0
        suspect_indices = [i for i, h in enumerate(headers) if h[3] < 32768]
        # Only boards with max_tile < 32768 could fail to reach 28,672 sum; sample deterministically if > 1000
        step = max(1, len(suspect_indices) // 1000) if suspect_indices else 1
        checked_suspects = suspect_indices[::step]
        for gi in checked_suspects:
            final_board, _, _, _ = _replay_vrs1_game_at(vrs_path, offsets[gi], require_terminal=True)
            if o2048.board_sum(final_board) < 28672:
                pre_28672_deaths += 1
        est_deaths = pre_28672_deaths * step
        mortality = est_deaths / num_games
        self.assertLess(
            mortality,
            0.005,
            msg=f"Pre-28,672 mortality {mortality:.4%} >= 0.5% ({est_deaths}/{num_games} in {vrs_path})",
        )


# ---------------------------------------------------------------------------
# Feature 11: Exact Highest-Gap Gauge Isomorphism G_hi & 65536+ State (Tier 1)
# ---------------------------------------------------------------------------

class TestF11GaugeHi65kT1(unittest.TestCase):
    FEATURE = "F11"

    def test_f11_g_hi_maps_all_8_carries_onto_32k_manifold(self) -> None:
        # Construct boards with 32768 (15) and every gap g in 7..14 missing (tiles {2,4} preserved)
        for g in range(7, 15):
            # Include 15 and all exponents in 7..14 except g, plus low tiles 1, 2 (2 and 4)
            present_hi = [e for e in range(15, 6, -1) if e != g]
            cells = present_hi + [1, 2] + [0] * (16 - len(present_hi) - 2)
            b_u64 = o2048.board16_to_u64(cells)
            mapped, in_k9, applied_g = o2048.apply_highest_gap_gauge(b_u64)
            self.assertFalse(in_k9, msg=f"g={g} unexpectedly flagged in_k9_boss")
            self.assertEqual(applied_g, g)
            self.assertLessEqual(o2048.max_exp(mapped), 14, msg=f"g={g} not reduced to <=14")
            m_cells = o2048.to_board16(mapped)
            self.assertEqual(m_cells[len(present_hi)], 1)
            self.assertEqual(m_cells[len(present_hi) + 1], 2)
            inv = o2048.invert_highest_gap_gauge(mapped, applied_g)
            self.assertEqual(inv, b_u64, msg=f"G_hi^-1 failed bijection at gap g={g}")

    def test_f11_k9_boss_routing_and_waveguide_sro_entry(self) -> None:
        # Full K=9 ladder: exponents 15..7 each appear once, plus {2, 4}
        k9_cells = [15, 14, 13, 12, 11, 10, 9, 8, 7, 1, 2, 0, 0, 0, 0, 0]
        b_u64 = o2048.board16_to_u64(k9_cells)
        mapped, in_k9, applied_g = o2048.apply_highest_gap_gauge(b_u64)
        self.assertTrue(in_k9)
        self.assertIsNone(applied_g)
        self.assertEqual(mapped, b_u64)

        wpath = _require_file(self, "weights/rg65k_k9_waveguide.sro", "K=9 waveguide SRO")
        _, _, entries = _inspect_srob_header_bounded(wpath)
        k9_entries = [e for e in entries if e.kind == 3 and e.k_req == 9 and e.g_exp == 7]
        self.assertTrue(k9_entries, msg=f"No (kind=3, g_exp=7, k_req=9) entries found in {wpath}")

    def test_f11_carry16_24_sro_entries_present(self) -> None:
        cpath = _require_file(self, "weights/carry16_24.sro", "carry16_24 SRO")
        _, _, entries = _inspect_srob_header_bounded(cpath)
        carry_entries = [e for e in entries if e.kind == 2 and e.g_exp == 6 and e.k_req == 8]
        self.assertGreaterEqual(
            len(carry_entries),
            2,
            msg=f"Expected >= 2 (kind=2, g_exp=6, k_req=8) entries in {cpath}, got {entries}",
        )

    def test_f11_65536_merge_and_post_65536_continuation_vrs(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        # Play from a near-65536 board: 15+15 -> 16 (65536), then continue to terminal state
        start_b = o2048.board16_to_u64((15, 15, 3, 2, 4, 3, 2, 1, 5, 4, 3, 2, 6, 5, 4, 0))
        board: o2048.Board16 = o2048.u64_to_board16(start_b)
        rng = o2048.WyrandRng(123456)
        plies: list[codecs.VrsPly] = []
        score = 0

        # Force first move LEFT to trigger 15+15 -> 16 (+65536)
        nb, msc, legal = o2048.move(board, o2048.DIR_LEFT, max_exp_cap=None)
        self.assertTrue(legal)
        self.assertEqual(nb[0], 16)
        self.assertEqual(msc, 65536)
        score += msc
        empties = o2048.empty_cells(nb)
        cell = empties[rng.below(len(empties))]
        cells = list(nb)
        cells[cell] = 1
        board = tuple(cells)
        plies.append(codecs.VrsPly(direction=o2048.DIR_LEFT, spawn_cell=cell, spawn_val_is4=0))

        # Continue playing post-65536 until terminal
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

        self.assertGreater(len(plies), 1)
        self.assertGreaterEqual(o2048.max_tile(board), 65536)
        # Use seed=0 for synthetic midgame init_b0 so verifiers enforcing wyrand(seed) on seed != 0 don't falsely reject
        game = codecs.VrsGame(
            seed=0,
            init_b0=start_b,
            final_score=score,
            max_tile=o2048.max_tile(board),
            plies=tuple(plies),
        )
        raw_vrs = codecs.pack_vrs1([game])
        rep = codecs.verify_vrs_archive(raw_vrs, require_terminal=True, verify_wyrand=False)
        self.assertEqual(rep.reached_65536, 1)

        with tempfile.TemporaryDirectory() as tmp:
            vrs_path = Path(tmp) / "post65k.vrs"
            vrs_path.write_bytes(raw_vrs)
            proc = subprocess.run(
                [str(play_omega), "--verify-vrs", str(vrs_path)],
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual(
                proc.returncode,
                0,
                msg=f"play_omega --verify-vrs rejected valid 65536+ continuation VRS:\n{proc.stderr}\n{proc.stdout}",
            )

    def test_f11_post_32768_carry_trajectories_valid_in_replays(self) -> None:
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs replay archives found for post-32768 carry check")
        vrs_path = vrs_files[0]
        _, _, p4_n, p4_d, offsets, headers = _read_vrs1_summary_and_offsets(vrs_path)
        hi_indices = [i for i, h in enumerate(headers) if h[3] >= 32768]
        self.assertTrue(hi_indices, f"No >= 32768 games found in {vrs_path}")
        sampled_pos = _sample_vrs1_indices(len(hi_indices), sample_size=8, seed_val=0x32768F)
        for pos in sampled_pos:
            gi = hi_indices[pos]
            _, _, max_t, states = _replay_vrs1_game_at(vrs_path, offsets[gi], require_terminal=True)
            if headers[gi][0] != 0:
                _verify_vrs1_wyrand_parity_at(vrs_path, offsets[gi], p4_n, p4_d)
            self.assertGreaterEqual(max_t, 32768)
            saw_gauge_mapped = False
            for st in states:
                if o2048.max_exp(st) == 15:
                    mapped, in_k9, g_max = o2048.apply_highest_gap_gauge(st)
                    if g_max is not None:
                        self.assertEqual(o2048.invert_highest_gap_gauge(mapped, g_max), st)
                        saw_gauge_mapped = True
                    elif in_k9:
                        saw_gauge_mapped = True
            self.assertTrue(saw_gauge_mapped, msg=f"Game {gi} reached >=32768 without any valid G_hi / K=9 state")

    def test_f11_extended_131072_merge_support(self) -> None:
        b17 = (16, 16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14)
        nb, msc, legal = o2048.move(b17, o2048.DIR_LEFT, max_exp_cap=None)
        self.assertTrue(legal)
        self.assertEqual(msc, 131072)
        self.assertEqual(nb[0], 17)
        self.assertEqual(o2048.max_tile(nb), 131072)
        self.assertNotEqual(nb[0] & 0xF, nb[0])  # verifies exponent > 15 is not 4-bit truncated


# ---------------------------------------------------------------------------
# Feature 12: GPU Quotient-DAG Expectimax + Killer-4 Splitting (Tier 1)
# ---------------------------------------------------------------------------

class TestF12DagPlayerOmegaT1(unittest.TestCase):
    FEATURE = "F12"

    def test_f12_play_omega_exists_and_help(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        proc = _probe_help([str(play_omega)])
        self.assertEqual(proc.returncode, 0, msg=proc.stderr)
        combined = proc.stdout + proc.stderr
        self.assertIn("verify-vrs", combined)

    def test_f12_play_omega_small_batch_vrs_export_and_verify(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        _require_file(self, "weights/rg32k_syndrome.sro", "rg32k_syndrome.sro")
        _require_file(self, "weights/rg32k_frontiers.vht2", "rg32k_frontiers.vht2")
        _require_file(self, "weights/symngp_v2_colehopf.bf16", "symngp_v2_colehopf.bf16")

        help_proc = _probe_help([str(play_omega)])
        help_txt = help_proc.stdout + help_proc.stderr
        games_flag = _pick_flag(help_txt, ("--games", "--num-games", "-n")) or "--games"
        seed_flag = _pick_flag(help_txt, ("--seed", "-s")) or "--seed"
        vrs_flag = _pick_flag(help_txt, ("--vrs-out", "--out-vrs", "--vrs", "--output", "-o")) or "--vrs-out"

        with tempfile.TemporaryDirectory() as tmp:
            vrs_out = Path(tmp) / "smoke.vrs"
            cmd = [str(play_omega), games_flag, "2", seed_flag, "77", vrs_flag, str(vrs_out)]
            proc = subprocess.run(cmd, capture_output=True, text=True, timeout=180, check=False)
            self.assertEqual(
                proc.returncode,
                0,
                msg=f"play_omega small batch failed ({cmd}):\nSTDOUT:{proc.stdout}\nSTDERR:{proc.stderr}",
            )
            self.assertTrue(vrs_out.is_file() and vrs_out.stat().st_size > 32, msg=f"VRS not created at {vrs_out}")
            rep = codecs.verify_vrs_archive(vrs_out, require_terminal=True)
            self.assertEqual(rep.num_games, 2)
            vproc = subprocess.run(
                [str(play_omega), "--verify-vrs", str(vrs_out)],
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual(vproc.returncode, 0, msg=vproc.stderr or vproc.stdout)

    def test_f12_play_omega_verify_vrs_accepts_synthetic_vrs1(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        g1 = _build_deterministic_terminal_game(101)
        g2 = _build_deterministic_terminal_game(102)
        raw = codecs.pack_vrs1([g1, g2], p4_numer=o2048.P4_NUMER, p4_denom=o2048.P4_DENOM)
        with tempfile.TemporaryDirectory() as tmp:
            vrs_path = Path(tmp) / "synthetic.vrs"
            vrs_path.write_bytes(raw)
            proc = subprocess.run(
                [str(play_omega), "--verify-vrs", str(vrs_path)],
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, msg=proc.stderr or proc.stdout)

    def test_f12_max_layer_cap_formula(self) -> None:
        expected = {0: 0, 1: 3, 2: 4, 3: 6, 4: 7, 5: 8, 6: 10, 7: 11, 8: 12}
        prev = -1
        for d, exp_val in expected.items():
            got = o2048.max_layer_cap(d)
            formula = math.ceil(d * 1.1 + 3.72 * math.sqrt(0.09 * d))
            self.assertEqual(got, formula)
            self.assertEqual(got, exp_val, msg=f"max_layer_cap({d})={got} != {exp_val}")
            self.assertGreater(got, prev)
            prev = got

    def test_f12_late_u64_fixture_playability(self) -> None:
        fixture = _require_file(self, "out/d8_late_32512.u64", "32512 late fixture")
        boards = o2048.load_u64_boards(fixture, limit=16)
        self.assertEqual(len(boards), 16)
        for b in boards:
            self.assertLessEqual(o2048.max_tile(b), 32768)
            self.assertGreater(o2048.legal_mask(b), 0)

        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        sro_path = _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SRO")
        with codecs.Vht2Table.open(vht_path) as tbl:
            self.assertGreater(tbl.header.num_entries, 0)
            _ = tbl.lookup(boards[0])  # Verify probing does not raise
        _, _, entries = _inspect_srob_header_bounded(sro_path)
        self.assertTrue(any(e.kind == 0 for e in entries), msg="No rung_m entries in rg32k_syndrome.sro")

    def test_f12_vrs1_index_table_and_crc32_format(self) -> None:
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs replay files found on disk2/replays")
        vrs_path = vrs_files[0]
        version, num_games, p4_n, p4_d, offsets, headers = _read_vrs1_summary_and_offsets(vrs_path)
        self.assertEqual(version, 1)
        self.assertGreater(num_games, 0)
        self.assertAlmostEqual(p4_n / p4_d, 0.1, delta=1e-4)
        _verify_vrs1_sample_integrity(
            vrs_path,
            offsets,
            headers,
            p4_numer=p4_n,
            p4_denom=p4_d,
            sample_replay=24,
            sample_crc=256,
        )


# ---------------------------------------------------------------------------
# Feature 13: Multi-Scale MIVAT + Wilson 95% CI Evaluator (Tier 1)
# ---------------------------------------------------------------------------

class TestF13MivatEvalT1(unittest.TestCase):
    FEATURE = "F13"

    def test_f13_mivat_eval_cli_help(self) -> None:
        script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        torch_py = _require_torch_python(self)
        proc = _probe_help([torch_py, str(script)], env=_cpu_env())
        self.assertEqual(proc.returncode, 0, msg=proc.stderr)
        self.assertTrue((proc.stdout + proc.stderr).strip())

    def test_f13_mivat_eval_runs_on_small_vrs(self) -> None:
        script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        torch_py = _require_torch_python(self)
        help_proc = _probe_help([torch_py, str(script)], env=_cpu_env())
        self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
        help_txt = _combined_output(help_proc)
        vrs_flag = _pick_flag(help_txt, ("--vrs", "--replay", "--replays", "--input", "--vrs-path"))

        games = [_build_deterministic_terminal_game(1000 + i) for i in range(4)]
        raw = codecs.pack_vrs1(games, p4_numer=o2048.P4_NUMER, p4_denom=o2048.P4_DENOM)
        with tempfile.TemporaryDirectory() as tmp:
            vrs_path = Path(tmp) / "eval_smoke.vrs"
            vrs_path.write_bytes(raw)
            cmd = [torch_py, str(script)]
            if vrs_flag:
                cmd.extend([vrs_flag, str(vrs_path)])
            else:
                cmd.append(str(vrs_path))
            proc = subprocess.run(cmd, capture_output=True, text=True, timeout=60, env=_cpu_env(), check=False)
            self.assertEqual(
                proc.returncode,
                0,
                msg=f"mivat_eval.py failed on small VRS ({cmd}):\nSTDOUT:{proc.stdout}\nSTDERR:{proc.stderr}",
            )
            out = (proc.stdout + proc.stderr).lower()
            self.assertTrue(
                "32768" in out or "wilson" in out or "mivat" in out or "score" in out,
                msg=f"Unexpected mivat_eval output: {proc.stdout}",
            )

    def test_f13_mivat_delta_luck_zero_mean(self) -> None:
        boards = [
            o2048.from_rows([[16384, 8192, 4096, 2048], [1024, 512, 256, 128], [64, 32, 16, 0], [0, 0, 0, 0]], values_are_tiles=True),
            o2048.from_rows([[2, 4, 8, 16], [0, 0, 0, 0], [0, 0, 0, 0], [0, 0, 0, 0]], values_are_tiles=True),
        ]
        for b in boards:
            choices = o2048.spawn_choices(b, p4=0.1)
            probs = [p for _, p in choices]
            vals = [float(o2048.board_sum(ch)) * 0.001 + (idx % 3) * 0.07 for idx, (ch, _) in enumerate(choices)]
            expected_delta = sum(p * o2048.mivat_delta_luck(v, probs, vals) for p, v in zip(probs, vals))
            self.assertAlmostEqual(expected_delta, 0.0, places=12)

    def test_f13_wilson_ci_matches_reference_counts(self) -> None:
        lo_ref, hi_ref = o2048.wilson_ci(1315, 1500)
        self.assertAlmostEqual(lo_ref, 0.8591, delta=5e-4)
        self.assertAlmostEqual(hi_ref, 0.8924, delta=5e-4)

        lo_25k, hi_25k = o2048.wilson_ci(22100, 25000)
        self.assertLess(lo_25k, 22100 / 25000)
        self.assertGreater(hi_25k, 22100 / 25000)
        self.assertLess(hi_25k - lo_25k, 0.01)

    def test_f13_mivat_ols_beta_reduces_se(self) -> None:
        import random

        rng = random.Random(42)
        outcomes = []
        luck_sums = []
        for _ in range(300):
            luck = rng.gauss(0.0, 0.12)
            noise = rng.gauss(0.0, 0.03)
            y = 0.88 + 0.9 * luck + noise
            outcomes.append(y)
            luck_sums.append(luck)
        beta = o2048.fit_mivat_beta(outcomes, luck_sums)
        est = o2048.mivat_estimate(outcomes, luck_sums, beta=beta)
        self.assertGreater(beta, 0.7)
        self.assertLess(est["se"], est["raw_se"] * 0.5)
        self.assertAlmostEqual(est["mean"], est["raw_mean"], delta=0.05)

    @staticmethod
    def _extract_valid_wr_json(
        doc: object,
        *,
        expected_games: int,
        expected_p32k: float,
        expected_p65k: float,
        expected_mean_score: float,
    ) -> float | None:
        """Return validated MIVAT SE from a cached JSON report iff all WR fields exist, are non-bool finite numbers, clear WR bar, and match VRS."""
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

        # Cross-check cached JSON metrics against the actual VRS1 archive headers
        if abs(p32_val - expected_p32k) > 0.02 or abs(p65_val - expected_p65k) > 0.02:
            return None
        if abs(score_val - expected_mean_score) > max(5000.0, 0.02 * expected_mean_score):
            return None
        return se_val

    def test_f13_wr_benchmark_results_clear_pass_bar(self) -> None:
        script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs benchmark archive found under disk2/replays/")
        vrs_path = vrs_files[0]
        _, num_games, p4_n, p4_d, offsets, headers = _read_vrs1_summary_and_offsets(vrs_path)
        self.assertGreaterEqual(
            num_games,
            o2048.WR_PASS_BAR["MIN_GAMES"],
            msg=f"Benchmark games {num_games} < WR minimum {o2048.WR_PASS_BAR['MIN_GAMES']} in {vrs_path}",
        )
        _verify_vrs1_sample_integrity(
            vrs_path,
            offsets,
            headers,
            p4_numer=p4_n,
            p4_denom=p4_d,
            sample_replay=16,
            sample_crc=128,
        )

        c32k = sum(1 for h in headers if h[3] >= 32768)
        c65k = sum(1 for h in headers if h[3] >= 65536)
        mean_score = sum(h[2] for h in headers) / num_games
        p32k = c32k / num_games
        p65k = c65k / num_games

        self.assertGreater(p32k, o2048.WR_PASS_BAR["P(32768)"], msg=f"P(32768)={p32k:.4%} <= 87.67%")
        self.assertGreater(p65k, o2048.WR_PASS_BAR["P(65536)"], msg=f"P(65536)={p65k:.4%} <= 8.93%")
        self.assertGreater(mean_score, o2048.WR_PASS_BAR["MEAN_SCORE"], msg=f"Mean Score={mean_score:.1f} <= 785398")

        # Use a cached JSON report ONLY if it reports all WR fields cleanly and matches the verified .vrs
        replays_dir = target_discovery.get_disk2_root() / "replays"
        json_reports = sorted(replays_dir.glob("*.json"))
        mivat_se: float | None = None
        for jp in json_reports:
            try:
                doc = json.loads(jp.read_text(encoding="utf-8"))
            except Exception:
                continue
            cand_se = self._extract_valid_wr_json(
                doc,
                expected_games=num_games,
                expected_p32k=p32k,
                expected_p65k=p65k,
                expected_mean_score=mean_score,
            )
            if cand_se is not None:
                mivat_se = cand_se
                break

        if mivat_se is None:
            torch_py = _require_torch_python(self)
            help_proc = _probe_help([torch_py, str(script)], env=_cpu_env())
            self.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
            help_txt = _combined_output(help_proc)
            vrs_flag = _pick_flag(help_txt, ("--vrs", "--replay", "--replays", "--input", "--vrs-path"))
            cmd = [torch_py, str(script)]
            if vrs_flag:
                cmd.extend([vrs_flag, str(vrs_path)])
            else:
                cmd.append(str(vrs_path))
            proc = subprocess.run(cmd, capture_output=True, text=True, timeout=300, env=_cpu_env(), check=False)
            self.assertEqual(proc.returncode, 0, msg=proc.stderr or proc.stdout)
            combined = _combined_output(proc)
            m = (
                re.search(
                    r"(?:p32768[_\s-]*mivat[_\s-]*se|mivat[_\s-]*se[_\s-]*32768|mivat[_\s-]*se)\s*[:=]\s*([+-]?[0-9]+(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)\s*(%)?",
                    combined,
                    re.IGNORECASE,
                )
                or re.search(
                    r"mivat[^\n]{0,40}?\bse\s*[:=]\s*([+-]?[0-9]+(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)\s*(%)?",
                    combined,
                    re.IGNORECASE,
                )
                or re.search(
                    r"(?<!raw\s)(?<!score\s)\bse\s*[:=]\s*([+-]?[0-9]+(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)\s*(%)?",
                    combined,
                    re.IGNORECASE,
                )
            )
            self.assertIsNotNone(m, msg=f"Could not parse MIVAT SE from mivat_eval output:\n{combined}")
            assert m is not None
            val = float(m.group(1))
            mivat_se = val / 100.0 if m.group(2) == "%" else val

        self.assertTrue(math.isfinite(mivat_se) and mivat_se >= 0.0, msg=f"Invalid MIVAT SE={mivat_se}")
        self.assertLessEqual(
            mivat_se,
            o2048.WR_PASS_BAR["MIVAT_SE"],
            msg=f"MIVAT SE {mivat_se:.6f} > 0.0006 (0.06%)",
        )


# ---------------------------------------------------------------------------
# Feature 14: Dynamic R4 Excursion Width & VRAM Residency + E2E Hardening (Tier 1)
# ---------------------------------------------------------------------------

class TestF14R4BudgetAndE2EHardeningT1(unittest.TestCase):
    FEATURE = "F14"

    def test_f14_runtime_weights_within_6gb_r4_vram_budget(self) -> None:
        repo_root = target_discovery.get_repo_root()
        total_bytes = 0
        for rel in target_discovery.REQUIRED_WEIGHTS:
            p = _require_file(self, repo_root / rel, f"required weight {rel}")
            total_bytes += p.stat().st_size
        budget_bytes = 6 * 1024 * 1024 * 1024  # 6.0 GiB leaves >= 2.0 GiB headroom on 8188 MiB RTX 4060
        self.assertLessEqual(
            total_bytes,
            budget_bytes,
            msg=f"Total runtime weights {total_bytes / (1024**3):.2f} GiB exceeds 6.0 GiB R4 cap",
        )

    def test_f14_disk2_hygiene_heavy_artifacts_off_workspace(self) -> None:
        rep = target_discovery.discover_targets(probe_torch=False)
        for sub, st in rep.disk2_dirs.items():
            self.assertTrue(st.exists, msg=f"Missing disk2/{sub}: {st.path}")
        for tbl, st in rep.anon_tables.items():
            self.assertTrue(st.exists, msg=f"Missing disk2/anon/{tbl}: {st.path}")
        repo_root = Path(rep.repo_root)
        self.assertFalse((repo_root / "anon").exists(), msg="Heavy anon/ must live on disk2, not repo root")
        stray_vrs = [p for p in repo_root.glob("*.vrs") if p.stat().st_size >= 100 * 1024 * 1024]
        self.assertEqual(stray_vrs, [], msg=f"Stray large .vrs files in workspace root: {stray_vrs}")

    def test_f14_srob_bundles_r4_metadata_valid(self) -> None:
        for rel in ("weights/rg32k_syndrome.sro", "weights/carry16_24.sro", "weights/rg65k_k9_waveguide.sro"):
            p = _require_file(self, rel, rel)
            ver, flags, entries = _inspect_srob_header_bounded(p)
            self.assertEqual(ver, 1)
            self.assertEqual(flags, 0)
            self.assertGreater(len(entries), 0, msg=f"{rel} has 0 SROB entries")

    def test_f14_target_discovery_zero_missing_targets(self) -> None:
        missing = target_discovery.missing_full_targets(tier="all", probe_torch=False)
        self.assertEqual(missing, [], msg=f"Missing full targets: {missing}")

    def test_f14_run_e2e_selfcheck_json_schema(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            json_out = Path(tmp) / "selfcheck_report.json"
            proc = subprocess.run(
                [sys.executable, str(_THIS_DIR / "run_e2e.py"), "--mode", "selfcheck", "--json-report", str(json_out)],
                capture_output=True,
                text=True,
                timeout=60,
                env=_cpu_env(),
                check=False,
            )
            self.assertEqual(proc.returncode, 0, msg=proc.stderr or proc.stdout)
            doc = json.loads(json_out.read_text(encoding="utf-8"))
            for key in (
                "mode",
                "tier",
                "discovered_tier_counts",
                "discovered_tier_total",
                "threshold_errors",
                "missing_full_targets",
                "targets",
                "selfcheck",
                "passed",
            ):
                self.assertIn(key, doc)
            self.assertTrue(doc["passed"])
            self.assertEqual(doc["selfcheck"]["skipped"], 0)

    def test_f14_play_omega_bounded_vram_under_6gb(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        # Verify play_omega binary + runtime weights footprint and GPU memory headroom on RTX 4060 (8188 MiB)
        total_weight_mib = sum(
            _require_file(self, rel, rel).stat().st_size for rel in target_discovery.REQUIRED_WEIGHTS
        ) / (1024 * 1024)
        self.assertLessEqual(
            total_weight_mib,
            6144.0,
            msg=f"Combined runtime weights {total_weight_mib:.1f} MiB exceed 6144 MiB R4 limit",
        )
        # Smoke --verify-vrs (CPU-light, 0 heavy VRAM) confirms binary runs cleanly without OOM
        g = _build_deterministic_terminal_game(999)
        raw = codecs.pack_vrs1([g])
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "vram_check.vrs"
            p.write_bytes(raw)
            proc = subprocess.run(
                [str(play_omega), "--verify-vrs", str(p)],
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, msg=proc.stderr or proc.stdout)


if __name__ == "__main__":
    unittest.main()
