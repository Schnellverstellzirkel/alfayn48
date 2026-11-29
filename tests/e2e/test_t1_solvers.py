"""Tier 1 (Contract & Smoke) opaque-box E2E tests for Features F1-F8 (Offline Solvers & Compression).

48 tests total (6 per feature across F1..F8).
Strictly Python 3.12 stdlib + tests.e2e.{oracle_2048,binary_codecs,target_discovery}.
Zero module-import-time file/GPU/subprocess probes; zero @unittest.skip; < 1 GB VRAM.
"""

from __future__ import annotations

import math
import mmap
import os
import re
import struct
import subprocess
import tempfile
import unittest
from pathlib import Path

from tests.e2e import binary_codecs as codecs
from tests.e2e import oracle_2048 as o2048
from tests.e2e import target_discovery as td

_LARGE_SRO_THRESHOLD = 64 * 1024 * 1024


def _repo_root() -> Path:
    return td.get_repo_root()


def _disk2_root() -> Path:
    return td.get_disk2_root()


def _bin_path(name: str) -> Path:
    return _repo_root() / "target" / "release" / name


def _run_cli(
    args: list[str],
    *,
    timeout: float = 30.0,
) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        args,
        cwd=str(_repo_root()),
        capture_output=True,
        text=True,
        timeout=timeout,
        check=False,
    )


def _assert_no_crash(
    tc: unittest.TestCase,
    proc: subprocess.CompletedProcess[str],
    label: str,
) -> None:
    tc.assertNotIn(
        proc.returncode,
        (-6, 134, -11, 139),
        f"{label} crashed with signal-style code {proc.returncode}; stderr={proc.stderr!r}",
    )
    tc.assertNotIn(
        "panicked at",
        proc.stderr,
        f"{label} panicked: stderr={proc.stderr!r}",
    )


def _build_blk_ranker(g: int, k: int, rows: int = 4):
    """Exact generating-function ranker matching IC-1 Blk::rank(h, c)."""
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


def _spot_read_anon_prob(
    anon_dir: Path,
    meta: codecs.AnonMeta,
    b_u64: int,
    sym_table: tuple[list[int], dict[int, tuple[int, int]], dict[int, int]],
    rank_fn,
) -> float | None:
    """Memory-safe O(1) seek read from U{h}.bin for a single u64 board."""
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
    with u_path.open("rb") as f:
        f.seek(p * meta.nl + l)
        raw = f.read(1)
    if len(raw) != 1:
        raise codecs.CodecError(f"Short read at p={p}, l={l} in {u_path}")
    return o2048.decode_u8(raw[0])


def _inspect_srob_safe(path: Path) -> tuple[codecs.SrobBundle, list[tuple[codecs.SrobEntry, int, int, int, int, int, int]]]:
    """Validate an SROB file without unpacking multi-hundred-MB chunk arrays into Python tuples."""
    if not path.is_file():
        raise FileNotFoundError(f"Missing SRO file: {path}")
    fsize = path.stat().st_size
    if fsize < codecs.SROB_HEADER_STRUCT.size:
        raise codecs.CodecError(f"SROB file too small: {path} ({fsize} bytes)")

    if fsize <= _LARGE_SRO_THRESHOLD:
        bundle = codecs.unpack_srob(path.read_bytes(), parse_chunks=True)
        headers = []
        for ent in bundle.entries:
            ch = ent.chunk
            assert ch is not None
            headers.append(
                (ent, codecs.MAGIC_SRO1, ch.rung_id, ch.l1_blocks, ch.l2_blocks, ch.seed_l1, ch.seed_l2)
            )
        return bundle, headers

    with path.open("rb") as f:
        mm = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        try:
            bundle = codecs.unpack_srob(mm, parse_chunks=False)
            headers = []
            ranges: list[tuple[int, int]] = []
            for ent in bundle.entries:
                if ent.byte_offset % 64 != 0:
                    raise codecs.CodecError(f"SRO1 byte_offset={ent.byte_offset} not 64-byte aligned")
                if ent.byte_offset + ent.byte_len > fsize:
                    raise codecs.CodecError(f"SRO1 chunk exceeds file size at {ent.byte_offset}")
                if ent.byte_offset + codecs.SRO1_HEADER_STRUCT.size > fsize:
                    raise codecs.CodecError(f"Truncated SRO1 header at offset {ent.byte_offset}")
                magic, rung_id, l1_blocks, l2_blocks, seed_l1, seed_l2 = codecs.SRO1_HEADER_STRUCT.unpack_from(
                    mm, ent.byte_offset
                )
                if magic != codecs.MAGIC_SRO1:
                    raise codecs.CodecError(f"Bad SRO1 magic at {ent.byte_offset}: 0x{magic:08X}")
                if rung_id != ent.id:
                    raise codecs.CodecError(
                        f"SROB entry id={ent.id} != SRO1 rung_id={rung_id}"
                    )
                u_len = codecs.SRO1_HEADER_STRUCT.size + 40 * l1_blocks + 16 * l2_blocks
                p_len = (u_len + 63) & ~63
                if ent.byte_len < u_len or ent.byte_len > p_len:
                    raise codecs.CodecError(
                        f"SRO1 byte_len={ent.byte_len} outside [{u_len}, {p_len}]"
                    )
                ranges.append((ent.byte_offset, ent.byte_offset + ent.byte_len))
                headers.append((ent, magic, rung_id, l1_blocks, l2_blocks, seed_l1, seed_l2))
            ranges.sort()
            for (_, e0), (s1, _) in zip(ranges, ranges[1:]):
                if s1 < e0:
                    raise codecs.CodecError(f"Overlapping SRO1 chunks at {s1} < {e0}")
            return bundle, headers
        finally:
            mm.close()


def _sample_m224_boards(limit: int = 512) -> list[int]:
    """Deterministically generate valid m=224 (28,672 = {16384, 8192, 4096}, K=3, G=7) boards."""
    rng = o2048.SplitMix64(224_28672)
    boards: list[int] = []
    seen: set[int] = set()
    cores = (
        (0, 1, 2),
        (0, 1, 4),
        (0, 4, 8),
        (0, 1, 5),
        (1, 2, 5),
    )
    attempts = 0
    while len(boards) < limit and attempts < limit * 8:
        attempts += 1
        if attempts <= len(cores) * 20:
            c0, c1, c2 = cores[attempts % len(cores)]
            perm_rest = [i for i in range(16) if i not in (c0, c1, c2)]
            for i in range(len(perm_rest) - 1, 0, -1):
                j = rng.next_u64() % (i + 1)
                perm_rest[i], perm_rest[j] = perm_rest[j], perm_rest[i]
            pos = [c0, c1, c2, *perm_rest]
        else:
            pos = list(range(16))
            for i in range(15, 0, -1):
                j = rng.next_u64() % (i + 1)
                pos[i], pos[j] = pos[j], pos[i]
        cells = [0] * 16
        cells[pos[0]] = 14
        cells[pos[1]] = 13
        cells[pos[2]] = 12
        n_small = 2 + int(rng.next_u64() % 11)
        for idx in range(n_small):
            cells[pos[3 + idx]] = 1 + int(rng.next_u64() % 6)
        b = o2048.board16_to_u64(cells)
        if b not in seen and o2048.legal_mask(b, max_exp_cap=15) != 0:
            seen.add(b)
            boards.append(b)
    return boards


def _sample_vht2_slots(
    tbl: codecs.Vht2Table,
    target_hits: int = 512,
    max_probes: int = 1_048_576,
) -> list[tuple[int, int, int, int]]:
    """Sample occupied VHT2 slots via public tbl.slot_value(slot), returning (slot, tag20, q_u8, cmask4)."""
    n = tbl.header.num_slots
    mask = n - 1
    probes = min(n, max_probes)
    step = 1 if n <= max_probes else 0x9E3779B9
    out: list[tuple[int, int, int, int]] = []
    for i in range(probes):
        slot = (i * step) & mask
        raw = tbl.slot_value(slot)
        if raw == 0:
            continue
        tag20 = (raw >> 12) & 0xFFFFF
        q_u8 = (raw >> 4) & 0xFF
        cmask4 = raw & 0xF
        out.append((slot, tag20, q_u8, cmask4))
        if len(out) >= target_hits:
            break
    return out


def _sample_sro1_payload_stats(
    buf: bytes | mmap.mmap,
    byte_offset: int,
    l1_blocks: int,
    l2_blocks: int,
    sample_blocks: int = 64,
) -> tuple[int, int, int, int, int, int]:
    """O(1)-memory sample of F1 and R2 Ribbon payload words from an SRO1 chunk."""
    f1_off = byte_offset + codecs.SRO1_HEADER_STRUCT.size
    r2_off = f1_off + 40 * l1_blocks
    f1_nz = 0
    f1_pop = 0
    f1_bits = 0
    if l1_blocks > 0:
        n_samp = min(sample_blocks, l1_blocks)
        for s_idx in range(n_samp):
            blk = (s_idx * l1_blocks) // n_samp
            words = struct.unpack_from("<5Q", buf, f1_off + 40 * blk)
            for w in words:
                if w != 0:
                    f1_nz += 1
                    f1_pop += w.bit_count()
            f1_bits += 5 * 64
    r2_nz = 0
    r2_pop = 0
    r2_bits = 0
    if l2_blocks > 0:
        n_samp = min(sample_blocks, l2_blocks)
        for s_idx in range(n_samp):
            blk = (s_idx * l2_blocks) // n_samp
            words = struct.unpack_from("<2Q", buf, r2_off + 16 * blk)
            for w in words:
                if w != 0:
                    r2_nz += 1
                    r2_pop += w.bit_count()
            r2_bits += 2 * 64
    return f1_nz, f1_pop, f1_bits, r2_nz, r2_pop, r2_bits


def _assert_srob_payloads_nontrivial(
    tc: unittest.TestCase,
    path: Path,
    bundle: codecs.SrobBundle,
    headers: list[tuple[codecs.SrobEntry, int, int, int, int, int, int]],
    *,
    kinds: set[int],
    min_total_bytes: int = 0,
) -> None:
    """Verify sampled F1/R2 Banded-Ribbon payloads in an SROB bundle are non-trivial."""
    selected = [h for h in headers if h[0].kind in kinds]
    tc.assertGreater(len(selected), 0, f"No entries with kind in {sorted(kinds)} in {path}")
    total_bytes = sum(h[0].byte_len for h in selected)
    tc.assertGreaterEqual(
        total_bytes,
        min_total_bytes,
        f"{path}: total bytes {total_bytes} < {min_total_bytes} for kinds={sorted(kinds)}",
    )
    fsize = path.stat().st_size
    tot_f1_nz = 0
    tot_f1_pop = 0
    tot_f1_bits = 0
    tot_r2_nz = 0
    tot_r2_pop = 0
    tot_r2_bits = 0
    with path.open("rb") as f:
        buf: bytes | mmap.mmap = (
            f.read() if fsize <= _LARGE_SRO_THRESHOLD else mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        )
        try:
            for ent, _, _, l1_blocks, l2_blocks, _, _ in selected:
                f1_nz, f1_pop, f1_bits, r2_nz, r2_pop, r2_bits = _sample_sro1_payload_stats(
                    buf, ent.byte_offset, l1_blocks, l2_blocks
                )
                if l1_blocks >= 4:
                    tc.assertGreater(f1_nz, 0, f"{path} entry id={ent.id}: all-zero F1 payload")
                if l2_blocks >= 4:
                    tc.assertGreater(r2_nz, 0, f"{path} entry id={ent.id}: all-zero R2 payload")
                tot_f1_nz += f1_nz
                tot_f1_pop += f1_pop
                tot_f1_bits += f1_bits
                tot_r2_nz += r2_nz
                tot_r2_pop += r2_pop
                tot_r2_bits += r2_bits
        finally:
            if isinstance(buf, mmap.mmap) and not buf.closed:
                buf.close()
    tc.assertGreater(tot_f1_nz, 0, f"{path}: F1 Ribbon payload is completely zero")
    tc.assertGreater(tot_r2_nz, 0, f"{path}: R2 Ribbon payload is completely zero")
    if tot_f1_bits > 0:
        f1_ratio = tot_f1_pop / tot_f1_bits
        tc.assertGreaterEqual(f1_ratio, 0.05, f"{path}: F1 bit density {f1_ratio:.4f} too low")
        tc.assertLessEqual(f1_ratio, 0.95, f"{path}: F1 bit density {f1_ratio:.4f} too high")
    if tot_r2_bits > 0:
        r2_ratio = tot_r2_pop / tot_r2_bits
        tc.assertGreaterEqual(r2_ratio, 0.05, f"{path}: R2 bit density {r2_ratio:.4f} too low")
        tc.assertLessEqual(r2_ratio, 0.95, f"{path}: R2 bit density {r2_ratio:.4f} too high")


def _board_from_tiles(rows: list[list[int]]) -> int:
    return o2048.board16_to_u64(o2048.from_rows(rows, values_are_tiles=True))


def _giant_stats(b_u64: int, threshold_exp: int = 7) -> tuple[int, int, int, int, list[int]]:
    """Return (giant_sum, k_count, m16_mask, dup_mask, sorted_giant_exps)."""
    cells = o2048.u64_to_board16(b_u64)
    g_sum = 0
    m16 = 0
    seen = 0
    dup = 0
    exps: list[int] = []
    for i, e in enumerate(cells):
        if e >= threshold_exp:
            g_sum += 1 << e
            m16 |= 1 << i
            if (seen >> e) & 1:
                dup |= 1 << e
            seen |= 1 << e
            exps.append(e)
    exps.sort(reverse=True)
    return g_sum, len(exps), m16, dup, exps


def _base_policy_d0_ref(b_u64: int) -> int | None:
    """Reference pure-ALU 1-ply deterministic base policy matching IC-2 contract."""
    best_d = None
    best_score = -1e30
    for d in range(4):
        nb, merge_sc, legal = o2048.move_u64(b_u64, d, max_exp_cap=15)
        if not legal:
            continue
        cells = o2048.u64_to_board16(nb)
        empties = sum(1 for e in cells if e == 0)
        corner_max = max(cells[0], cells[3], cells[12], cells[15])
        mono = 0
        for r in range(4):
            row = [cells[4 * r + c] for c in range(4)]
            if row == sorted(row) or row == sorted(row, reverse=True):
                mono += 1
        sc = empties * 100.0 + merge_sc * 0.1 + corner_max * 10.0 + mono * 5.0
        if best_d is None or sc > best_score:
            best_score = sc
            best_d = d
    return best_d


class TestF1AnonAtlasT1(unittest.TestCase):
    FEATURE = "F1"

    _ATLAS_SPECS = (
        ("free7-64", 6, 9, 1465, 112, 95, 0.87729),
        ("free8-64", 6, 8, 1674, 128, 111, 0.99865),
        ("free7-128", 7, 9, 1465, 224, 175, 0.37428),
        ("free8-128", 7, 8, 1674, 256, 207, 0.89752),
        ("free9-256", 8, 7, 1465, 576, 447, 0.89486),
    )

    def test_f1_blk_gpu_size_all_five_atlas_configs(self) -> None:
        blk_gpu = _bin_path("blk_gpu")
        self.assertTrue(blk_gpu.is_file() and os.access(blk_gpu, os.X_OK), f"Missing {blk_gpu}")
        for name, g, k, nl, hmax, _, _ in self._ATLAS_SPECS:
            proc = _run_cli([str(blk_gpu), str(g), str(k), "--sym", "--u8", "--size"])
            _assert_no_crash(self, proc, f"blk_gpu --size {name}")
            self.assertEqual(proc.returncode, 0, f"{name}: {proc.stderr}")
            expected_states = sum(codecs.blk_layer_lengths(g, k)[1:]) * nl
            self.assertIn(f"G={g}, K={k}", proc.stdout, proc.stdout)
            self.assertIn(f"{nl} layouts", proc.stdout, proc.stdout)
            self.assertIn(f"h_start={hmax}/{hmax}", proc.stdout, proc.stdout)
            self.assertIn(f"{expected_states} states", proc.stdout, proc.stdout)

    def test_f1_anon_meta_txt_all_five_tables(self) -> None:
        anon_root = _disk2_root() / "anon"
        for name, g, k, nl, hmax, _, _ in self._ATLAS_SPECS:
            meta_path = anon_root / name / "meta.txt"
            self.assertTrue(meta_path.is_file(), f"Missing {meta_path}")
            meta = codecs.parse_anon_meta(meta_path.read_text(encoding="utf-8"), require_quad_u8=True)
            self.assertEqual(meta.rows, 4, name)
            self.assertEqual((meta.g, meta.k, meta.nl, meta.hmax), (g, k, nl, hmax), name)
            self.assertEqual(meta.h_start, hmax, name)
            self.assertTrue(meta.usesym, name)
            self.assertEqual(meta.only, "all", name)
            self.assertEqual(meta.compand, "quad_u8", name)

    def test_f1_anon_layer_files_exact_byte_sizes(self) -> None:
        anon_root = _disk2_root() / "anon"
        for name, g, k, nl, hmax, expected_nz, _ in self._ATLAS_SPECS:
            d = anon_root / name
            self.assertFalse((d / "U0.bin").exists(), f"{name}: U0.bin should not exist")
            lengths = codecs.blk_layer_lengths(g, k)
            self.assertEqual(len(lengths) - 1, hmax)
            nz_count = 0
            for h in range(1, hmax + 1):
                p = d / f"U{h}.bin"
                if lengths[h] == 0:
                    self.assertFalse(p.exists(), f"{name}: empty layer U{h}.bin should be omitted")
                else:
                    nz_count += 1
                    self.assertTrue(p.is_file(), f"{name}: missing nonzero layer {p}")
                    self.assertEqual(
                        p.stat().st_size,
                        lengths[h] * nl,
                        f"{name} U{h}.bin size mismatch",
                    )
            self.assertEqual(nz_count, expected_nz, name)

    def test_f1_universal_bellman_constants_match_plan(self) -> None:
        anon_root = _disk2_root() / "anon"
        for name, g, k, nl, _, _, expected_best in self._ATLAS_SPECS:
            d = anon_root / name
            u1 = (d / "U1.bin").read_bytes()
            u2 = (d / "U2.bin").read_bytes()
            n, _, rank = _build_blk_ranker(g, k)
            best = -1.0
            for l in range(nl):
                tot = 0.0
                for j in range(n):
                    p1 = rank(1, 1 << (4 * j))
                    p2 = rank(2, 2 << (4 * j))
                    v1 = o2048.decode_u8(u1[p1 * nl + l])
                    v2 = o2048.decode_u8(u2[p2 * nl + l])
                    tot += 0.9 * v1 + 0.1 * v2
                val = tot / n
                if val > best:
                    best = val
            self.assertAlmostEqual(
                best,
                expected_best,
                delta=0.002,
                msg=f"{name}: computed {best:.5f} vs PLAN {expected_best:.5f}",
            )

    def test_f1_blk_gpu_v8out_tiny_solve_roundtrip(self) -> None:
        blk_gpu = _bin_path("blk_gpu")
        with tempfile.TemporaryDirectory(prefix="alfayn_t1_f1_v8_") as tmp:
            out_dir = Path(tmp) / "v8"
            proc = _run_cli([str(blk_gpu), "3", "12", "--sym", "--u8", "--v8out", str(out_dir)])
            _assert_no_crash(self, proc, "blk_gpu 3 12 --v8out")
            self.assertEqual(proc.returncode, 0, proc.stderr)
            meta, checked = codecs.validate_anon_dir(out_dir, require_quad_u8=True)
            self.assertEqual((meta.g, meta.k, meta.hmax, meta.compand), (3, 12, 8, "quad_u8"))
            self.assertGreater(len(checked), 0)
            m = re.search(r"start value: best ([0-9.]+)", proc.stdout)
            self.assertIsNotNone(m, proc.stdout)
            reported_best = float(m.group(1))
            n, _, rank = _build_blk_ranker(3, 12)
            u1 = (out_dir / "U1.bin").read_bytes()
            u2 = (out_dir / "U2.bin").read_bytes()
            comp_best = max(
                sum(
                    0.9 * o2048.decode_u8(u1[rank(1, 1 << (4 * j)) * meta.nl + l])
                    + 0.1 * o2048.decode_u8(u2[rank(2, 2 << (4 * j)) * meta.nl + l])
                    for j in range(n)
                )
                / n
                for l in range(meta.nl)
            )
            self.assertAlmostEqual(comp_best, reported_best, delta=1e-4)

    def test_f1_blk_gpu_maskout_valmask_backwards_compat(self) -> None:
        blk_gpu = _bin_path("blk_gpu")
        only_mask = "XXXX/XXXX/XXX./...."
        with tempfile.TemporaryDirectory(prefix="alfayn_t1_f1_mk_") as tmp:
            mk_dir = Path(tmp) / "mk"
            vm_dir = Path(tmp) / "vm"
            p1 = _run_cli([str(blk_gpu), "4", "11", "--only", only_mask, "--sym", "--maskout", str(mk_dir)])
            _assert_no_crash(self, p1, "blk_gpu --maskout")
            self.assertEqual(p1.returncode, 0, p1.stderr)
            meta1 = codecs.parse_anon_meta((mk_dir / "meta.txt").read_text(), require_quad_u8=False)
            self.assertEqual((meta1.g, meta1.k, meta1.nl, meta1.format_kind), (4, 11, 1, "positional"))
            lengths = codecs.blk_layer_lengths(4, 11)
            for h in range(1, meta1.hmax + 1):
                if lengths[h] > 0:
                    lp = mk_dir / f"L{h}.bin"
                    self.assertTrue(lp.is_file(), f"Missing {lp}")
                    self.assertEqual(lp.stat().st_size, (lengths[h] * meta1.nl + 1) // 2)

            p2 = _run_cli(
                [str(blk_gpu), "4", "11", "--only", only_mask, "--sym", "--valmask", "--maskout", str(vm_dir)]
            )
            _assert_no_crash(self, p2, "blk_gpu --valmask")
            self.assertEqual(p2.returncode, 0, p2.stderr)
            for h in range(1, meta1.hmax + 1):
                if lengths[h] > 0:
                    vp = vm_dir / f"V{h}.bin"
                    self.assertTrue(vp.is_file(), f"Missing {vp}")
                    self.assertEqual(vp.stat().st_size, lengths[h] * meta1.nl)


class TestF2CascadeRungOdometerT1(unittest.TestCase):
    FEATURE = "F2"

    def test_f2_odometer_rung_partition_224_to_255(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        bundle, _ = _inspect_srob_safe(sro_path)
        rung_entries = {e.id: e for e in bundle.entries if e.kind == 0}
        for m in range(224, 256):
            giant_sum = 128 * m
            self.assertGreaterEqual(giant_sum, 28672)
            self.assertLess(giant_sum, 32768)
            k = m.bit_count()
            self.assertGreaterEqual(k, 3)
            self.assertLessEqual(k, 8)
            self.assertEqual(codecs.blk_hmax(7, k), (16 - k) * 32)
            self.assertIn(m, rung_entries, f"Missing odometer rung m={m} in {sro_path}")

    def test_f2_srob_contains_all_32_odometer_rungs(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        bundle, _ = _inspect_srob_safe(sro_path)
        self.assertEqual(bundle.version, 1)
        self.assertEqual(bundle.flags, 0)
        kind0 = [e for e in bundle.entries if e.kind == 0]
        by_id = {e.id: e for e in kind0}
        self.assertEqual(set(range(224, 256)) - set(by_id.keys()), set())
        for m in range(224, 256):
            ent = by_id[m]
            self.assertEqual(ent.g_exp, 7, f"m={m} expected g_exp=7")
            self.assertEqual(ent.k_req, m.bit_count(), f"m={m} expected k_req={m.bit_count()}")

    def test_f2_m16_footprint_grouping_and_d4_uniqueness(self) -> None:
        checked = 0
        for rel in ("out/d8_late_31744.u64", "out/d8_late_32512.u64"):
            for b in o2048.iter_u64_boards(_repo_root() / rel, limit=2000):
                g_sum, k, m16, dup, _ = _giant_stats(b, threshold_exp=7)
                if dup != 0 or g_sum < 28672 or g_sum >= 32768:
                    continue
                m = g_sum // 128
                self.assertEqual(g_sum, 128 * m)
                self.assertEqual(k, m.bit_count())
                self.assertEqual(m16.bit_count(), k)
                cb = o2048.canon_board(b)
                _, ck, cm16, cdup, _ = _giant_stats(cb, threshold_exp=7)
                self.assertEqual((ck, cdup, cm16.bit_count()), (k, 0, k))
                for s in range(8):
                    self.assertEqual(o2048.canon_board(o2048.fsym(b, s)), cb)
                checked += 1
        self.assertGreater(checked, 100)

    def test_f2_g7_small_tile_content_bound_on_rungs(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            for _, tag20, q_u8, cmask4 in sampled:
                self.assertGreaterEqual(tag20, 1)
                self.assertGreaterEqual(q_u8, 0)
                self.assertLessEqual(q_u8, 255)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)
            self.assertTrue(any(q > 0 for _, _, q, _ in sampled), "All sampled .vht2 slots have q=0")

            probe_boards: list[int] = _sample_m224_boards(512)
            for rel in ("out/d8_late_30720.u64", "out/d8_late_31744.u64", "out/d8_late_32512.u64"):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=1000))
            for b in probe_boards:
                res = tbl.lookup(b)
                if res is None:
                    continue
                q_u8, cmask4, log_s = res
                self.assertGreaterEqual(q_u8, 0)
                self.assertLessEqual(q_u8, 255)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)
                self.assertGreaterEqual(log_s, -30.0)
                self.assertLessEqual(log_s, 0.0)
                g_sum, k, _, dup, _ = _giant_stats(b, threshold_exp=7)
                if dup == 0 and 28672 <= g_sum < 32768:
                    cells = o2048.u64_to_board16(b)
                    small = [e for e in cells if e < 7]
                    self.assertEqual(len(small), 16 - k)

    def test_f2_odometer_layer_size_matches_blk_dp(self) -> None:
        expected = {
            9: (13202, 823542),
            8: (83328, 5764800),
            7: (529908, 40353606),
            6: (3374008, 282475248),
        }
        for k, (exp_peak, exp_total) in expected.items():
            lengths = codecs.blk_layer_lengths(7, k)
            self.assertEqual(max(lengths[1:]), exp_peak, f"G=7, K={k} peak mismatch")
            self.assertEqual(sum(lengths[1:]), exp_total, f"G=7, K={k} total mismatch")

    def test_f2_seed_topologies_representable_in_m(self) -> None:
        # Row-B (m=254, K=7), Lock-4 (m=252, K=6), Square (m=248, K=5), Canal (m=255, K=8)
        topologies = [
            (254, [[16384, 8192, 4096, 2048], [1024, 512, 256, 64], [0, 0, 0, 0], [0, 0, 0, 0]]),
            (252, [[16384, 8192, 4096, 0], [2048, 1024, 512, 0], [64, 32, 0, 0], [0, 0, 0, 0]]),
            (248, [[16384, 8192, 0, 0], [4096, 2048, 0, 0], [1024, 64, 0, 0], [0, 0, 0, 0]]),
            (255, [[0, 16384, 0, 8192], [4096, 2048, 0, 1024], [512, 256, 0, 128], [64, 0, 0, 0]]),
        ]
        for m, grid in topologies:
            b = _board_from_tiles(grid)
            g_sum, k, m16, dup, _ = _giant_stats(b, threshold_exp=7)
            self.assertEqual(dup, 0)
            self.assertEqual(g_sum, 128 * m)
            self.assertEqual(k, m.bit_count())
            self.assertEqual(m16.bit_count(), k)
            h = sum(codecs.blk_half_val(e) for e in o2048.u64_to_board16(b) if e < 7)
            self.assertLessEqual(h, codecs.blk_hmax(7, k))


class TestF3FibreVectorizationT1(unittest.TestCase):
    FEATURE = "F3"

    def test_f3_fibre_rg_binary_exists_and_help_clean(self) -> None:
        fibre_rg = _bin_path("fibre_rg")
        self.assertTrue(fibre_rg.is_file() and os.access(fibre_rg, os.X_OK), f"Missing {fibre_rg}")
        proc = _run_cli([str(fibre_rg), "--help"], timeout=10.0)
        _assert_no_crash(self, proc, "fibre_rg --help")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertGreater(len(proc.stdout.strip() + proc.stderr.strip()), 0)

    def test_f3_disk2_rungs_artifacts_exist(self) -> None:
        rungs_dir = _disk2_root() / "rungs"
        self.assertTrue(rungs_dir.is_dir(), f"Missing {rungs_dir}")
        entries = [p for p in rungs_dir.rglob("*") if p.is_file()]
        self.assertGreater(len(entries), 0, f"No artifact files found in {rungs_dir}")
        sizes = [(p, p.stat().st_size) for p in entries]
        total_bytes = sum(sz for _, sz in sizes)
        self.assertGreaterEqual(
            total_bytes,
            1024 * 1024,
            f"Expected >= 1 MiB of rung artifacts in {rungs_dir}, got {total_bytes} bytes",
        )
        largest_path, largest_sz = max(sizes, key=lambda item: item[1])
        self.assertGreaterEqual(
            largest_sz,
            64 * 1024,
            f"Largest artifact {largest_path} is only {largest_sz} bytes (< 64 KiB)",
        )
        binary_entries = [
            (p, sz)
            for p, sz in sizes
            if p.suffix.lower() not in (".txt", ".md", ".log", ".json") and sz >= 64 * 1024
        ]
        self.assertGreater(
            len(binary_entries),
            0,
            f"Expected >= 1 non-text binary artifact >= 64 KiB in {rungs_dir}",
        )
        with largest_path.open("rb") as f:
            head = f.read(4096)
            f.seek(largest_sz // 2)
            mid = f.read(4096)
        self.assertTrue(any(b != 0 for b in head) or any(b != 0 for b in mid), f"{largest_path} sampled all-zero")

    def test_f3_footprint_partition_covers_excursion_graph(self) -> None:
        groups: dict[tuple[int, int], set[int]] = {}
        total_arrs = 0
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=2000):
            g_sum, k, _, dup, _ = _giant_stats(b, threshold_exp=7)
            if dup != 0 or g_sum < 28672 or g_sum >= 32768:
                continue
            cb = o2048.canon_board(b)
            _, ck, cm16, _, _ = _giant_stats(cb, threshold_exp=7)
            canon_fp, _ = _canon_layout_mask(cm16)
            self.assertEqual(canon_fp.bit_count(), ck)
            arr_key = o2048.board16_to_u64([e if e >= 7 else 0 for e in o2048.u64_to_board16(cb)])
            groups.setdefault((ck, canon_fp), set()).add(arr_key)
        all_arrs: list[int] = []
        for s in groups.values():
            all_arrs.extend(s)
            total_arrs += len(s)
        self.assertGreater(total_arrs, 0)
        self.assertEqual(len(all_arrs), len(set(all_arrs)), "Footprint buckets must be disjoint")

    def test_f3_pass_v_giant_tile_multiset_preservation(self) -> None:
        checked = 0
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=500):
            _, _, _, dup, exps_before = _giant_stats(b, threshold_exp=7)
            if dup != 0 or not exps_before:
                continue
            for d in range(4):
                nb, _, legal = o2048.move_u64(b, d, max_exp_cap=15)
                if not legal:
                    continue
                _, _, _, dup_after, exps_after = _giant_stats(nb, threshold_exp=7)
                if dup_after == 0 and len(exps_after) == len(exps_before):
                    self.assertEqual(exps_after, exps_before)
                    self.assertEqual(
                        _giant_stats(o2048.canon_board(nb), 7)[4],
                        exps_after,
                    )
                    checked += 1
        self.assertGreater(checked, 50)

    def test_f3_pass_a_spawn_halfsum_transition_invariant(self) -> None:
        checked = 0
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_31744.u64", limit=500):
            _, k, m16, dup, _ = _giant_stats(b, threshold_exp=7)
            if dup != 0 or k == 0:
                continue
            cells = o2048.u64_to_board16(b)
            empties = [i for i, e in enumerate(cells) if e == 0]
            if not empties:
                continue
            h0 = sum(codecs.blk_half_val(e) for e in cells if e < 7)
            j = empties[0]
            b2 = b | (1 << (4 * j))
            b4 = b | (2 << (4 * j))
            h2 = sum(codecs.blk_half_val(e) for e in o2048.u64_to_board16(b2) if e < 7)
            h4 = sum(codecs.blk_half_val(e) for e in o2048.u64_to_board16(b4) if e < 7)
            self.assertEqual(h2, h0 + 1)
            self.assertEqual(h4, h0 + 2)
            self.assertEqual(_giant_stats(b2, 7)[2], m16)
            self.assertEqual(_giant_stats(b4, 7)[2], m16)
            checked += 1
        self.assertGreater(checked, 50)

    def test_f3_rg32k_syndrome_fibre_sro1_headers_valid(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        bundle, headers = _inspect_srob_safe(sro_path)
        kind0 = [h for h in headers if h[0].kind == 0]
        self.assertEqual(len(kind0), 32)
        for ent, magic, rung_id, l1_blocks, l2_blocks, _, _ in kind0:
            self.assertEqual(magic, codecs.MAGIC_SRO1)
            self.assertEqual(rung_id, ent.id)
            self.assertEqual(ent.byte_offset % 64, 0)
            self.assertGreater(l1_blocks + l2_blocks, 0)
        _assert_srob_payloads_nontrivial(
            self, sro_path, bundle, headers, kinds={0}, min_total_bytes=512 * 1024
        )


class TestF4ZipperBridgesT1(unittest.TestCase):
    FEATURE = "F4"

    def test_f4_even_rung_handoff_no_dup_128(self) -> None:
        # m = 254 (sum_giant = 32,512, K=7 distinct >= 256). Merging 64+64->128 yields m=255 (32,640, K=8, 0 dups).
        checked = 0
        for pos in range(100):
            row3 = [6, 6, 0, 0] if pos % 2 == 0 else [0, 6, 6, 0]
            cells = [14, 13, 12, 11, 10, 9, 8, 1, 2, 3, 1, 2, *row3]
            b = o2048.board16_to_u64(cells)
            nb, sc, legal = o2048.move_u64(b, o2048.DIR_LEFT, max_exp_cap=15)
            self.assertTrue(legal)
            self.assertGreaterEqual(sc, 128)
            g_sum, k, _, dup, _ = _giant_stats(nb, threshold_exp=7)
            self.assertEqual(dup, 0)
            self.assertEqual(g_sum, 128 * 255)
            self.assertEqual(k, 8)
            checked += 1
        self.assertEqual(checked, 100)

    def test_f4_odd_rung_zipper_bridge_entries_in_srob(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        bundle, _ = _inspect_srob_safe(sro_path)
        zippers = [e for e in bundle.entries if e.kind == 1]
        self.assertGreaterEqual(
            len(zippers),
            15,
            "Expected >= 15 kind=1 zipper_bridge entries covering odd transitions 225..253",
        )
        self.assertEqual(len({e.id for e in zippers}), len(zippers), "Duplicate kind=1 zipper IDs")
        for ent in zippers:
            self.assertEqual(ent.g_exp, 7)
            self.assertGreaterEqual(ent.k_req, 1)
            self.assertLessEqual(ent.k_req, 9)
            self.assertEqual(ent.byte_offset % 64, 0)

    def test_f4_zipper_bridge_k_plus_1_reduces_layer_size(self) -> None:
        for k in range(5, 9):
            pk_parent = max(codecs.blk_layer_lengths(7, k))
            pk_zip = max(codecs.blk_layer_lengths(7, k + 1))
            self.assertLessEqual(pk_zip, pk_parent / 5.5, f"K={k}->{k+1} ratio too small")

    def test_f4_multi_step_zipper_cascade_to_m_plus_1(self) -> None:
        # m = 253 (32,384): {16k,8k,4k,2k,1k,512,128} + 64+64 -> dup-128 -> 128+128 -> 256 (m=254, 32,512).
        b = _board_from_tiles([
            [16384, 8192, 4096, 2048],
            [128, 512, 1024, 0],
            [64, 64, 0, 0],
            [0, 0, 0, 0],
        ])
        self.assertEqual(_giant_stats(b, 7)[:2], (128 * 253, 7))
        b_dup, sc1, legal1 = o2048.move_u64(b, o2048.DIR_LEFT, max_exp_cap=15)
        self.assertTrue(legal1)
        self.assertEqual(sc1, 128)
        g_sum1, k1, _, dup1, _ = _giant_stats(b_dup, 7)
        self.assertEqual(g_sum1, 128 * 254)
        self.assertEqual(k1, 8)  # K+1 giant cells during dup-128 bridge
        self.assertNotEqual(dup1 & (1 << 7), 0)
        b_m254, sc2, legal2 = o2048.move_u64(b_dup, o2048.DIR_UP, max_exp_cap=15)
        self.assertTrue(legal2)
        self.assertEqual(sc2, 256)
        g_sum2, k2, _, dup2, _ = _giant_stats(b_m254, 7)
        self.assertEqual((g_sum2, k2, dup2), (128 * 254, 7, 0))

    def test_f4_no_greedy_terminal_one_before_32768(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 512)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            non_one_frac = sum(1 for _, _, q, _ in sampled if q < 255) / len(sampled)
            self.assertGreaterEqual(
                non_one_frac,
                0.90,
                f"Too many q=255 terminal slots ({1.0 - non_one_frac:.2%}) in {vht_path}",
            )

            probe_boards: list[int] = _sample_m224_boards(512)
            for rel in ("out/d8_late_31744.u64", "out/d8_late_32512.u64"):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=1500))
            for b in probe_boards:
                g_sum, _, _, _, _ = _giant_stats(b, 7)
                if g_sum >= 32640:
                    continue
                res = tbl.lookup(b)
                if res is None:
                    continue
                q_u8, _, _ = res
                self.assertLess(q_u8, 255, f"False terminal 1.0 (q_u8=255) at S_giant={g_sum} < 32640")
                self.assertLess(o2048.decode_u8(q_u8), 1.0)

    def test_f4_zipper_sro1_headers_nonempty_and_bounded(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        bundle, headers = _inspect_srob_safe(sro_path)
        zippers = [h for h in headers if h[0].kind == 1]
        self.assertGreaterEqual(len(zippers), 15)
        self.assertEqual(len({h[0].id for h in zippers}), len(zippers))
        for ent, magic, rung_id, l1_blocks, l2_blocks, _, _ in zippers:
            self.assertEqual(magic, codecs.MAGIC_SRO1)
            self.assertEqual(rung_id, ent.id)
            self.assertGreater(l1_blocks + l2_blocks, 0)
        _assert_srob_payloads_nontrivial(self, sro_path, bundle, headers, kinds={1})


class TestF5PmlCertifierT1(unittest.TestCase):
    FEATURE = "F5"

    def test_f5_pml_vht2_entries_bounded_by_anon_atlas(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        anon_dir = _disk2_root() / "anon" / "free9-256"
        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(), require_quad_u8=True)
        sym_tbl = _sym_layout_table(meta.k)
        _, _, rank_fn = _build_blk_ranker(meta.g, meta.k)

        vht_32512_hits = 0
        anon_vals: list[float] = []
        pairs: list[tuple[float, float]] = []
        with codecs.Vht2Table.open(vht_path) as tbl:
            for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=3000):
                v_anon = _spot_read_anon_prob(anon_dir, meta, b, sym_tbl, rank_fn)
                if v_anon is not None and len(anon_vals) < 64:
                    self.assertGreaterEqual(v_anon, 0.0)
                    self.assertLessEqual(v_anon, 1.0)
                    anon_vals.append(v_anon)
                res = tbl.lookup(b)
                if res is None:
                    continue
                vht_32512_hits += 1
                if v_anon is None:
                    continue
                q_u8, _, _ = res
                v_vht2 = o2048.decode_u8(q_u8)
                self.assertGreaterEqual(v_vht2, 0.0)
                self.assertLessEqual(v_vht2, v_anon + 0.002)
                pairs.append((v_vht2, v_anon))
                if len(pairs) >= 50:
                    break

            if vht_32512_hits > 0:
                self.assertGreater(len(pairs), 0, "Expected matched free9-256 states in rg32k_frontiers.vht2")
                self.assertGreater(max(v for v, _ in pairs), 0.0, "Matched .vht2 values are all 0.0")
                viable = [v for v, va in pairs if va > 0.5]
                self.assertGreater(len(viable), 0, "Expected matched states with V_anon > 0.5")
                self.assertGreaterEqual(max(viable), 0.25, "VHT2 survival collapsed on high-V_anon states")
                self.assertGreaterEqual(
                    sum(1 for v in viable if v > 0.05),
                    max(1, len(viable) // 2),
                    "Too many near-zero .vht2 entries on viable free9-256 states",
                )
            else:
                sampled = _sample_vht2_slots(tbl, 512)
                self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
                qs = [q for _, _, q, _ in sampled]
                self.assertGreater(max(qs), 0, "Sampled .vht2 slots are all q=0")
                self.assertTrue(any(0 < q < 255 for q in qs), "Expected interior 0 < q < 255 slots")
                self.assertGreaterEqual(
                    sum(1 for q in qs if q > 0),
                    max(1, len(qs) // 4),
                    "Too many q=0 slots in sampled .vht2 frontier",
                )
                self.assertGreater(len(anon_vals), 0)
                self.assertGreater(max(anon_vals), 0.5)

    def test_f5_cert_mask_math_oracle_contract(self) -> None:
        def cert_mask(v_minus: list[float | None], v_plus: list[float | None]) -> int:
            mask = 0
            for d in range(4):
                if v_minus[d] is None:
                    continue
                others = [v_plus[dp] for dp in range(4) if dp != d and v_plus[dp] is not None]
                max_other = max(others) if others else 0.0
                if v_minus[d] >= max_other:
                    mask |= 1 << d
            return mask

        # Strict single winner
        self.assertEqual(cert_mask([0.82, 0.70, 0.60, None], [0.85, 0.79, 0.75, None]), 1 << 0)
        # Tied exact pair
        self.assertEqual(cert_mask([0.80, 0.80, 0.50, None], [0.80, 0.80, 0.60, None]), (1 << 0) | (1 << 1))
        # Uncertified overlapping intervals
        self.assertEqual(cert_mask([0.70, 0.72, None, None], [0.85, 0.84, None, None]), 0)

    def test_f5_vht2_cmask4_is_nonempty_and_legal(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            for _, tag20, _, cmask4 in sampled:
                self.assertGreaterEqual(tag20, 1)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)

            probe_boards: list[int] = _sample_m224_boards(512)
            for rel in ("out/d8_late_30720.u64", "out/d8_late_31744.u64", "out/d8_late_32512.u64"):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=1000))
            for b in probe_boards:
                res = tbl.lookup(b)
                if res is None:
                    continue
                _, cmask4, _ = res
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)
                orig_mask = o2048.map_move_mask_from_canon(b, cmask4, max_exp_cap=15)
                legal = o2048.legal_mask(b, max_exp_cap=15)
                self.assertNotEqual(orig_mask, 0)
                self.assertEqual(orig_mask & legal, orig_mask)

    def test_f5_non_reflective_boundary_nonzero_on_exits(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 512)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            slot_nonzero = sum(1 for _, _, q, _ in sampled if q > 0)
            self.assertGreater(slot_nonzero, 0, "All sampled .vht2 boundary slots have q_u8 == 0")

            probe_boards: list[int] = _sample_m224_boards(512)
            for rel in ("out/d8_late_32512.u64", "out/f94_late_32256.u64"):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=1500))
            board_hits = 0
            board_nonzero = 0
            for b in probe_boards:
                res = tbl.lookup(b)
                if res is None:
                    continue
                board_hits += 1
                q_u8, _, log_s = res
                if q_u8 > 0:
                    self.assertGreater(log_s, -30.0)
                    board_nonzero += 1
            if board_hits > 0:
                self.assertGreater(board_nonzero, 0, "Expected positive PML survival entries on matched boards")

    def test_f5_vht2_log_survival_range_and_exact_decode(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 512)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            qs: list[int] = []
            for _, tag20, q_u8, cmask4 in sampled:
                self.assertGreaterEqual(tag20, 1)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)
                l_expected = (
                    -30.0
                    if q_u8 == 0
                    else (0.0 if q_u8 == 255 else max(-30.0, math.log(1.0 - ((255.0 - q_u8) / 255.0) ** 2)))
                )
                self.assertTrue(math.isfinite(l_expected))
                self.assertGreaterEqual(l_expected, -30.0)
                self.assertLessEqual(l_expected, 0.0)
                self.assertAlmostEqual(l_expected, o2048.q_u8_to_log_survival(q_u8), places=12)
                qs.append(q_u8)
            self.assertGreater(max(qs), 0, "All sampled q_u8 values are zero")
            if tbl.header.num_entries > 1:
                self.assertGreater(len(set(qs)), 1, "Degenerate constant q_u8 across .vht2")

            mask = tbl.header.num_slots - 1
            probe_boards = _sample_m224_boards(512) + list(
                o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_31744.u64", limit=2000)
            )
            for b in probe_boards:
                res = tbl.lookup(b)
                if res is None:
                    continue
                cb = o2048.canon_board(b)
                h = o2048.mix64(cb)
                t20 = max(1, (h >> 44) & 0xFFFFF)
                raw_match = None
                for probe in range(4):
                    raw = tbl.slot_value((h + probe) & mask)
                    if raw != 0 and (raw & 0xF) != 0 and ((raw >> 12) & 0xFFFFF) == t20:
                        raw_match = raw
                        break
                self.assertIsNotNone(raw_match)
                self.assertEqual((raw_match >> 4) & 0xFF, res[0])
                self.assertEqual(raw_match & 0xF, res[1])

    def test_f5_vht2_header_and_dirichlet_frontier_density(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            self.assertEqual(tbl.header.version, 1)
            self.assertGreater(tbl.header.num_entries, 0)
            self.assertLessEqual(tbl.header.num_entries, tbl.header.num_slots)
            self.assertEqual(tbl.header.l_floor_x100, -3000)
            self.assertEqual(tbl.header.reserved, 0)
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0, "VHT2 header reports num_entries > 0 but sampled slots are empty")


class TestF6SyndromeCompilerT1(unittest.TestCase):
    FEATURE = "F6"

    def test_f6_pack_syndrome_binary_exists_and_help_clean(self) -> None:
        ps = _bin_path("pack_syndrome")
        self.assertTrue(ps.is_file() and os.access(ps, os.X_OK), f"Missing {ps}")
        proc = _run_cli([str(ps), "--help"], timeout=10.0)
        _assert_no_crash(self, proc, "pack_syndrome --help")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertGreater(len(proc.stdout.strip() + proc.stderr.strip()), 0)

    def test_f6_rg32k_syndrome_srob_structure_valid(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        self.assertGreaterEqual(sro_path.stat().st_size, 1024 * 1024)
        bundle, headers = _inspect_srob_safe(sro_path)
        self.assertEqual(bundle.version, 1)
        self.assertEqual(bundle.flags, 0)
        self.assertGreaterEqual(len(bundle.entries), 32)
        self.assertEqual(len(headers), len(bundle.entries))
        _assert_srob_payloads_nontrivial(
            self, sro_path, bundle, headers, kinds={0, 1}, min_total_bytes=512 * 1024
        )

    def test_f6_rg32k_frontiers_vht2_structure_valid(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            hdr = tbl.header
            self.assertEqual(hdr.version, 1)
            self.assertEqual(hdr.num_slots & (hdr.num_slots - 1), 0)
            self.assertGreater(hdr.num_entries, 0)
            self.assertLessEqual(hdr.num_entries, hdr.num_slots)
            self.assertEqual(hdr.l_floor_x100, -3000)
            self.assertEqual(hdr.reserved, 0)
            self.assertEqual(vht_path.stat().st_size, 32 + 4 * hdr.num_slots)

    def test_f6_sro1_f1_r2_payload_math_exact(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        _, headers = _inspect_srob_safe(sro_path)
        for ent, _, _, l1_blocks, l2_blocks, _, _ in headers:
            u_len = 40 + 40 * l1_blocks + 16 * l2_blocks
            p_len = (u_len + 63) & ~63
            self.assertGreaterEqual(ent.byte_len, u_len)
            self.assertLessEqual(ent.byte_len, p_len)

    def test_f6_synthetic_srob_and_vht2_pack_unpack_roundtrip(self) -> None:
        c0 = codecs.Sro1Chunk(240, 2, 1, 0x1111, 0x2222, tuple(range(10)), (0xAA, 0xBB))
        c1 = codecs.Sro1Chunk(241, 1, 1, 0x3333, 0x4444, tuple(range(5)), (0xCC, 0xDD))
        raw_srob = codecs.pack_srob([(0, 240, 7, 4, c0), (1, 241, 7, 5, c1)])
        bundle = codecs.unpack_srob(raw_srob, parse_chunks=True)
        self.assertEqual(bundle.entries[0].chunk, c0)
        self.assertEqual(bundle.entries[1].chunk, c1)

        seen: dict[int, tuple[int, int]] = {}
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_31744.u64", limit=200):
            cb = o2048.canon_board(b)
            lm = o2048.legal_mask(cb, max_exp_cap=15)
            if lm != 0 and cb not in seen:
                seen[cb] = (200, lm)
            if len(seen) >= 64:
                break
        tbl = codecs.Vht2Table.from_bytes(codecs.pack_vht2(seen, 256))
        for b, (q, cm) in seen.items():
            got = tbl.lookup(b)
            self.assertIsNotNone(got)
            self.assertEqual(got[:2], (q, cm))

    def test_f6_base_policy_d0_reference_legality_and_determinism(self) -> None:
        checked = 0
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_31744.u64", limit=500):
            lm = o2048.legal_mask(b, max_exp_cap=15)
            if lm == 0:
                continue
            d1 = _base_policy_d0_ref(b)
            d2 = _base_policy_d0_ref(b)
            self.assertEqual(d1, d2)
            self.assertIsNotNone(d1)
            self.assertNotEqual((1 << d1) & lm, 0)
            checked += 1
        self.assertGreater(checked, 400)


class TestF7CarryExcursionsT1(unittest.TestCase):
    FEATURE = "F7"

    def test_f7_carry16_24_srob_valid_metadata(self) -> None:
        carry_path = _repo_root() / "weights" / "carry16_24.sro"
        bundle, headers = _inspect_srob_safe(carry_path)
        self.assertEqual(bundle.version, 1)
        self.assertEqual(bundle.flags, 0)
        self.assertGreaterEqual(len(headers), 2)
        for ent in bundle.entries:
            self.assertEqual(ent.kind, 2)
            self.assertEqual(ent.g_exp, 6)
            self.assertEqual(ent.k_req, 8)
            self.assertEqual(ent.byte_offset % 64, 0)

    def test_f7_carry16_24_covers_both_16384_and_24576(self) -> None:
        carry_path = _repo_root() / "weights" / "carry16_24.sro"
        bundle, headers = _inspect_srob_safe(carry_path)
        by_id = {ent.id: (ent, l1, l2) for ent, _, _, l1, l2, _, _ in headers if ent.kind == 2}
        self.assertIn(16384, by_id, f"Missing 16384 carry entry in {carry_path}")
        self.assertIn(24576, by_id, f"Missing 24576 carry entry in {carry_path}")
        for cid in (16384, 24576):
            _, l1, l2 = by_id[cid]
            self.assertGreater(l1 + l2, 0, f"Empty SRO1 payload for carry {cid}")
        _assert_srob_payloads_nontrivial(
            self, carry_path, bundle, headers, kinds={2}, min_total_bytes=256 * 1024
        )

    def test_f7_carry_g6_k8_domain_gating_and_d4(self) -> None:
        b16 = _board_from_tiles([
            [8192, 4096, 2048, 1024],
            [512, 256, 128, 64],
            [32, 16, 8, 4],
            [2, 0, 0, 0],
        ])
        b24 = _board_from_tiles([
            [16384, 4096, 2048, 1024],
            [512, 256, 128, 64],
            [32, 16, 8, 4],
            [2, 0, 0, 0],
        ])
        for target_sum, b in ((16320, b16), (24512, b24)):
            g_sum, k, _, dup, _ = _giant_stats(b, threshold_exp=6)
            self.assertEqual((g_sum, k, dup), (target_sum, 8, 0))
            cb = o2048.canon_board(b)
            for s in range(8):
                rot = o2048.fsym(b, s)
                self.assertEqual(o2048.canon_board(rot), cb)
                r_sum, r_k, _, r_dup, _ = _giant_stats(rot, 6)
                self.assertEqual((r_sum, r_k, r_dup), (target_sum, 8, 0))

    def test_f7_carry_free8_64_upper_bound_oracle(self) -> None:
        anon_dir = _disk2_root() / "anon" / "free8-64"
        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(), require_quad_u8=True)
        self.assertEqual((meta.g, meta.k), (6, 8))
        sym_tbl = _sym_layout_table(8)
        _, _, rank_fn = _build_blk_ranker(6, 8)
        b16 = _board_from_tiles([
            [8192, 4096, 2048, 1024],
            [512, 256, 128, 64],
            [32, 0, 0, 0],
            [0, 0, 0, 0],
        ])
        b24 = _board_from_tiles([
            [16384, 4096, 2048, 1024],
            [512, 256, 128, 64],
            [16, 4, 0, 0],
            [0, 0, 0, 0],
        ])
        for b in (b16, b24):
            v = _spot_read_anon_prob(anon_dir, meta, b, sym_tbl, rank_fn)
            self.assertIsNotNone(v)
            self.assertGreater(v, 0.90)
            self.assertLessEqual(v, 1.0)

    def test_f7_carry_table_size_within_r4_budget(self) -> None:
        carry_path = _repo_root() / "weights" / "carry16_24.sro"
        sz = carry_path.stat().st_size
        self.assertGreaterEqual(sz, 256 * 1024)
        self.assertLessEqual(sz, 2 * 1024 * 1024 * 1024)

    def test_f7_carry_sro1_headers_and_ids_consistent(self) -> None:
        carry_path = _repo_root() / "weights" / "carry16_24.sro"
        fsize = carry_path.stat().st_size
        _, headers = _inspect_srob_safe(carry_path)
        for ent, magic, rung_id, l1_blocks, l2_blocks, _, _ in headers:
            self.assertEqual(magic, codecs.MAGIC_SRO1)
            self.assertEqual(rung_id, ent.id)
            self.assertLessEqual(ent.byte_offset + ent.byte_len, fsize)
            self.assertGreater(l1_blocks, 0)
            self.assertGreaterEqual(l2_blocks, 0)


class TestF8WaveguideBossT1(unittest.TestCase):
    FEATURE = "F8"

    def test_f8_waveguide_srob_valid_metadata(self) -> None:
        wg_path = _repo_root() / "weights" / "rg65k_k9_waveguide.sro"
        bundle, headers = _inspect_srob_safe(wg_path)
        self.assertEqual(bundle.version, 1)
        self.assertEqual(bundle.flags, 0)
        wg = [e for e in bundle.entries if e.kind == 3]
        self.assertGreater(len(wg), 0, f"Missing kind=3 waveguide entry in {wg_path}")
        self.assertTrue(any(e.id == 65408 and e.g_exp == 7 and e.k_req == 9 for e in wg))
        for ent, magic, rung_id, l1_blocks, l2_blocks, _, _ in headers:
            self.assertEqual(magic, codecs.MAGIC_SRO1)
            self.assertEqual(rung_id, ent.id)
            self.assertGreater(l1_blocks + l2_blocks, 0)

    def test_f8_waveguide_k9_g7_state_space_matches_spec(self) -> None:
        lengths = codecs.blk_layer_lengths(7, 9)
        self.assertEqual(len(lengths) - 1, 224)
        self.assertEqual(max(lengths[1:]), 13202)
        self.assertEqual(sum(lengths[1:]), 823542)
        b_k9 = _board_from_tiles([
            [0, 32768, 0, 16384],
            [8192, 4096, 0, 2048],
            [1024, 512, 0, 256],
            [128, 64, 32, 0],
        ])
        mapped, in_k9_boss, g_max = o2048.apply_highest_gap_gauge(b_k9)
        self.assertTrue(in_k9_boss)
        self.assertIsNone(g_max)
        self.assertEqual(mapped, b_k9)

    def test_f8_waveguide_canal_topology_in_free7_128(self) -> None:
        anon_dir = _disk2_root() / "anon" / "free7-128"
        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(), require_quad_u8=True)
        sym_masks, _, _ = _sym_layout_table(9)

        def parse_slash(s: str) -> int:
            m = 0
            for r, row in enumerate(s.split("/")):
                for c, ch in enumerate(row):
                    if ch == "X":
                        m |= 1 << (4 * r + c)
            return m

        canal_cm, _ = _canon_layout_mask(parse_slash(".X.X/XX.X/XX.X/X..."))
        frozen_cm, _ = _canon_layout_mask(parse_slash("XXXX/XXXX/X.../...."))
        l_canal = sym_masks.index(canal_cm)
        l_frozen = sym_masks.index(frozen_cm)

        n, _, rank_fn = _build_blk_ranker(7, 9)
        u1 = (anon_dir / "U1.bin").read_bytes()
        u2 = (anon_dir / "U2.bin").read_bytes()

        def start_val(l: int) -> float:
            return (
                sum(
                    0.9 * o2048.decode_u8(u1[rank_fn(1, 1 << (4 * j)) * meta.nl + l])
                    + 0.1 * o2048.decode_u8(u2[rank_fn(2, 2 << (4 * j)) * meta.nl + l])
                    for j in range(n)
                )
                / n
            )

        v_canal = start_val(l_canal)
        v_frozen = start_val(l_frozen)
        self.assertGreaterEqual(v_canal, 0.370)
        self.assertGreater(v_canal, 2.0 * v_frozen)

    def test_f8_waveguide_sro1_nontrivial_scale(self) -> None:
        wg_path = _repo_root() / "weights" / "rg65k_k9_waveguide.sro"
        bundle, headers = _inspect_srob_safe(wg_path)
        wg_hdrs = [h for h in headers if h[0].kind == 3]
        self.assertGreater(len(wg_hdrs), 0)
        tot_l1 = 0
        tot_l2 = 0
        for ent, _, _, l1_blocks, l2_blocks, _, _ in wg_hdrs:
            self.assertGreater(l1_blocks, 0)
            self.assertGreater(l2_blocks, 0)
            tot_l1 += l1_blocks
            tot_l2 += l2_blocks
        self.assertGreaterEqual(sum(h[0].byte_len for h in wg_hdrs), 1024 * 1024)
        self.assertGreaterEqual(tot_l1, 1000)
        self.assertGreaterEqual(tot_l2, 1000)
        _assert_srob_payloads_nontrivial(
            self, wg_path, bundle, headers, kinds={3}, min_total_bytes=1024 * 1024
        )

    def test_f8_waveguide_65536_merge_and_d4_invariance(self) -> None:
        b = o2048.from_rows(
            [
                [0, 15, 0, 14],
                [13, 12, 0, 11],
                [10, 9, 0, 8],
                [7, 7, 0, 0],
            ],
            values_are_tiles=False,
        )
        # Step 1: 7+7 -> 8, then check Board16 15+15 -> 16 merge directly
        b_step1, sc1, legal1 = o2048.move(b, o2048.DIR_LEFT)
        self.assertTrue(legal1)
        self.assertEqual(sc1, 256)

        b_ready_65k = o2048.from_rows(
            [
                [15, 15, 14, 13],
                [12, 11, 10, 9],
                [8, 0, 0, 0],
                [0, 0, 0, 0],
            ],
            values_are_tiles=False,
        )
        nb, sc, legal = o2048.move(b_ready_65k, o2048.DIR_LEFT)
        self.assertTrue(legal)
        self.assertEqual(sc, 65536)
        self.assertEqual(o2048.max_exp(nb), 16)
        _, in_k9_boss, _ = o2048.apply_highest_gap_gauge(nb)
        self.assertFalse(in_k9_boss)
        cb = o2048.canon_board(b_ready_65k)
        for s in range(8):
            self.assertEqual(o2048.canon_board(o2048.fsym(b_ready_65k, s)), cb)

    def test_f8_waveguide_table_size_within_r4_budget(self) -> None:
        wg_path = _repo_root() / "weights" / "rg65k_k9_waveguide.sro"
        sz = wg_path.stat().st_size
        self.assertGreaterEqual(sz, 1024 * 1024)
        self.assertLessEqual(sz, 2 * 1024 * 1024 * 1024)


if __name__ == "__main__":
    unittest.main()
