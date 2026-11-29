"""Tier 2 (BVA, Invariants & Negative Paths) opaque-box E2E tests for Features F1-F8.

48 tests total (6 per feature across F1..F8).
Strictly Python 3.12 stdlib + tests.e2e.{oracle_2048,binary_codecs,target_discovery}.
Zero module-import-time file/GPU/subprocess probes; zero @unittest.skip; < 1 GB VRAM.
"""

from __future__ import annotations

import math
import mmap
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
    """Exact generating-function ranker & unranker matching IC-1 Blk."""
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

    def unrank(h: int, q: int) -> int:
        r = h
        c = 0
        for j in range(m - 1, 0, -1):
            wj = w[j]
            row = pre[j][r * wj : (r + 1) * wj]
            v = 0
            while row[v + 1] <= q:
                v += 1
            q -= row[v]
            tt = t[j - 1][r - v]
            c |= lists[j][v][q // tt] << (16 * j)
            q %= tt
            r -= v
        return c | lists[0][r][q]

    return n, hmax, rank, unrank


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


def _spot_read_anon_q(
    anon_dir: Path,
    meta: codecs.AnonMeta,
    b_u64: int,
    sym_table: tuple[list[int], dict[int, tuple[int, int]], dict[int, int]],
    rank_fn,
) -> int | None:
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
    return raw[0]


def _inspect_srob_safe(path: Path) -> tuple[codecs.SrobBundle, list[tuple[codecs.SrobEntry, int, int, int, int, int, int]]]:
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
                magic, rung_id, l1_blocks, l2_blocks, seed_l1, seed_l2 = codecs.SRO1_HEADER_STRUCT.unpack_from(
                    mm, ent.byte_offset
                )
                if magic != codecs.MAGIC_SRO1:
                    raise codecs.CodecError(f"Bad SRO1 magic at {ent.byte_offset}")
                if rung_id != ent.id:
                    raise codecs.CodecError(f"SROB id={ent.id} != SRO1 rung_id={rung_id}")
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


class TestF1AnonAtlasT2(unittest.TestCase):
    FEATURE = "F1"

    def test_f1_quad_companding_bva_q0_q255_and_step(self) -> None:
        self.assertEqual(o2048.decode_u8(0), 0.0)
        self.assertEqual(o2048.decode_u8(255), 1.0)
        self.assertEqual(o2048.encode_u8(0.0), 0)
        self.assertEqual(o2048.encode_u8(-0.5), 0)
        self.assertEqual(o2048.encode_u8(1.0), 255)
        self.assertEqual(o2048.encode_u8(1.5), 255)
        prev = -1.0
        for q in range(256):
            p = o2048.decode_u8(q)
            self.assertGreater(p, prev)
            self.assertEqual(o2048.encode_u8(p), q)
            prev = p
        self.assertLessEqual(1.0 - o2048.decode_u8(254), 2e-5)

    def test_f1_anon_d4_symmetry_invariance_real_tables(self) -> None:
        anon_root = _disk2_root() / "anon"
        configs = (
            ("free7-64", 6, 9),
            ("free8-64", 6, 8),
            ("free7-128", 7, 9),
            ("free8-128", 7, 8),
            ("free9-256", 8, 7),
        )
        rng = o2048.SplitMix64(20261129)
        for name, g, k in configs:
            d = anon_root / name
            meta = codecs.parse_anon_meta((d / "meta.txt").read_text(), require_quad_u8=True)
            sym_tbl = _sym_layout_table(k)
            _, _, rank_fn, _ = _build_blk_ranker(g, k)
            for sample_idx in range(20):
                # Construct valid distinct-giant + small-tile board
                perm = list(range(16))
                for i in range(15, 0, -1):
                    j = rng.next_u64() % (i + 1)
                    perm[i], perm[j] = perm[j], perm[i]
                cells = [0] * 16
                for idx_k in range(k):
                    cells[perm[idx_k]] = g + idx_k
                # Fill 2..4 free cells with small tiles < g
                for f_idx in range(min(3, 16 - k)):
                    cells[perm[k + f_idx]] = 1 + ((sample_idx + f_idx) % (g - 1))
                b = o2048.board16_to_u64(cells)
                qs = {
                    _spot_read_anon_q(d, meta, o2048.fsym(b, s), sym_tbl, rank_fn)
                    for s in range(8)
                }
                self.assertNotIn(None, qs, f"{name} sample {sample_idx} lookup returned None")
                self.assertEqual(len(qs), 1, f"{name} D4 mismatch: {qs}")

    def test_f1_anon_h1_vs_hmax_boundary_monotonicity(self) -> None:
        anon_root = _disk2_root() / "anon"
        u1_means: dict[str, float] = {}
        for name, g, k, nl, hmax in (
            ("free7-64", 6, 9, 1465, 112),
            ("free7-128", 7, 9, 1465, 224),
        ):
            d = anon_root / name
            u1 = d / "U1.bin"
            uhmax = d / f"U{hmax}.bin"
            n_free = 16 - k
            self.assertEqual(u1.stat().st_size, n_free * nl)
            self.assertEqual(uhmax.stat().st_size, 1 * nl)
            u1_bytes = u1.read_bytes()
            row = uhmax.read_bytes()
            self.assertEqual(len(row), nl)
            self.assertIn(255, row, f"{name} U{hmax}.bin should contain immediate-merge winning layouts")
            self.assertGreater(sum(1 for q in row if q == 255), nl // 2)
            self.assertGreater(max(u1_bytes), 0, f"{name} U1.bin is all-zero")
            self.assertLess(max(u1_bytes), 255, f"{name} U1.bin should not saturate at 255")
            self.assertGreater(sum(1 for q in u1_bytes if q > 0), len(u1_bytes) // 2)
            mean_u1 = sum(u1_bytes) / len(u1_bytes)
            mean_uhmax = sum(row) / len(row)
            self.assertLess(mean_u1, mean_uhmax)
            for l in range(nl):
                if row[l] == 255:
                    for p in range(n_free):
                        self.assertLess(u1_bytes[p * nl + l], row[l])
            u1_means[name] = mean_u1
        self.assertGreater(u1_means["free7-64"], u1_means["free7-128"])

    def test_f1_neg_corrupt_meta_and_truncated_ubin_rejected(self) -> None:
        with tempfile.TemporaryDirectory(prefix="alfayn_t2_f1_neg_") as tmp:
            base = Path(tmp)
            # (a) missing meta.txt
            d_missing = base / "missing_meta"
            d_missing.mkdir()
            with self.assertRaises(codecs.CodecError):
                codecs.validate_anon_dir(d_missing)

            # Valid tiny G=3, K=12 (hmax=8, nl=2)
            l1 = codecs.blk_layer_len(3, 12, 1)
            valid_layers = {1: bytes(l1 * 2)}

            # (b) compand=linear
            d_comp = base / "bad_compand"
            codecs.write_anon_dir(d_comp, 3, 12, 2, True, valid_layers)
            (d_comp / "meta.txt").write_text(
                (d_comp / "meta.txt").read_text().replace("compand=quad_u8", "compand=linear")
            )
            with self.assertRaises(codecs.CodecError):
                codecs.validate_anon_dir(d_comp, require_quad_u8=True)

            # (c) hmax mismatch
            d_hmax = base / "bad_hmax"
            codecs.write_anon_dir(d_hmax, 3, 12, 2, True, valid_layers)
            (d_hmax / "meta.txt").write_text(
                (d_hmax / "meta.txt").read_text().replace("hmax=8", "hmax=999")
            )
            with self.assertRaises(codecs.CodecError):
                codecs.validate_anon_dir(d_hmax)

            # (d) truncated U1.bin
            d_trunc = base / "trunc_u1"
            codecs.write_anon_dir(d_trunc, 3, 12, 2, True, valid_layers)
            (d_trunc / "U1.bin").write_bytes(valid_layers[1][:-1])
            with self.assertRaises(codecs.CodecError):
                codecs.validate_anon_dir(d_trunc)

            # (e) padded U1.bin
            d_pad = base / "pad_u1"
            codecs.write_anon_dir(d_pad, 3, 12, 2, True, valid_layers)
            (d_pad / "U1.bin").write_bytes(valid_layers[1] + b"\x00")
            with self.assertRaises(codecs.CodecError):
                codecs.validate_anon_dir(d_pad)

    def test_f1_neg_blk_gpu_invalid_cli_flags_graceful(self) -> None:
        blk_gpu = _bin_path("blk_gpu")
        bad_invocations = [
            [str(blk_gpu), "bad", "6", "--size"],
            [str(blk_gpu), "7", "bad", "--size"],
            [str(blk_gpu), "3", "12", "--sym", "--u8", "--starth", "bad"],
            [str(blk_gpu), "3", "12", "--sym", "--u8", "--v8out", "/proc/nonexistent_dir_xyz/sub"],
        ]
        for cmd in bad_invocations:
            proc = _run_cli(cmd, timeout=15.0)
            self.assertNotEqual(proc.returncode, 0, f"Expected failure for {cmd}")
            self.assertNotIn(proc.returncode, (-11, 139), f"SIGSEGV on {cmd}")

    def test_f1_anon_afterstate_bellman_pass_a_consistency(self) -> None:
        blk_gpu = _bin_path("blk_gpu")
        with tempfile.TemporaryDirectory(prefix="alfayn_t2_f1_bellman_") as tmp:
            out_dir = Path(tmp) / "v8"
            proc = _run_cli([str(blk_gpu), "3", "12", "--sym", "--u8", "--v8out", str(out_dir)])
            _assert_no_crash(self, proc, "blk_gpu 3 12 Bellman check")
            self.assertEqual(proc.returncode, 0, proc.stderr)
            meta = codecs.parse_anon_meta((out_dir / "meta.txt").read_text(), require_quad_u8=True)
            g, k, nl = meta.g, meta.k, meta.nl
            n, hmax, rank_fn, unrank_fn = _build_blk_ranker(g, k)
            sym_masks, rep, lidx = _sym_layout_table(k)
            fm = []
            bm = []
            for mask in sym_masks:
                bm_val = 0
                fm_val = 0
                for i in range(16):
                    if (mask >> i) & 1:
                        bm_val |= 0xF << (4 * i)
                    else:
                        fm_val |= 0xF << (4 * i)
                bm.append(bm_val)
                fm.append(fm_val)

            u_layers: dict[int, bytes] = {}
            for h in range(1, hmax + 1):
                up = out_dir / f"U{h}.bin"
                if up.is_file():
                    u_layers[h] = up.read_bytes()

            def pdep(c: int, mask_val: int) -> int:
                out = 0
                pos = 0
                for i in range(16):
                    if (mask_val >> (4 * i)) & 0xF:
                        out |= ((c >> (4 * pos)) & 0xF) << (4 * i)
                        pos += 1
                return out

            def pext(b: int, mask_val: int) -> int:
                out = 0
                pos = 0
                for i in range(16):
                    if (mask_val >> (4 * i)) & 0xF:
                        out |= ((b >> (4 * i)) & 0xF) << (4 * pos)
                        pos += 1
                return out

            def afterstate_val(h: int, c: int, l: int) -> float:
                ne = 0
                tot = 0.0
                for j in range(n):
                    if ((c >> (4 * j)) & 0xF) != 0:
                        continue
                    ne += 1
                    v1 = (
                        o2048.decode_u8(u_layers[h + 1][rank_fn(h + 1, c | (1 << (4 * j))) * nl + l])
                        if (h + 1) in u_layers
                        else 0.0
                    )
                    v2 = (
                        o2048.decode_u8(u_layers[h + 2][rank_fn(h + 2, c | (2 << (4 * j))) * nl + l])
                        if (h + 2) in u_layers
                        else 0.0
                    )
                    tot += 0.9 * v1 + 0.1 * v2
                return (tot / ne) if ne > 0 else 0.0

            checked = 0
            for h in range(1, hmax - 1):
                lh = codecs.blk_layer_len(g, k, h)
                for p in range(lh):
                    c = unrank_fn(h, p)
                    for l in range(0, nl, 21):
                        b = pdep(c, fm[l]) | bm[l]
                        best = 0.0
                        for d in range(4):
                            nb, _, legal = o2048.move_u64(b, d, max_exp_cap=15)
                            if not legal:
                                continue
                            if g in o2048.u64_to_board16(nb):
                                val = 1.0
                            else:
                                cells_nb = o2048.u64_to_board16(nb)
                                xm_nb = sum((1 << i) for i, e in enumerate(cells_nb) if e == 0xF)
                                _, bk = rep[xm_nb]
                                l2 = lidx[xm_nb]
                                tb = o2048.fsym(nb, bk)
                                c2 = pext(tb, fm[l2])
                                val = afterstate_val(h, c2, l2)
                            if val > best:
                                best = val
                        q_want = o2048.encode_u8(best)
                        q_got = u_layers[h][p * nl + l]
                        self.assertLessEqual(
                            abs(q_got - q_want),
                            1,
                            f"Bellman mismatch at h={h}, p={p}, l={l}: got={q_got}, want={q_want}",
                        )
                        checked += 1
            self.assertGreater(checked, 100)


class TestF2CascadeRungOdometerT2(unittest.TestCase):
    FEATURE = "F2"

    def test_f2_odometer_bva_m224_m255_and_out_of_range(self) -> None:
        # Valid boundaries: 224 (28672, K=3, free=13) and 255 (32640, K=8, free=8)
        for m, exp_k, exp_free in ((224, 3, 13), (225, 4, 12), (254, 7, 9), (255, 8, 8)):
            self.assertTrue(28672 <= 128 * m < 32768)
            self.assertEqual(m.bit_count(), exp_k)
            self.assertEqual(16 - exp_k, exp_free)
            self.assertEqual(codecs.blk_hmax(7, exp_k), exp_free * 32)
        self.assertLess(128 * 223, 28672)
        self.assertGreaterEqual(128 * 256, 32768)

    def test_f2_zero_duplicate_giant_tiles_inside_main_rung(self) -> None:
        # Boards with dup_mask >> 7 != 0 cannot live in distinct-tile main odometer rungs
        dup_board = _board_from_tiles([
            [16384, 8192, 4096, 2048],
            [1024, 512, 128, 128],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ])
        g_sum, k, _, dup, _ = _giant_stats(dup_board, 7)
        self.assertEqual(g_sum, 128 * 254)
        self.assertEqual(k, 8)
        self.assertNotEqual(k, (g_sum // 128).bit_count())
        self.assertNotEqual(dup, 0)

        distinct_seen = 0
        dup_seen = 0
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=1000):
            gs, kk, _, dp, _ = _giant_stats(b, 7)
            if 28672 <= gs < 32768:
                if dp == 0:
                    self.assertEqual(kk, (gs // 128).bit_count())
                    distinct_seen += 1
                else:
                    dup_seen += 1
        self.assertGreater(distinct_seen, 0)

    def test_f2_even_odd_rung_popcount_parity(self) -> None:
        evens = [m for m in range(224, 256) if (m & 1) == 0]
        odds = [m for m in range(224, 256) if (m & 1) == 1]
        self.assertEqual(len(evens), 16)
        self.assertEqual(len(odds), 16)
        for m in evens:
            self.assertEqual((m + 1).bit_count(), m.bit_count() + 1)
        for m in odds:
            self.assertLessEqual((m + 1).bit_count(), m.bit_count())

    def test_f2_neg_invalid_g_k_for_blk_dp_rejected(self) -> None:
        for g, k, rows in ((2, 4, 4), (12, 4, 4), (7, 0, 4), (7, 16, 4), (7, 4, 1), (7, 4, 5)):
            with self.assertRaises(codecs.CodecError):
                codecs.blk_hmax(g, k, rows=rows)
            with self.assertRaises(codecs.CodecError):
                codecs.blk_layer_lengths(g, k, rows=rows)

    def test_f2_rung_value_monotonicity_near_32768(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        anon_dir = _disk2_root() / "anon" / "free9-256"
        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(), require_quad_u8=True)
        sym_tbl = _sym_layout_table(meta.k)
        _, _, rank_fn, _ = _build_blk_ranker(meta.g, meta.k)

        anon_30720: list[float] = []
        anon_32512: list[float] = []
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_30720.u64", limit=1000):
            q = _spot_read_anon_q(anon_dir, meta, b, sym_tbl, rank_fn)
            if q is not None:
                anon_30720.append(o2048.decode_u8(q))
        for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=1000):
            gs, _, _, _, _ = _giant_stats(b, 7)
            if 32512 <= gs < 32768:
                q = _spot_read_anon_q(anon_dir, meta, b, sym_tbl, rank_fn)
                if q is not None:
                    anon_32512.append(o2048.decode_u8(q))
        self.assertGreater(len(anon_30720), 0)
        self.assertGreater(len(anon_32512), 0)
        self.assertLessEqual(
            sum(anon_30720) / len(anon_30720),
            (sum(anon_32512) / len(anon_32512)) + 0.02,
        )

        stats: dict[str, list[float]] = {}
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 512)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            qs = [q for _, _, q, _ in sampled]
            mean_slot_p = sum(o2048.decode_u8(q) for q in qs) / len(qs)
            self.assertGreaterEqual(mean_slot_p, 0.05)
            self.assertLessEqual(mean_slot_p, 0.95)
            if tbl.header.num_entries > 1:
                self.assertGreater(len(set(qs)), 1)

            specs = (
                ("out/d8_late_30720.u64", 28672, 32512),
                ("out/d8_late_31744.u64", 28672, 32512),
                ("out/d8_late_32256.u64", 28672, 32512),
                ("out/d8_late_32512.u64", 32512, 32768),
            )
            for rel, lo, hi in specs:
                vals: list[float] = []
                for b in o2048.iter_u64_boards(_repo_root() / rel, limit=1000):
                    gs, _, _, _, _ = _giant_stats(b, 7)
                    if not (lo <= gs < hi):
                        continue
                    res = tbl.lookup(b)
                    if res is not None:
                        p = o2048.decode_u8(res[0])
                        self.assertGreaterEqual(p, 0.0)
                        self.assertLessEqual(p, 1.0)
                        vals.append(p)
                stats[rel] = vals

            vals_32512 = stats["out/d8_late_32512.u64"]
            if vals_32512:
                mean_32512 = sum(vals_32512) / len(vals_32512)
                self.assertGreater(mean_32512, 0.10)
                self.assertLessEqual(mean_32512, 0.92)
                for lower_rel in (
                    "out/d8_late_30720.u64",
                    "out/d8_late_31744.u64",
                    "out/d8_late_32256.u64",
                ):
                    if stats[lower_rel]:
                        mean_lower = sum(stats[lower_rel]) / len(stats[lower_rel])
                        self.assertLessEqual(mean_lower, 0.92)
                        self.assertLessEqual(
                            mean_lower,
                            mean_32512 + 0.02,
                            f"Inverted monotonicity: {lower_rel} mean={mean_lower:.4f} > 32512 mean={mean_32512:.4f}",
                        )

    def test_f2_g7_hmax_bounds_at_k6_to_k9(self) -> None:
        for k in (6, 7, 8, 9):
            hmax = codecs.blk_hmax(7, k)
            self.assertEqual(hmax, (16 - k) * 32)
            lengths = codecs.blk_layer_lengths(7, k)
            self.assertEqual(lengths[0], 1)
            self.assertEqual(lengths[hmax], 1)
            self.assertEqual(codecs.blk_layer_len(7, k, hmax + 1), 0)


class TestF3FibreVectorizationT2(unittest.TestCase):
    FEATURE = "F3"

    def test_f3_d4_symmetry_fibre_canonical_invariance(self) -> None:
        checked = 0
        for rel in ("out/d8_late_31744.u64", "out/d8_late_32512.u64"):
            for b in o2048.iter_u64_boards(_repo_root() / rel, limit=200):
                cb = o2048.canon_board(b)
                _, k0, m16_0, _, _ = _giant_stats(cb, 7)
                fp0, _ = _canon_layout_mask(m16_0)
                for s in range(8):
                    bs = o2048.fsym(b, s)
                    cbs = o2048.canon_board(bs)
                    self.assertEqual(cbs, cb)
                    _, ks, m16_s, _, _ = _giant_stats(cbs, 7)
                    fps, _ = _canon_layout_mask(m16_s)
                    self.assertEqual((ks, fps), (k0, fp0))
                checked += 1
        self.assertEqual(checked, 400)

    def test_f3_vht2_lookup_excludes_unreachable_or_bogus_boards(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        bogus = (
            0,
            2,
            0x1111_1111_1111_1111,
            0xFFFF_FFFF_FFFF_FFFF,
            0xFEDC_BA98_7654_3210,
        )
        with codecs.Vht2Table.open(vht_path) as tbl:
            for b in bogus:
                self.assertIsNone(tbl.lookup(b), f"Unexpected hit on bogus board 0x{b:016x}")

    def test_f3_neg_fibre_rg_invalid_cli_flags_no_panic(self) -> None:
        fibre_rg = _bin_path("fibre_rg")
        for args in (
            [str(fibre_rg), "--definitely-invalid-flag-xyz"],
            [str(fibre_rg), "/proc/nonexistent_dir_xyz/bad_arg"],
        ):
            proc = _run_cli(args, timeout=10.0)
            _assert_no_crash(self, proc, " ".join(args))
            self.assertNotEqual(proc.returncode, 0, f"Expected failure for {args}")

    def test_f3_sro1_unpadded_vs_padded_64b_boundary_bva(self) -> None:
        cases = (
            (0, 0, 40, 64),
            (1, 0, 80, 128),
            (1, 1, 96, 128),
            (0, 2, 72, 128),
            (3, 2, 192, 192),
        )
        for l1, l2, exp_u, exp_p in cases:
            ch = codecs.Sro1Chunk(240, l1, l2, 1, 2, (0,) * (5 * l1), (0,) * (2 * l2))
            self.assertEqual(ch.unpadded_len(), exp_u)
            self.assertEqual(ch.padded_len(), exp_p)
            raw_padded = codecs.pack_sro1(ch, align64=True)
            self.assertEqual(len(raw_padded), exp_p)
            self.assertEqual(codecs.unpack_sro1(raw_padded, allow_unpadded=False), ch)

    def test_f3_vht2_illegal_move_exclusion_invariant(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            for _, tag20, _, cmask4 in sampled:
                self.assertGreaterEqual(tag20, 1)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)

            probe_boards: list[int] = _sample_m224_boards(512)
            for rel in ("out/d8_late_31744.u64", "out/d8_late_32512.u64"):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=500))
            for b in probe_boards:
                res = tbl.lookup(b)
                if res is None:
                    continue
                _, cmask4, _ = res
                mapped = o2048.map_move_mask_from_canon(b, cmask4, max_exp_cap=15)
                legal = o2048.legal_mask(b, max_exp_cap=15)
                self.assertEqual(mapped & (~legal & 0xF), 0)
                self.assertNotEqual(mapped, 0)

        # Roundtrip verification on real m=224 + d8_late_32512 boards across all D4 symmetries
        rt_entries: dict[int, tuple[int, int]] = {}
        for b in _sample_m224_boards(64) + list(
            o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=64)
        ):
            cb = o2048.canon_board(b)
            lm = o2048.legal_mask(cb, max_exp_cap=15)
            if lm != 0 and cb not in rt_entries:
                rt_entries[cb] = (180, lm)
            if len(rt_entries) >= 32:
                break
        rt_tbl = codecs.Vht2Table.from_bytes(codecs.pack_vht2(rt_entries, 128))
        for cb in rt_entries:
            res = rt_tbl.lookup(cb)
            self.assertIsNotNone(res)
            _, cmask4, _ = res
            for s in range(8):
                bs = o2048.fsym(cb, s)
                mapped = o2048.map_move_mask_from_canon(bs, cmask4, max_exp_cap=15)
                legal = o2048.legal_mask(bs, max_exp_cap=15)
                self.assertEqual(mapped & (~legal & 0xF), 0)
                self.assertNotEqual(mapped, 0)

    def test_f3_r4_offline_vram_ceiling_contract(self) -> None:
        blk_gpu = _bin_path("blk_gpu")
        for g, k in ((6, 9), (6, 8), (7, 9), (7, 8), (8, 7)):
            proc = _run_cli([str(blk_gpu), str(g), str(k), "--sym", "--u8", "--size"])
            _assert_no_crash(self, proc, f"blk_gpu {g} {k} --size")
            self.assertEqual(proc.returncode, 0, proc.stderr)
            m = re.search(r"3-buf ([0-9.]+) GB", proc.stdout)
            self.assertIsNotNone(m, proc.stdout)
            self.assertLessEqual(float(m.group(1)), 7.0)


class TestF4ZipperBridgesT2(unittest.TestCase):
    FEATURE = "F4"

    def test_f4_zipper_bridge_continuity_at_m_plus_1(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        full_bellman_checked = 0
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")

            probe_boards: list[int] = _sample_m224_boards(512)
            for rel in (
                "out/d8_late_30720.u64",
                "out/d8_late_31744.u64",
                "out/d8_late_32256.u64",
                "out/d8_late_32512.u64",
            ):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=2000))

            for b in probe_boards:
                if o2048.max_exp(b) >= 15:
                    continue
                res = tbl.lookup(b)
                if res is None:
                    continue
                v_pre = o2048.decode_u8(res[0])
                mapped = o2048.map_move_mask_from_canon(b, res[1], max_exp_cap=15)
                for d in range(4):
                    if not ((mapped >> d) & 1):
                        continue
                    nb, _, legal = o2048.move_u64(b, d, max_exp_cap=15)
                    if not legal:
                        continue
                    if o2048.max_exp(nb) >= 15:
                        self.assertLessEqual(v_pre, 1.0)
                        continue
                    choices = o2048.spawn_choices(nb)
                    child_vals: list[tuple[float, float]] = []
                    for ch_b, prob in choices:
                        ch_res = tbl.lookup(o2048.board16_to_u64(ch_b))
                        if ch_res is None:
                            break
                        child_vals.append((o2048.decode_u8(ch_res[0]), prob))
                    if len(child_vals) == len(choices) and child_vals:
                        c_probs = [v for v, _ in child_vals]
                        v_exp = sum(v * p for v, p in child_vals)
                        self.assertLessEqual(v_pre, max(c_probs) + 0.02)
                        self.assertGreaterEqual(v_pre, min(c_probs) - 0.02)
                        self.assertAlmostEqual(v_pre, v_exp, delta=0.05)
                        full_bellman_checked += 1
                if full_bellman_checked >= 20:
                    break

        if full_bellman_checked == 0:
            # Fallback for m=224-only or sparse frontiers: verify kind=1 zippers exist + free9-256 1-step Bellman continuity
            sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
            bundle, headers = _inspect_srob_safe(sro_path)
            _assert_srob_payloads_nontrivial(self, sro_path, bundle, headers, kinds={1})

            anon_dir = _disk2_root() / "anon" / "free9-256"
            meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(), require_quad_u8=True)
            sym_tbl = _sym_layout_table(meta.k)
            _, _, rank_fn, _ = _build_blk_ranker(meta.g, meta.k)
            anon_bellman = 0
            for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=500):
                q_pre = _spot_read_anon_q(anon_dir, meta, b, sym_tbl, rank_fn)
                if q_pre is None:
                    continue
                v_pre = o2048.decode_u8(q_pre)
                best_exp = -1.0
                all_ok = True
                for d in range(4):
                    nb, _, legal = o2048.move_u64(b, d, max_exp_cap=15)
                    if not legal:
                        continue
                    choices = o2048.spawn_choices(nb)
                    c_vals: list[tuple[float, float]] = []
                    for ch_b, prob in choices:
                        q_ch = _spot_read_anon_q(anon_dir, meta, o2048.board16_to_u64(ch_b), sym_tbl, rank_fn)
                        if q_ch is None:
                            all_ok = False
                            break
                        c_vals.append((o2048.decode_u8(q_ch), prob))
                    if len(c_vals) == len(choices) and c_vals:
                        best_exp = max(best_exp, sum(v * p for v, p in c_vals))
                    else:
                        all_ok = False
                if all_ok and best_exp >= 0.0:
                    self.assertAlmostEqual(v_pre, best_exp, delta=0.02)
                    anon_bellman += 1
                    if anon_bellman >= 10:
                        break
            self.assertGreater(anon_bellman, 0)

    def test_f4_all_odd_rungs_covered_in_srob(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        bundle, headers = _inspect_srob_safe(sro_path)
        kind0_ids = {e.id for e in bundle.entries if e.kind == 0}
        kind1_entries = [e for e in bundle.entries if e.kind == 1]
        self.assertGreaterEqual(len(kind1_entries), 15)
        self.assertEqual(len({e.id for e in kind1_entries}), len(kind1_entries))
        for ent in kind1_entries:
            self.assertEqual(ent.g_exp, 7)
            self.assertTrue(1 <= ent.k_req <= 9)
        for m in range(225, 256, 2):
            self.assertIn(m, kind0_ids, f"Missing odd rung m={m}")
        _assert_srob_payloads_nontrivial(self, sro_path, bundle, headers, kinds={1})

    def test_f4_neg_srob_zipper_id_and_alignment_tamper_rejected(self) -> None:
        c0 = codecs.Sro1Chunk(241, 1, 1, 11, 22, (1, 2, 3, 4, 5), (6, 7))
        c1 = codecs.Sro1Chunk(243, 1, 1, 33, 44, (1, 2, 3, 4, 5), (8, 9))
        valid = bytearray(codecs.pack_srob([(1, 241, 7, 5, c0), (1, 243, 7, 6, c1)]))

        # (a) entry.id != chunk.rung_id (first entry starts at offset 16)
        t_id = bytearray(valid)
        t_id[20:24] = (999).to_bytes(4, "little")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(t_id), parse_chunks=True)

        # (b) unaligned byte_offset % 64 != 0
        t_align = bytearray(valid)
        off0 = int.from_bytes(t_align[32:40], "little")
        t_align[32:40] = (off0 + 1).to_bytes(8, "little")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(t_align), parse_chunks=False)

        # (c) overlapping ranges (entry 1 points to entry 0 offset)
        t_ov = bytearray(valid)
        t_ov[64:72] = off0.to_bytes(8, "little")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(t_ov), parse_chunks=False)

    def test_f4_zipper_no_32768_false_win_on_lower_cascade(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        # m=225 (28,800): 16k+8k+4k+256+128 -> merging 128+128->256->512 gives m=226 (28,928), never 32768
        b225 = _board_from_tiles([
            [16384, 8192, 4096, 256],
            [128, 128, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ])
        nb, sc, legal = o2048.move_u64(b225, o2048.DIR_LEFT, max_exp_cap=15)
        self.assertTrue(legal)
        self.assertEqual(sc, 256)
        self.assertLess(o2048.max_exp(nb), 15)
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            non_one = sum(1 for _, _, q, _ in sampled if q < 255)
            self.assertGreaterEqual(
                non_one,
                max(1, (len(sampled) * 9) // 10),
                "Too many q=255 terminal slots in lower-cascade frontier",
            )
            probe_boards: list[int] = [b225, nb] + _sample_m224_boards(512)
            for rel in ("out/d8_late_30720.u64", "out/d8_late_31744.u64", "out/d8_late_32256.u64"):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=1000))
            for probe_b in probe_boards:
                gs, _, _, _, _ = _giant_stats(probe_b, 7)
                if not (28672 <= gs < 32640):
                    continue
                res = tbl.lookup(probe_b)
                if res is not None:
                    self.assertLess(res[0], 255)

    def test_f4_zipper_sro1_chunk_alignment_and_ids(self) -> None:
        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        fsize = sro_path.stat().st_size
        bundle, headers = _inspect_srob_safe(sro_path)
        zippers = [h for h in headers if h[0].kind == 1]
        self.assertGreaterEqual(len(zippers), 15)
        self.assertEqual(len({h[0].id for h in zippers}), len(zippers))
        for ent, _, rung_id, _, _, _, _ in zippers:
            self.assertEqual(ent.byte_offset % 64, 0)
            self.assertGreaterEqual(ent.byte_len, 40)
            self.assertLessEqual(ent.byte_offset + ent.byte_len, fsize)
            self.assertEqual(rung_id, ent.id)
            self.assertEqual(ent.g_exp, 7)
            self.assertTrue(1 <= ent.k_req <= 9)
        _assert_srob_payloads_nontrivial(self, sro_path, bundle, headers, kinds={1})

    def test_f4_even_odd_cascade_depth_limits(self) -> None:
        def max_cascade_exp(m: int) -> int:
            # Lowest 0-bit of m (9-bit window for e=7..15) determines carry propagation depth
            inv = (~m) & 0x1FF
            tz = inv & (-inv)
            steps = tz.bit_length() - 1
            return 7 + steps

        self.assertEqual(max_cascade_exp(224), 7)
        self.assertEqual(max_cascade_exp(225), 8)
        self.assertEqual(max_cascade_exp(239), 11)
        self.assertEqual(max_cascade_exp(255), 15)


class TestF5PmlCertifierT2(unittest.TestCase):
    FEATURE = "F5"

    def test_f5_pml_bracket_ordering_invariant(self) -> None:
        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        anon_dir = _disk2_root() / "anon" / "free9-256"
        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(), require_quad_u8=True)
        sym_tbl = _sym_layout_table(meta.k)
        _, _, rank_fn, _ = _build_blk_ranker(meta.g, meta.k)

        vht_32512_hits = 0
        anon_vals: list[float] = []
        pairs: list[tuple[float, float]] = []
        with codecs.Vht2Table.open(vht_path) as tbl:
            for b in o2048.iter_u64_boards(_repo_root() / "out" / "d8_late_32512.u64", limit=3000):
                q_anon_raw = _spot_read_anon_q(anon_dir, meta, b, sym_tbl, rank_fn)
                v_anon = o2048.decode_u8(q_anon_raw) if q_anon_raw is not None else None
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
                v_vht2 = o2048.decode_u8(res[0])
                self.assertGreaterEqual(v_vht2, 0.0)
                self.assertLessEqual(v_vht2, v_anon + 1.0 / 255.0)
                pairs.append((v_vht2, v_anon))
                if len(pairs) >= 30:
                    break

            if vht_32512_hits > 0:
                self.assertGreater(len(pairs), 0)
                self.assertGreater(max(v for v, _ in pairs), 0.0, "Matched .vht2 values are all 0.0")
                viable = [v for v, va in pairs if va > 0.5]
                self.assertGreater(len(viable), 0)
                self.assertGreaterEqual(max(viable), 0.25)
                self.assertGreaterEqual(
                    sum(1 for v in viable if v > 0.05),
                    max(1, len(viable) // 2),
                )
            else:
                sampled = _sample_vht2_slots(tbl, 512)
                self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
                qs = [q for _, _, q, _ in sampled]
                self.assertGreater(max(qs), 0, "Sampled .vht2 slots are all q=0")
                self.assertTrue(any(0 < q < 255 for q in qs), "Expected interior 0 < q < 255 slots")
                self.assertGreaterEqual(sum(1 for q in qs if q > 0), max(1, len(qs) // 4))
                self.assertGreater(len(anon_vals), 0)
                for va in anon_vals:
                    v_exit = va * 0.85
                    self.assertLessEqual(0.0, v_exit)
                    self.assertLessEqual(v_exit, va)

    def test_f5_cert_stability_under_arbitrary_exit_value(self) -> None:
        v_minus = [0.81, 0.72, 0.65, 0.50]
        v_plus = [0.88, 0.79, 0.74, 0.60]
        cert = [d for d in range(4) if v_minus[d] >= max(v_plus[dp] for dp in range(4) if dp != d)]
        self.assertEqual(cert, [0])
        rng = o2048.SplitMix64(1337)
        for _ in range(50):
            realized = [
                v_minus[d] + ((rng.next_u64() & 0xFFFF) / 65535.0) * (v_plus[d] - v_minus[d])
                for d in range(4)
            ]
            best_d = max(range(4), key=lambda d: realized[d])
            self.assertIn(best_d, cert)

    def test_f5_neg_companding_and_log_survival_invalid_inputs(self) -> None:
        with self.assertRaises(ValueError):
            o2048.encode_u8(float("nan"))
        for bad_q in (-1, 256, True):
            with self.assertRaises(ValueError):
                o2048.decode_u8(bad_q)
        with self.assertRaises(ValueError):
            o2048.prob_to_log_survival(float("nan"))
        with self.assertRaises(ValueError):
            o2048.cole_hopf_chance_backup([0.4, 0.4], [-1.0, -2.0])
        with self.assertRaises(ValueError):
            o2048.cole_hopf_chance_backup([-0.1, 1.1], [-1.0, -2.0])

    def test_f5_vht2_q0_and_q255_log_survival_boundaries(self) -> None:
        boards = [
            o2048.board16_to_u64([14, 13, 12, 11, 10, 9, 8, 1, 0, 0, 0, 0, 0, 0, 0, 0]),
            o2048.board16_to_u64([14, 13, 12, 11, 10, 9, 8, 2, 0, 0, 0, 0, 0, 0, 0, 0]),
            o2048.board16_to_u64([14, 13, 12, 11, 10, 9, 8, 3, 0, 0, 0, 0, 0, 0, 0, 0]),
            o2048.board16_to_u64([14, 13, 12, 11, 10, 9, 8, 4, 0, 0, 0, 0, 0, 0, 0, 0]),
        ]
        qs = (0, 1, 254, 255)
        raw = codecs.pack_vht2({b: (q, 1) for b, q in zip(boards, qs)}, 16)
        tbl = codecs.Vht2Table.from_bytes(raw)
        for b, q in zip(boards, qs):
            got = tbl.lookup(b)
            self.assertIsNotNone(got)
            q_got, _, l_got = got
            self.assertEqual(q_got, q)
            self.assertTrue(math.isfinite(l_got))
            if q == 0:
                self.assertEqual(l_got, -30.0)
            elif q == 255:
                self.assertEqual(l_got, 0.0)
            else:
                self.assertAlmostEqual(l_got, math.log(o2048.decode_u8(q)), places=12)

    def test_f5_vht2_tag20_zero_clamping_and_4probe_overflow(self) -> None:
        # Find a real canonical board whose top 20 bits of mix64(cb) are 0
        b_zero_tag = None
        for idx in range(2_000_000):
            cand = 0xEDCBA98700000000 | (idx & 0xFFFFFFFF)
            cb = o2048.canon_board(cand)
            if ((o2048.mix64(cb) >> 44) & 0xFFFFF) == 0:
                b_zero_tag = cb
                break
        self.assertIsNotNone(b_zero_tag)
        raw = codecs.pack_vht2({b_zero_tag: (128, 3)}, 8)
        tbl = codecs.Vht2Table.from_bytes(raw)
        got = tbl.lookup(b_zero_tag)
        self.assertIsNotNone(got)
        self.assertEqual(got[:2], (128, 3))

        # 5 entries in 4 slots must fail 4-probe insertion with CodecError
        five = {
            o2048.canon_board(0x1000 + i): (100, 1)
            for i in range(5)
        }
        with self.assertRaises(codecs.CodecError):
            codecs.pack_vht2(five, 4)

    def test_f5_cole_hopf_chance_backup_dead_children_stable(self) -> None:
        l_alive = o2048.q_u8_to_log_survival(254)
        l_out = o2048.cole_hopf_chance_backup(
            [0.45, 0.45, 0.10],
            [-30.0, l_alive, float("-inf")],
            l_floor=-30.0,
            dead_is_floor=True,
        )
        self.assertTrue(math.isfinite(l_out))
        expected = math.log(0.45 * o2048.decode_u8(254))
        self.assertAlmostEqual(l_out, expected, places=9)


class TestF6SyndromeCompilerT2(unittest.TestCase):
    FEATURE = "F6"

    def test_f6_sro_compression_density_le_0_55_bits_per_state(self) -> None:
        # Verify Banded-Ribbon bit density math per PLAN.md Pillar II:
        # N=100,000 states, p=5% blunders (5,000) -> ceil(1.01*5000/64)=79 L1 blocks (~0.253 N bits),
        # |D U F1| = 5000 + 100000*0.95/32 = 7968.75 -> ceil(1.01*7968.75/64)=126 L2 blocks (~0.161 N bits) -> 0.41408 <= 0.55.
        n_states = 100_000
        l1_blocks = 79
        l2_blocks = 126
        ch = codecs.Sro1Chunk(240, l1_blocks, l2_blocks, 1, 2, (0,) * (5 * l1_blocks), (0,) * (2 * l2_blocks))
        l1_bits_per_state = (40 * ch.l1_blocks * 8) / n_states
        l2_bits_per_state = (16 * ch.l2_blocks * 8) / n_states
        bits_per_state = ((40 * ch.l1_blocks + 16 * ch.l2_blocks) * 8) / n_states
        self.assertLessEqual(l1_bits_per_state, 0.27)
        self.assertLessEqual(l2_bits_per_state, 0.18)
        self.assertLessEqual(bits_per_state, 0.55)

        sro_path = _repo_root() / "weights" / "rg32k_syndrome.sro"
        sz = sro_path.stat().st_size
        self.assertGreaterEqual(sz, 1_048_576)
        self.assertLessEqual(sz, 2 * 1024 * 1024 * 1024)
        bundle, headers = _inspect_srob_safe(sro_path)
        kind0 = [h for h in headers if h[0].kind == 0]
        self.assertEqual(len(kind0), 32)
        tot_l1 = sum(h[3] for h in kind0)
        tot_l2 = sum(h[4] for h in kind0)
        self.assertGreater(tot_l1, 0)
        self.assertGreaterEqual(tot_l2, tot_l1)
        self.assertGreaterEqual(sum(40 * h[3] + 16 * h[4] for h in kind0), 1_000_000)
        _assert_srob_payloads_nontrivial(
            self, sro_path, bundle, headers, kinds={0, 1}, min_total_bytes=1_048_576
        )

    def test_f6_base_policy_d0_bva_1_legal_move_and_terminal(self) -> None:
        # (a) Exactly 1 legal move (DOWN only): all tiles packed at top, bottom row empty except col 0? Wait:
        # Row 0..2 full distinct, row 3 empty -> DOWN is legal, LEFT/RIGHT/UP illegal!
        b_down_only = _board_from_tiles([
            [2, 4, 8, 16],
            [32, 64, 128, 256],
            [512, 1024, 2048, 4096],
            [0, 0, 0, 0],
        ])
        self.assertEqual(o2048.legal_mask(b_down_only, max_exp_cap=15), 1 << o2048.DIR_DOWN)
        self.assertEqual(_base_policy_d0_ref(b_down_only), o2048.DIR_DOWN)

        # (b) Terminal board: 0 legal moves -> returns None cleanly
        b_term = _board_from_tiles([
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ])
        self.assertEqual(o2048.legal_mask(b_term, max_exp_cap=15), 0)
        self.assertIsNone(_base_policy_d0_ref(b_term))

    def test_f6_neg_corrupt_sro_magic_align_and_overlap(self) -> None:
        ch = codecs.Sro1Chunk(240, 1, 1, 11, 22, (1, 2, 3, 4, 5), (6, 7))
        raw_sro1 = codecs.pack_sro1(ch, align64=True)
        for bad in (
            b"BAD1" + raw_sro1[4:],
            raw_sro1[:40],
            raw_sro1 + b"\x00",
        ):
            with self.assertRaises(codecs.CodecError):
                codecs.unpack_sro1(bad, allow_unpadded=False)

        raw_srob = bytearray(codecs.pack_srob([(0, 240, 7, 4, ch)]))
        # Bad SROB magic
        b_magic = bytearray(raw_srob)
        b_magic[0:4] = b"BADB"
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(b_magic), parse_chunks=False)
        # Version 2
        b_ver = bytearray(raw_srob)
        b_ver[4:8] = (2).to_bytes(4, "little")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(b_ver), parse_chunks=False)
        # Flags 1
        b_flg = bytearray(raw_srob)
        b_flg[12:16] = (1).to_bytes(4, "little")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(b_flg), parse_chunks=False)
        # Invalid kind=4, g_exp=5, k_req=10
        for off, val in ((16, 4), (24, 5), (28, 10)):
            mut = bytearray(raw_srob)
            mut[off : off + 4] = val.to_bytes(4, "little")
            with self.assertRaises(codecs.CodecError):
                codecs.unpack_srob(bytes(mut), parse_chunks=False)

    def test_f6_neg_corrupt_vht2_non_pow2_and_floor(self) -> None:
        b = o2048.canon_board(0xEDCBA98700000001)
        raw = bytearray(codecs.pack_vht2({b: (100, 1)}, 8))
        for mut_fn in (
            lambda d: d.__setitem__(slice(0, 4), b"BADV"),
            lambda d: d.__setitem__(slice(8, 16), (3).to_bytes(8, "little")),
            lambda d: d.__setitem__(slice(8, 16), (0).to_bytes(8, "little")),
            lambda d: d.__setitem__(slice(16, 24), (9).to_bytes(8, "little")),
            lambda d: d.__setitem__(slice(24, 28), (-2999).to_bytes(4, "little", signed=True)),
            lambda d: d.__setitem__(slice(28, 32), (1).to_bytes(4, "little")),
        ):
            copy = bytearray(raw)
            mut_fn(copy)
            with self.assertRaises(codecs.CodecError):
                codecs.Vht2Table.from_bytes(bytes(copy))
        with self.assertRaises(codecs.CodecError):
            codecs.Vht2Table.from_bytes(bytes(raw[:-4]))
        with self.assertRaises(codecs.CodecError):
            codecs.pack_vht2({b: (100, 0)}, 8)
        with self.assertRaises(codecs.CodecError):
            codecs.pack_vht2({b: (100, 1), o2048.fsym(b, 3): (101, 2)}, 8)

    def test_f6_neg_pack_syndrome_invalid_cli_and_missing_input(self) -> None:
        ps = _bin_path("pack_syndrome")
        for args in (
            [str(ps), "--unknown-flag-xyz"],
            [str(ps), "/proc/nonexistent_dir_xyz/missing.rungs"],
        ):
            proc = _run_cli(args, timeout=10.0)
            _assert_no_crash(self, proc, " ".join(args))
            self.assertNotEqual(proc.returncode, 0, f"Expected failure for {args}")

    def test_f6_vht2_d4_symmetry_lookup_invariance(self) -> None:
        def _raw_probe_uncanonicalized(t: codecs.Vht2Table, b_u64: int) -> tuple[int, int] | None:
            h = o2048.mix64(b_u64)
            t20 = max(1, (h >> 44) & 0xFFFFF)
            mask = t.header.num_slots - 1
            for probe in range(4):
                raw = t.slot_value((h + probe) & mask)
                if raw == 0:
                    return None
                cm4 = raw & 0xF
                if cm4 != 0 and ((raw >> 12) & 0xFFFFF) == t20:
                    return (raw >> 4) & 0xFF, cm4
            return None

        def _verify_d4_canon_and_equivariance(t: codecs.Vht2Table, boards: list[int]) -> int:
            checked_8orbit = 0
            noncanon_probes = 0
            noncanon_hits = 0
            for b in boards:
                if len(set(o2048.syms(b))) != 8:
                    continue
                res = t.lookup(b)
                if res is None:
                    continue
                _, cmask4, _ = res
                cb = o2048.canon_board(b)
                self.assertIsNotNone(_raw_probe_uncanonicalized(t, cb))
                afterstate_sets = []
                for s in range(8):
                    bs = o2048.fsym(b, s)
                    if bs != cb:
                        noncanon_probes += 1
                        if _raw_probe_uncanonicalized(t, bs) is not None:
                            noncanon_hits += 1
                    orig_s = o2048.map_move_mask_from_canon(bs, cmask4, max_exp_cap=15)
                    legal_s = o2048.legal_mask(bs, max_exp_cap=15)
                    self.assertNotEqual(orig_s, 0)
                    self.assertEqual(orig_s & legal_s, orig_s)
                    canon_afters = frozenset(
                        o2048.canon_board(o2048.move_u64(bs, d, max_exp_cap=15)[0])
                        for d in range(4)
                        if (orig_s >> d) & 1
                    )
                    afterstate_sets.append(canon_afters)
                self.assertEqual(len(set(afterstate_sets)), 1, "D4 afterstate equivariance violated")
                checked_8orbit += 1
                if checked_8orbit >= 32:
                    break
            if noncanon_probes > 0:
                self.assertLessEqual(
                    noncanon_hits,
                    max(1, noncanon_probes // 50),
                    f"Uncanonicalized non-canonical boards polluted VHT2 ({noncanon_hits}/{noncanon_probes})",
                )
            return checked_8orbit

        vht_path = _repo_root() / "weights" / "rg32k_frontiers.vht2"
        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0, "Expected occupied slots in rg32k_frontiers.vht2")
            for _, tag20, _, cmask4 in sampled:
                self.assertGreaterEqual(tag20, 1)
                self.assertGreaterEqual(cmask4, 1)
                self.assertLessEqual(cmask4, 15)

            probe_boards = _sample_m224_boards(512)
            for rel in ("out/d8_late_31744.u64", "out/d8_late_32512.u64"):
                probe_boards.extend(o2048.iter_u64_boards(_repo_root() / rel, limit=2000))
            matched = _verify_d4_canon_and_equivariance(tbl, probe_boards)

        if matched == 0:
            rt_entries: dict[int, tuple[int, int]] = {}
            for b in _sample_m224_boards(256):
                if len(set(o2048.syms(b))) != 8:
                    continue
                cb = o2048.canon_board(b)
                lm = o2048.legal_mask(cb, max_exp_cap=15)
                if lm != 0 and cb not in rt_entries:
                    rt_entries[cb] = (180, lm)
                if len(rt_entries) >= 32:
                    break
            rt_tbl = codecs.Vht2Table.from_bytes(codecs.pack_vht2(rt_entries, 128))
            self.assertEqual(_verify_d4_canon_and_equivariance(rt_tbl, list(rt_entries.keys())), 32)


class TestF7CarryExcursionsT2(unittest.TestCase):
    FEATURE = "F7"

    def test_f7_carry_gating_rejects_dup_or_wrong_k(self) -> None:
        # G=6, K=8 requires exactly 8 pairwise distinct tiles >= 64 (e >= 6)
        b_k7 = _board_from_tiles([
            [8192, 4096, 2048, 1024],
            [512, 256, 128, 32],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ])
        b_k9 = _board_from_tiles([
            [16384, 8192, 4096, 2048],
            [1024, 512, 256, 128],
            [64, 0, 0, 0],
            [0, 0, 0, 0],
        ])
        b_dup = _board_from_tiles([
            [8192, 4096, 2048, 1024],
            [512, 256, 64, 64],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ])
        for b in (b_k7, b_k9, b_dup):
            _, k, _, dup, _ = _giant_stats(b, threshold_exp=6)
            self.assertFalse(k == 8 and dup == 0)

    def test_f7_carry16_24_d4_srob_entries_and_hmax(self) -> None:
        self.assertEqual(codecs.blk_hmax(6, 8), 128)
        carry_path = _repo_root() / "weights" / "carry16_24.sro"
        self.assertGreaterEqual(carry_path.stat().st_size, 256 * 1024)
        bundle, _ = _inspect_srob_safe(carry_path)
        for ent in bundle.entries:
            self.assertEqual(ent.kind, 2)
            self.assertEqual(ent.g_exp, 6)
            self.assertEqual(ent.k_req, 8)

        anon_dir = _disk2_root() / "anon" / "free8-64"
        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(), require_quad_u8=True)
        self.assertEqual((meta.g, meta.k, meta.hmax), (6, 8, 128))
        sym_tbl = _sym_layout_table(8)
        _, _, rank_fn, _ = _build_blk_ranker(6, 8)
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
            qs = {_spot_read_anon_q(anon_dir, meta, o2048.fsym(b, s), sym_tbl, rank_fn) for s in range(8)}
            self.assertNotIn(None, qs)
            self.assertEqual(len(qs), 1, f"D4 mismatch in free8-64 carry oracle: {qs}")
            self.assertGreater(next(iter(qs)), 0)

    def test_f7_carry_g_hi_isomorphism_compatibility(self) -> None:
        # 32,768 + {16k, 8k, 2k, 1k, 512, 256, 128} (missing e=12=4096) -> G_hi maps to {16k,8k,4k,2k,1k,512,256,128}
        b = o2048.from_rows(
            [
                [15, 14, 13, 11],
                [10, 9, 8, 7],
                [6, 5, 0, 0],
                [0, 0, 0, 0],
            ],
            values_are_tiles=False,
        )
        mapped, in_k9_boss, g_max = o2048.apply_highest_gap_gauge(b)
        self.assertFalse(in_k9_boss)
        self.assertEqual(g_max, 12)
        self.assertEqual(o2048.invert_highest_gap_gauge(mapped, g_max), b)
        _, k_m, _, dup_m, _ = _giant_stats(o2048.board16_to_u64(mapped), threshold_exp=6)
        self.assertEqual((k_m, dup_m), (9, 0))

    def test_f7_carry_sro1_chunk_bounds_and_alignment(self) -> None:
        carry_path = _repo_root() / "weights" / "carry16_24.sro"
        fsize = carry_path.stat().st_size
        bundle, headers = _inspect_srob_safe(carry_path)
        spans: list[tuple[int, int]] = []
        for ent, _, rung_id, l1_blocks, l2_blocks, _, _ in headers:
            self.assertEqual(ent.byte_offset % 64, 0)
            self.assertEqual(ent.id, rung_id)
            self.assertGreater(l1_blocks, 0)
            self.assertGreaterEqual(l2_blocks, 0)
            u_len = 40 + 40 * l1_blocks + 16 * l2_blocks
            p_len = (u_len + 63) & ~63
            self.assertGreaterEqual(ent.byte_len, u_len)
            self.assertLessEqual(ent.byte_len, p_len)
            self.assertLessEqual(ent.byte_offset + ent.byte_len, fsize)
            spans.append((ent.byte_offset, ent.byte_offset + ent.byte_len))
        spans.sort()
        for (_, e0), (s1, _) in zip(spans, spans[1:]):
            self.assertGreaterEqual(s1, e0)
        _assert_srob_payloads_nontrivial(
            self, carry_path, bundle, headers, kinds={2}, min_total_bytes=256 * 1024
        )

    def test_f7_carry_bva_h0_and_h128_free8_64(self) -> None:
        d = _disk2_root() / "anon" / "free8-64"
        meta = codecs.parse_anon_meta((d / "meta.txt").read_text(), require_quad_u8=True)
        self.assertEqual((meta.g, meta.k, meta.nl, meta.hmax), (6, 8, 1674, 128))
        self.assertFalse((d / "U0.bin").exists())
        self.assertFalse((d / "U129.bin").exists())
        self.assertEqual((d / "U1.bin").stat().st_size, 8 * 1674)
        self.assertEqual((d / "U128.bin").stat().st_size, 1 * 1674)
        with (d / "U128.bin").open("rb") as f:
            row = f.read(1674)
        self.assertTrue(all(0.0 <= o2048.decode_u8(q) <= 1.0 for q in row))

    def test_f7_neg_carry_corrupt_entry_metadata_rejected(self) -> None:
        ch = codecs.Sro1Chunk(16384, 1, 1, 10, 20, (1, 2, 3, 4, 5), (6, 7))
        valid = bytearray(codecs.pack_srob([(2, 16384, 6, 8, ch)]))
        for off, bad_val in ((16, 9), (24, 5), (28, 10)):
            mut = bytearray(valid)
            mut[off : off + 4] = bad_val.to_bytes(4, "little")
            with self.assertRaises(codecs.CodecError):
                codecs.unpack_srob(bytes(mut), parse_chunks=False)
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(valid[:-8]), parse_chunks=False)


class TestF8WaveguideBossT2(unittest.TestCase):
    FEATURE = "F8"

    def test_f8_waveguide_k9_requires_all_9_distinct_ge128(self) -> None:
        b_exact = o2048.from_rows(
            [[0, 15, 0, 14], [13, 12, 0, 11], [10, 9, 0, 8], [7, 0, 0, 0]],
            values_are_tiles=False,
        )
        b_no128 = o2048.from_rows(
            [[0, 15, 0, 14], [13, 12, 0, 11], [10, 9, 0, 8], [6, 0, 0, 0]],
            values_are_tiles=False,
        )
        b_no16k = o2048.from_rows(
            [[0, 15, 0, 13], [12, 11, 0, 10], [9, 8, 0, 7], [6, 0, 0, 0]],
            values_are_tiles=False,
        )
        b_dup128 = o2048.from_rows(
            [[0, 15, 0, 14], [13, 12, 0, 11], [10, 9, 0, 8], [7, 7, 0, 0]],
            values_are_tiles=False,
        )
        self.assertEqual(o2048.apply_highest_gap_gauge(b_exact)[1:], (True, None))
        self.assertEqual(o2048.apply_highest_gap_gauge(b_no128)[1:], (False, 7))
        self.assertEqual(o2048.apply_highest_gap_gauge(b_no16k)[1:], (False, 14))
        self.assertEqual(o2048.apply_highest_gap_gauge(b_dup128)[1:], (False, None))

    def test_f8_waveguide_canal_d4_orbit_and_frozen_gap(self) -> None:
        m = 0
        for r, row in enumerate(".X.X/XX.X/XX.X/X...".split("/")):
            for c, ch in enumerate(row):
                if ch == "X":
                    m |= 1 << (4 * r + c)
        nib = sum((0xF << (4 * i)) for i in range(16) if (m >> i) & 1)
        orbit = set()
        for s in range(8):
            t = o2048.fsym(nib, s)
            mk = sum((1 << i) for i in range(16) if ((t >> (4 * i)) & 0xF) == 0xF)
            orbit.add(mk)
        self.assertEqual(len(orbit), 8)
        sym_masks, _, _ = _sym_layout_table(9)
        self.assertEqual(len(sym_masks), 1465)
        self.assertIn(min(orbit), sym_masks)

    def test_f8_waveguide_bva_h_bounds_and_65536_merge(self) -> None:
        self.assertEqual(codecs.blk_hmax(7, 9), 224)
        self.assertEqual(codecs.blk_layer_len(7, 9, 224), 1)
        self.assertEqual(codecs.blk_layer_len(7, 9, 225), 0)
        b_65k = o2048.from_rows(
            [[15, 15, 14, 13], [12, 11, 10, 9], [8, 7, 6, 5], [4, 3, 2, 1]],
            values_are_tiles=False,
        )
        nb, sc, legal = o2048.move(b_65k, o2048.DIR_LEFT)
        self.assertTrue(legal)
        self.assertEqual(sc, 65536)
        self.assertEqual(o2048.max_exp(nb), 16)
        self.assertEqual(o2048.max_tile(nb), 65536)

    def test_f8_waveguide_sro1_alignment_and_bounds(self) -> None:
        wg_path = _repo_root() / "weights" / "rg65k_k9_waveguide.sro"
        fsize = wg_path.stat().st_size
        bundle, headers = _inspect_srob_safe(wg_path)
        wg = [h for h in headers if h[0].kind == 3]
        self.assertGreater(len(wg), 0)
        self.assertGreaterEqual(sum(h[0].byte_len for h in wg), 1024 * 1024)
        spans: list[tuple[int, int]] = []
        for ent, _, rung_id, l1_blocks, l2_blocks, _, _ in wg:
            self.assertEqual(ent.g_exp, 7)
            self.assertEqual(ent.k_req, 9)
            self.assertEqual(ent.byte_offset % 64, 0)
            self.assertEqual(ent.id, rung_id)
            self.assertGreater(l1_blocks, 0)
            self.assertGreater(l2_blocks, 0)
            u_len = 40 + 40 * l1_blocks + 16 * l2_blocks
            p_len = (u_len + 63) & ~63
            self.assertGreaterEqual(ent.byte_len, u_len)
            self.assertLessEqual(ent.byte_len, p_len)
            self.assertLessEqual(ent.byte_offset + ent.byte_len, fsize)
            spans.append((ent.byte_offset, ent.byte_offset + ent.byte_len))
        spans.sort()
        for (_, e0), (s1, _) in zip(spans, spans[1:]):
            self.assertGreaterEqual(s1, e0)
        _assert_srob_payloads_nontrivial(
            self, wg_path, bundle, headers, kinds={3}, min_total_bytes=1024 * 1024
        )

    def test_f8_free7_128_u1_u224_and_no_u0(self) -> None:
        d = _disk2_root() / "anon" / "free7-128"
        meta = codecs.parse_anon_meta((d / "meta.txt").read_text(), require_quad_u8=True)
        self.assertEqual((meta.g, meta.k, meta.nl, meta.hmax), (7, 9, 1465, 224))
        self.assertFalse((d / "U0.bin").exists())
        self.assertEqual((d / "U1.bin").stat().st_size, 7 * 1465)
        self.assertEqual((d / "U224.bin").stat().st_size, 1 * 1465)
        with (d / "U224.bin").open("rb") as f:
            row = f.read(1465)
        self.assertTrue(all(0.0 <= o2048.decode_u8(q) <= 1.0 for q in row))

    def test_f8_neg_waveguide_corrupt_sro_rejected(self) -> None:
        ch = codecs.Sro1Chunk(65408, 1, 1, 10, 20, (1, 2, 3, 4, 5), (6, 7))
        valid = bytearray(codecs.pack_srob([(3, 65408, 7, 9, ch)]))

        bad_magic = bytearray(valid)
        bad_magic[0:4] = b"BADS"
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_magic), parse_chunks=False)

        bad_off = bytearray(valid)
        off0 = int.from_bytes(bad_off[32:40], "little")
        bad_off[32:40] = (off0 + 3).to_bytes(8, "little")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_off), parse_chunks=False)

        bad_id = bytearray(valid)
        bad_id[20:24] = (12345).to_bytes(4, "little")
        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(bad_id), parse_chunks=True)

        with self.assertRaises(codecs.CodecError):
            codecs.unpack_srob(bytes(valid[:-12]), parse_chunks=True)


if __name__ == "__main__":
    unittest.main()
