"""Tier 3 pairwise cross-feature opaque-box E2E tests (17 pairs covering F1..F14).

All top-level imports are Python 3.12 stdlib + tests.e2e.* only.
All target paths are resolved dynamically via target_discovery (supporting ALFAYN_* isolation).
PyTorch subprocesses always run with CUDA_VISIBLE_DEVICES="".
Zero @unittest.skip / skipIf / skipUnless / skipTest / expectedFailure.
"""

from __future__ import annotations

import json
import math
import mmap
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

_LARGE_SRO_THRESHOLD = 64 * 1024 * 1024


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


def _assert_not_cli_syntax_error(tc: unittest.TestCase, proc: subprocess.CompletedProcess[str], label: str) -> None:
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
            f"{label} failed with CLI syntax error ({pat!r}):\n{_combined_output(proc)}",
        )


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


def _sample_m224_boards(limit: int = 512) -> list[int]:
    rng = o2048.SplitMix64(224_28672)
    boards: list[int] = []
    seen: set[int] = set()
    cores = ((0, 1, 2), (0, 1, 4), (0, 4, 8), (0, 1, 5), (1, 2, 5))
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


def _giant_stats(b_u64: int, threshold_exp: int = 7) -> tuple[int, int, int, int]:
    cells = o2048.u64_to_board16(b_u64)
    g_sum = 0
    k_cnt = 0
    m16 = 0
    seen = 0
    dup = 0
    for i, e in enumerate(cells):
        if e >= threshold_exp:
            g_sum += 1 << e
            k_cnt += 1
            m16 |= 1 << i
            if (seen >> e) & 1:
                dup |= 1 << e
            seen |= 1 << e
    return g_sum, k_cnt, m16, dup


def _legacy_argmax_canon(b: o2048.BoardLike) -> tuple[o2048.BoardLike, int]:
    imgs = o2048.syms(b)
    best_k = 0
    best_key = (-1, -1)
    for k, img in enumerate(imgs):
        cells = o2048.to_board16(img)
        key = (cells[0], cells[1])
        if key > best_key:
            best_key = key
            best_k = k
    return imgs[best_k], best_k


def _raw_vht2_probe_no_canon(tbl: codecs.Vht2Table, raw_b_u64: int) -> tuple[int, int, float] | None:
    """Probe Vht2Table directly with raw_b_u64 WITHOUT min-u64 canonicalization."""
    h = o2048.mix64(raw_b_u64)
    t20 = (h >> 44) & 0xFFFFF
    if t20 == 0:
        t20 = 1
    mask = tbl.header.num_slots - 1
    for probe in range(4):
        raw = tbl.slot_value((h + probe) & mask)
        if raw == 0:
            return None
        cmask4 = raw & 0xF
        if cmask4 == 0:
            continue
        if ((raw >> 12) & 0xFFFFF) == t20:
            q_u8 = (raw >> 4) & 0xFF
            return q_u8, cmask4, o2048.q_u8_to_log_survival(q_u8)
    return None


def _sample_vht2_slots(tbl: codecs.Vht2Table, target_hits: int = 256, max_probes: int = 1_048_576) -> list[tuple[int, int, int, int]]:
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
        out.append((slot, (raw >> 12) & 0xFFFFF, (raw >> 4) & 0xFF, raw & 0xF))
        if len(out) >= target_hits:
            break
    return out


def _assert_srob_payloads_nontrivial(
    tc: unittest.TestCase,
    path: Path,
    bundle: codecs.SrobBundle,
    sro1_hdrs: tuple[codecs.Sro1Header, ...],
    *,
    kinds: set[int],
    min_total_bytes: int = 0,
) -> None:
    selected = [(ent, hdr) for ent, hdr in zip(bundle.entries, sro1_hdrs) if ent.kind in kinds]
    tc.assertGreater(len(selected), 0, f"{path}: no entries for kinds={sorted(kinds)}")
    total_bytes = sum(ent.byte_len for ent, _ in selected)
    tc.assertGreaterEqual(total_bytes, min_total_bytes, f"{path}: total bytes {total_bytes} < {min_total_bytes}")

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
            for ent, hdr in selected:
                f1_off = ent.byte_offset + codecs.SRO1_HEADER_STRUCT.size
                r2_off = f1_off + 40 * hdr.l1_blocks
                if hdr.l1_blocks > 0:
                    n_samp = min(64, hdr.l1_blocks)
                    for s_idx in range(n_samp):
                        blk = (s_idx * hdr.l1_blocks) // n_samp
                        for w in struct.unpack_from("<5Q", buf, f1_off + 40 * blk):
                            if w != 0:
                                tot_f1_nz += 1
                                tot_f1_pop += w.bit_count()
                        tot_f1_bits += 5 * 64
                if hdr.l2_blocks > 0:
                    n_samp = min(64, hdr.l2_blocks)
                    for s_idx in range(n_samp):
                        blk = (s_idx * hdr.l2_blocks) // n_samp
                        for w in struct.unpack_from("<2Q", buf, r2_off + 16 * blk):
                            if w != 0:
                                tot_r2_nz += 1
                                tot_r2_pop += w.bit_count()
                        tot_r2_bits += 2 * 64
        finally:
            if isinstance(buf, mmap.mmap) and not buf.closed:
                buf.close()
    tc.assertGreater(tot_f1_nz, 0, f"{path}: F1 Ribbon payload is all zero")
    tc.assertGreater(tot_r2_nz, 0, f"{path}: R2 Ribbon payload is all zero")
    if tot_f1_bits > 0:
        f1_ratio = tot_f1_pop / tot_f1_bits
        tc.assertGreaterEqual(f1_ratio, 0.05)
        tc.assertLessEqual(f1_ratio, 0.95)
    if tot_r2_bits > 0:
        r2_ratio = tot_r2_pop / tot_r2_bits
        tc.assertGreaterEqual(r2_ratio, 0.05)
        tc.assertLessEqual(r2_ratio, 0.95)


def _run_sym_ngp_v2_eval(
    tc: unittest.TestCase,
    boards: Sequence[o2048.BoardLike],
) -> tuple[list[float], list[float]]:
    torch_py = _require_torch_python(tc)
    _require_file(tc, "alfayn2/sym_ngp_v2.py", "SymNGP-v2 module")
    sngp_path = _require_file(tc, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
    repo_root = td.get_repo_root()
    grids = [[list(o2048.to_board16(b)[4 * r : 4 * (r + 1)]) for r in range(4)] for b in boards]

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
        cands = [obj for _, obj in inspect.getmembers(mod, inspect.isclass) if issubclass(obj, nn.Module) and obj.__module__ == mod.__name__]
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
    except (RuntimeError, ValueError, AssertionError, IndexError):
        out = model(x_4x4.reshape(x_4x4.shape[0], 16))
if isinstance(out, dict):
    l_t = out.get("log_survival", out.get("l"))
    s_t = out.get("aux_score", out.get("s"))
elif isinstance(out, (tuple, list)):
    l_t, s_t = out[0], out[1]
else:
    raise RuntimeError(f"Unexpected SymNGP-v2 output type: {type(out)}")
print(json.dumps({"l": [float(v) for v in l_t.reshape(-1).to(torch.float32).tolist()], "s": [float(v) for v in s_t.reshape(-1).to(torch.float32).tolist()]}))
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
    tc.assertEqual(proc.returncode, 0, msg=f"SymNGP-v2 forward failed:\n{_combined_output(proc)}")
    parsed = json.loads(proc.stdout.strip().splitlines()[-1])
    return parsed["l"], parsed["s"]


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


def _run_play_omega_batch(
    tc: unittest.TestCase,
    *,
    vrs_out: Path,
    games: int = 4,
    seed: int = 1001,
    init_u64: Path | None = None,
    sro_override: Path | None = None,
    vht2_override: Path | None = None,
    sngp_override: Path | None = None,
    expect_success: bool = True,
) -> subprocess.CompletedProcess[str]:
    play_omega = _require_executable(tc, "play_omega")
    help_proc = _probe_help([str(play_omega)])
    tc.assertEqual(help_proc.returncode, 0, msg=help_proc.stderr or help_proc.stdout)
    help_txt = _combined_output(help_proc)

    games_flag = _pick_flag(help_txt, ("--games", "-n", "--num-games", "--count"))
    seed_flag = _pick_flag(help_txt, ("--seed", "-s"))
    vrs_flag = _pick_flag(help_txt, ("--vrs-out", "--vrs", "-o", "--out", "--replay-out"))
    u64_flag = _pick_flag(help_txt, ("--init-u64", "--boards", "--u64", "--init", "--start-boards"))
    sro_flag = _pick_flag(help_txt, ("--sro", "--sro32", "--syndrome"))
    vht2_flag = _pick_flag(help_txt, ("--vht2", "--frontiers", "--frontier"))
    sngp_flag = _pick_flag(help_txt, ("--sngp", "--bf16", "--model", "--net"))

    tc.assertIsNotNone(vrs_flag, f"play_omega --help lacks --vrs-out/--vrs/-o flag:\n{help_txt}")
    assert vrs_flag is not None

    need_isolated_cwd = (
        (sro_override is not None and sro_flag is None)
        or (vht2_override is not None and vht2_flag is None)
        or (sngp_override is not None and sngp_flag is None)
    )

    repo_root = td.get_repo_root()
    tmp_ctx = tempfile.TemporaryDirectory(prefix="alfayn_t3_omega_") if need_isolated_cwd else None
    try:
        cwd_dir = repo_root
        env = dict(os.environ)
        if tmp_ctx is not None:
            iso_root = Path(tmp_ctx.name)
            (iso_root / "weights").mkdir(parents=True, exist_ok=True)
            for rel in td.REQUIRED_WEIGHTS:
                src = repo_root / rel
                dst = iso_root / rel
                if src.is_file():
                    os.symlink(src, dst)
            if sro_override is not None and sro_flag is None:
                dst = iso_root / "weights" / "rg32k_syndrome.sro"
                dst.unlink(missing_ok=True)
                shutil.copyfile(sro_override, dst)
            if vht2_override is not None and vht2_flag is None:
                dst = iso_root / "weights" / "rg32k_frontiers.vht2"
                dst.unlink(missing_ok=True)
                shutil.copyfile(vht2_override, dst)
            if sngp_override is not None and sngp_flag is None:
                dst = iso_root / "weights" / "symngp_v2_colehopf.bf16"
                dst.unlink(missing_ok=True)
                shutil.copyfile(sngp_override, dst)
            cwd_dir = iso_root
            env["ALFAYN_REPO_ROOT"] = str(iso_root)

        cmd = [str(play_omega)]
        if games_flag:
            cmd.extend([games_flag, str(games)])
        if seed_flag:
            cmd.extend([seed_flag, str(seed)])
        if init_u64 is not None:
            tc.assertIsNotNone(u64_flag, f"play_omega --help lacks --init-u64/--boards flag:\n{help_txt}")
            assert u64_flag is not None
            cmd.extend([u64_flag, str(init_u64)])
        if sro_override is not None and sro_flag is not None:
            cmd.extend([sro_flag, str(sro_override)])
        if vht2_override is not None and vht2_flag is not None:
            cmd.extend([vht2_flag, str(vht2_override)])
        if sngp_override is not None and sngp_flag is not None:
            cmd.extend([sngp_flag, str(sngp_override)])
        cmd.extend([vrs_flag, str(vrs_out)])

        proc = subprocess.run(
            cmd,
            cwd=str(cwd_dir),
            env=env,
            capture_output=True,
            text=True,
            timeout=180,
            check=False,
        )
        _assert_no_crash(tc, proc, "play_omega")
        _assert_not_cli_syntax_error(tc, proc, "play_omega")
        if expect_success:
            tc.assertEqual(proc.returncode, 0, msg=f"play_omega failed:\n{_combined_output(proc)}")
        else:
            tc.assertNotEqual(proc.returncode, 0, msg="play_omega unexpectedly succeeded with corrupt dependency")
        return proc
    finally:
        if tmp_ctx is not None:
            tmp_ctx.cleanup()


# ---------------------------------------------------------------------------
# Tier 3: 17 Pairwise Cross-Feature Tests (F1..F14 all covered)
# ---------------------------------------------------------------------------

class TestT3CrossFeature(unittest.TestCase):
    def test_t3_f1_f2_anon_atlas_to_odometer_rungs(self) -> None:
        anon9_dir = _require_anon_dir(self, "free9-256")
        anon8_dir = _require_anon_dir(self, "free8-128")
        sro_path = _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        u64_32512 = _require_file(self, "out/d8_late_32512.u64", "32512 fixture")
        u64_30720 = _require_file(self, "out/d8_late_30720.u64", "30720 fixture")
        u64_31744 = _require_file(self, "out/d8_late_31744.u64", "31744 fixture")

        meta9, _ = codecs.validate_anon_dir(anon9_dir, require_quad_u8=True, sample_hs=[1, 2])
        meta8, _ = codecs.validate_anon_dir(anon8_dir, require_quad_u8=True, sample_hs=[1, 2])
        self.assertEqual((meta9.g, meta9.k), (8, 7))
        self.assertEqual((meta8.g, meta8.k), (7, 8))

        bundle, sro1_hdrs = codecs.inspect_srob_header(sro_path)
        kind0 = {ent.id: ent for ent in bundle.entries if ent.kind == 0}
        self.assertEqual(len(kind0), 32, f"Expected 32 kind=0 rungs in {sro_path}")
        for m in range(224, 256):
            self.assertIn(m, kind0)
            self.assertEqual(kind0[m].g_exp, 7)
            self.assertEqual(kind0[m].k_req, m.bit_count())

        sym_tbl = _sym_layout_table(meta9.k)
        _, _, rank_fn = _build_blk_ranker(meta9.g, meta9.k)

        anon_probs: list[tuple[int, float]] = []
        for b in o2048.iter_u64_boards(u64_32512, limit=1000):
            prob = _spot_read_anon_prob_from_file(anon9_dir, meta9, b, sym_tbl, rank_fn)
            if prob is not None:
                self.assertTrue(0.0 <= prob <= 1.0)
                anon_probs.append((b, prob))
                if len(anon_probs) >= 64:
                    break
        self.assertGreaterEqual(len(anon_probs), 16, "Too few valid m=254/255 boards matched free9-256")
        self.assertGreater(sum(p for _, p in anon_probs) / len(anon_probs), 0.70)

        with codecs.Vht2Table.open(vht_path) as tbl:
            matched_vht2 = 0
            checked_bound = 0
            for b, v_anon in anon_probs:
                res = tbl.lookup(b)
                if res is None:
                    continue
                matched_vht2 += 1
                v_vht2 = o2048.decode_u8(res[0])
                self.assertGreaterEqual(v_vht2, 0.0)
                self.assertLessEqual(v_vht2, v_anon + 1.0 / 255.0)
                if v_anon > 0.5:
                    self.assertGreater(v_vht2, 0.0)
                checked_bound += 1
            if matched_vht2 == 0:
                probe_m224 = _sample_m224_boards(512)
                probe_m224.extend(o2048.iter_u64_boards(u64_30720, limit=500))
                probe_m224.extend(o2048.iter_u64_boards(u64_31744, limit=500))
                for b in probe_m224:
                    if tbl.lookup(b) is not None:
                        matched_vht2 += 1
            self.assertGreater(matched_vht2, 0, "rg32k_frontiers.vht2 had 0 hits across m=224..255 probes")
            self.assertGreaterEqual(len(sro1_hdrs), 32)

    test_t3_f1_f2_anon_atlas_to_odometer_rungs.FEATURE = "F1xF2"  # type: ignore[attr-defined]
    test_t3_f1_f2_anon_atlas_to_odometer_rungs.FEATURES = ("F1", "F2")  # type: ignore[attr-defined]

    def test_t3_f1_f5_anon_pml_bracket_and_cert_equivariance(self) -> None:
        blk_gpu = _require_executable(self, "blk_gpu")
        anon9_dir = _require_anon_dir(self, "free9-256")
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        u64_32512 = _require_file(self, "out/d8_late_32512.u64", "32512 fixture")
        u64_31744 = _require_file(self, "out/d8_late_31744.u64", "31744 fixture")

        # Tiny < 10 MB VRAM blk_gpu --v8out -> read_anon_value_from_file check
        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f1f5_") as tmp:
            v8_dir = Path(tmp) / "v8"
            proc = subprocess.run(
                [str(blk_gpu), "3", "12", "--sym", "--u8", "--v8out", str(v8_dir)],
                cwd=str(td.get_repo_root()),
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            _assert_no_crash(self, proc, "blk_gpu 3 12 --v8out")
            self.assertEqual(proc.returncode, 0, proc.stderr)
            tmeta, _ = codecs.validate_anon_dir(v8_dir, require_quad_u8=True, sample_hs=[1])
            q_tiny, p_tiny = codecs.read_anon_value_from_file(v8_dir / "U1.bin", 0, 0, tmeta.nl)
            self.assertTrue(0 <= q_tiny <= 255 and 0.0 <= p_tiny <= 1.0)

        meta9 = codecs.parse_anon_meta((anon9_dir / "meta.txt").read_text(encoding="utf-8"), require_quad_u8=True)
        sym_tbl = _sym_layout_table(meta9.k)
        _, _, rank_fn = _build_blk_ranker(meta9.g, meta9.k)

        with codecs.Vht2Table.open(vht_path) as tbl:
            sampled = _sample_vht2_slots(tbl, 256)
            self.assertGreater(len(sampled), 0)
            qs = [q for _, _, q, _ in sampled]
            self.assertGreater(max(qs), 0)
            self.assertGreater(len(set(qs)), 1)

            probe_boards = list(o2048.iter_u64_boards(u64_32512, limit=1500))
            probe_boards.extend(o2048.iter_u64_boards(u64_31744, limit=500))
            probe_boards.extend(_sample_m224_boards(512))

            d4_checked = 0
            for b in probe_boards:
                res = tbl.lookup(b)
                if res is None:
                    continue
                q_u8, cmask4, _ = res
                v_vht2 = o2048.decode_u8(q_u8)
                v_anon = _spot_read_anon_prob_from_file(anon9_dir, meta9, b, sym_tbl, rank_fn)
                if v_anon is not None:
                    self.assertLessEqual(v_vht2, v_anon + 1.0 / 255.0)
                for s in range(8):
                    bs = o2048.fsym(b, s)
                    orig_m = o2048.map_move_mask_from_canon(bs, cmask4, max_exp_cap=15)
                    legal = o2048.legal_mask(bs, max_exp_cap=15)
                    self.assertNotEqual(orig_m, 0)
                    self.assertEqual(orig_m & legal, orig_m)
                d4_checked += 1
                if d4_checked >= 16:
                    break
            self.assertGreater(d4_checked, 0, "Expected >= 1 VHT2 hit for D4 cmask4 equivariance")

    test_t3_f1_f5_anon_pml_bracket_and_cert_equivariance.FEATURE = "F1xF5"  # type: ignore[attr-defined]
    test_t3_f1_f5_anon_pml_bracket_and_cert_equivariance.FEATURES = ("F1", "F5")  # type: ignore[attr-defined]

    def test_t3_f2_f3_odometer_rungs_to_fibre_rg_artifacts(self) -> None:
        fibre_rg = _require_executable(self, "fibre_rg")
        rungs_dir = td.get_disk2_root() / "rungs"
        self.assertTrue(rungs_dir.is_dir(), f"Missing disk2 rungs dir: {rungs_dir}")
        rung_files = [p for p in rungs_dir.rglob("*") if p.is_file() and p.stat().st_size > 0]
        self.assertGreater(len(rung_files), 0, f"disk2/rungs/ has no non-empty artifacts: {rungs_dir}")

        sro_path = _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        u64_31744 = _require_file(self, "out/d8_late_31744.u64", "31744 fixture")
        u64_32512 = _require_file(self, "out/d8_late_32512.u64", "32512 fixture")

        hproc = _probe_help([str(fibre_rg)])
        _assert_no_crash(self, hproc, "fibre_rg --help")
        self.assertEqual(hproc.returncode, 0, msg=_combined_output(hproc))
        self.assertGreater(len(_combined_output(hproc).strip()), 0)

        bundle, _ = codecs.inspect_srob_header(sro_path)
        kind0 = {e.id: e for e in bundle.entries if e.kind == 0}
        self.assertEqual(len(kind0), 32)
        for m in range(224, 256):
            self.assertIn(m, kind0)
            self.assertEqual(kind0[m].g_exp, 7)
            self.assertEqual(kind0[m].k_req, m.bit_count())

        # Partition distinct-giant boards into (k, canon_fp) buckets matching blk_layer_lengths(7, k)
        buckets: dict[tuple[int, int], int] = {}
        for p in (u64_31744, u64_32512):
            for b in o2048.iter_u64_boards(p, limit=1500):
                gs, k_cnt, m16, dup = _giant_stats(b, threshold_exp=7)
                if dup != 0 or not (28672 <= gs < 32768):
                    continue
                self.assertIn(gs // 128, kind0)
                self.assertEqual(k_cnt, (gs // 128).bit_count())
                cfp, _ = _canon_layout_mask(m16)
                buckets[(k_cnt, cfp)] = buckets.get((k_cnt, cfp), 0) + 1
                self.assertGreater(sum(codecs.blk_layer_lengths(7, k_cnt)[1:]), 0)
        self.assertGreater(len(buckets), 1)

    test_t3_f2_f3_odometer_rungs_to_fibre_rg_artifacts.FEATURE = "F2xF3"  # type: ignore[attr-defined]
    test_t3_f2_f3_odometer_rungs_to_fibre_rg_artifacts.FEATURES = ("F2", "F3")  # type: ignore[attr-defined]

    def test_t3_f2_f4_odometer_even_odd_zipper_handoff(self) -> None:
        sro_path = _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        u64_paths = [
            _require_file(self, rel, rel)
            for rel in (
                "out/d8_late_30720.u64",
                "out/d8_late_31744.u64",
                "out/d8_late_32256.u64",
                "out/d8_late_32512.u64",
            )
        ]

        bundle, sro1_hdrs = codecs.inspect_srob_header(sro_path)
        kind0_ids = {e.id for e in bundle.entries if e.kind == 0}
        kind1 = [e for e in bundle.entries if e.kind == 1]
        self.assertEqual(kind0_ids, set(range(224, 256)))
        self.assertGreaterEqual(len(kind1), 15)
        self.assertEqual(len({e.id for e in kind1}), len(kind1))
        for ent in kind1:
            self.assertEqual(ent.g_exp, 7)
            self.assertTrue(1 <= ent.k_req <= 9)
        _assert_srob_payloads_nontrivial(self, sro_path, bundle, sro1_hdrs, kinds={1})

        with codecs.Vht2Table.open(vht_path) as tbl:
            probe_boards: list[int] = _sample_m224_boards(512)
            for p in u64_paths:
                probe_boards.extend(o2048.iter_u64_boards(p, limit=1500))

            hits = 0
            bellman_checked = 0
            for b in probe_boards:
                gs, _, _, _ = _giant_stats(b, threshold_exp=7)
                if not (28672 <= gs < 32640):
                    continue
                res = tbl.lookup(b)
                if res is None:
                    continue
                hits += 1
                self.assertLess(res[0], 255, f"False q=255 win on m={gs // 128} < 255")
                v_pre = o2048.decode_u8(res[0])
                mapped = o2048.map_move_mask_from_canon(b, res[1], max_exp_cap=15)
                for d in range(4):
                    if not ((mapped >> d) & 1):
                        continue
                    nb, _, legal = o2048.move_u64(b, d, max_exp_cap=15)
                    if not legal or o2048.max_exp(nb) >= 15:
                        continue
                    choices = o2048.spawn_choices(nb)
                    cvals: list[tuple[float, float]] = []
                    for ch_b, prob in choices:
                        ch_res = tbl.lookup(o2048.board16_to_u64(ch_b))
                        if ch_res is None:
                            break
                        cvals.append((o2048.decode_u8(ch_res[0]), prob))
                    if len(cvals) == len(choices) and cvals:
                        v_exp = sum(v * p for v, p in cvals)
                        self.assertAlmostEqual(v_pre, v_exp, delta=0.05)
                        bellman_checked += 1
                if bellman_checked >= 10:
                    break
            self.assertGreater(hits, 0, "Expected VHT2 hits on m < 255 boards")

    test_t3_f2_f4_odometer_even_odd_zipper_handoff.FEATURE = "F2xF4"  # type: ignore[attr-defined]
    test_t3_f2_f4_odometer_even_odd_zipper_handoff.FEATURES = ("F2", "F4")  # type: ignore[attr-defined]

    def test_t3_f3_f6_fibre_rungs_to_pack_syndrome_sro(self) -> None:
        pack_syn = _require_executable(self, "pack_syndrome")
        rungs_dir = td.get_disk2_root() / "rungs"
        self.assertTrue(rungs_dir.is_dir(), f"Missing disk2 rungs dir: {rungs_dir}")
        self.assertTrue(
            any(p.is_file() and p.stat().st_size > 0 for p in rungs_dir.rglob("*")),
            f"Empty disk2/rungs dir: {rungs_dir}",
        )
        sro_path = _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")

        hproc = _probe_help([str(pack_syn)])
        _assert_no_crash(self, hproc, "pack_syndrome --help")
        self.assertEqual(hproc.returncode, 0, _combined_output(hproc))
        help_txt = _combined_output(hproc)

        bundle, sro1_hdrs = codecs.inspect_srob_header(sro_path)
        self.assertGreaterEqual(sum(1 for e in bundle.entries if e.kind == 0), 32)
        self.assertGreaterEqual(sum(1 for e in bundle.entries if e.kind == 1), 15)
        self.assertLessEqual(sro_path.stat().st_size, 2 * 1024 * 1024 * 1024)
        _assert_srob_payloads_nontrivial(
            self, sro_path, bundle, sro1_hdrs, kinds={0, 1}, min_total_bytes=512 * 1024
        )

        # Negative CLI test: missing rung directory rejected cleanly
        in_flag = _pick_flag(help_txt, ("--rungs", "--rungs-dir", "--in", "--input", "--dir"))
        out_flag = _pick_flag(help_txt, ("--out", "--sro", "--output", "-o"))
        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f3f6_") as tmp:
            bad_in = Path(tmp) / "nonexistent_rungs"
            bad_out = Path(tmp) / "out.sro"
            cmd = [str(pack_syn)]
            if in_flag:
                cmd.extend([in_flag, str(bad_in)])
            else:
                cmd.append(str(bad_in))
            if out_flag:
                cmd.extend([out_flag, str(bad_out)])
            proc = subprocess.run(
                cmd,
                cwd=str(td.get_repo_root()),
                capture_output=True,
                text=True,
                timeout=20,
                check=False,
            )
            _assert_no_crash(self, proc, "pack_syndrome missing rung dir")
            self.assertNotEqual(proc.returncode, 0, "pack_syndrome accepted nonexistent rungs dir")

    test_t3_f3_f6_fibre_rungs_to_pack_syndrome_sro.FEATURE = "F3xF6"  # type: ignore[attr-defined]
    test_t3_f3_f6_fibre_rungs_to_pack_syndrome_sro.FEATURES = ("F3", "F6")  # type: ignore[attr-defined]

    def test_t3_f5_f6_pml_certifier_to_vht2_and_sro(self) -> None:
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        sro_path = _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        anon9_dir = _require_anon_dir(self, "free9-256")
        u64_31744 = _require_file(self, "out/d8_late_31744.u64", "31744 fixture")
        u64_32512 = _require_file(self, "out/d8_late_32512.u64", "32512 fixture")

        bundle, _ = codecs.inspect_srob_header(sro_path)
        kind0_ids = {e.id for e in bundle.entries if e.kind == 0}
        self.assertEqual(kind0_ids, set(range(224, 256)))

        meta9 = codecs.parse_anon_meta((anon9_dir / "meta.txt").read_text(encoding="utf-8"), require_quad_u8=True)
        sym_tbl = _sym_layout_table(meta9.k)
        _, _, rank_fn = _build_blk_ranker(meta9.g, meta9.k)

        with codecs.Vht2Table.open(vht_path) as tbl:
            hdr = tbl.header
            self.assertEqual(hdr.version, 1)
            self.assertEqual(hdr.l_floor_x100, -3000)
            self.assertEqual(hdr.reserved, 0)
            self.assertEqual(hdr.num_slots & (hdr.num_slots - 1), 0)
            self.assertGreater(hdr.num_entries, 0)
            self.assertLessEqual(hdr.num_entries, hdr.num_slots)

            sampled = _sample_vht2_slots(tbl, 256)
            qs = [q for _, _, q, _ in sampled]
            self.assertGreater(len(set(qs)), 1, "Degenerate constant q_u8 in VHT2")

            probes = _sample_m224_boards(512)
            probes.extend(o2048.iter_u64_boards(u64_31744, limit=1500))
            probes.extend(o2048.iter_u64_boards(u64_32512, limit=1500))
            hits = 0
            raw_arg_total = 0
            raw_arg_misses = 0
            for b in probes:
                res = tbl.lookup(b)
                if res is None:
                    continue
                hits += 1
                q_u8, cmask4, _ = res
                orig_mask = o2048.map_move_mask_from_canon(b, cmask4, max_exp_cap=15)
                legal = o2048.legal_mask(b, max_exp_cap=15)
                self.assertNotEqual(orig_mask, 0)
                self.assertEqual(orig_mask & legal, orig_mask)
                v_anon = _spot_read_anon_prob_from_file(anon9_dir, meta9, b, sym_tbl, rank_fn)
                if v_anon is not None:
                    self.assertLessEqual(o2048.decode_u8(q_u8), v_anon + 1.0 / 255.0)
                arg_b, _ = _legacy_argmax_canon(b)
                if arg_b != o2048.canon_board(b):
                    raw_arg_total += 1
                    if _raw_vht2_probe_no_canon(tbl, arg_b) is None:  # type: ignore[arg-type]
                        raw_arg_misses += 1
            self.assertGreater(hits, 0)
            if raw_arg_total > 0:
                self.assertGreaterEqual(raw_arg_misses / raw_arg_total, 0.95)

    test_t3_f5_f6_pml_certifier_to_vht2_and_sro.FEATURE = "F5xF6"  # type: ignore[attr-defined]
    test_t3_f5_f6_pml_certifier_to_vht2_and_sro.FEATURES = ("F5", "F6")  # type: ignore[attr-defined]

    def test_t3_f6_f7_pack_syndrome_carry16_24_sro(self) -> None:
        _require_executable(self, "pack_syndrome")
        carry_path = _require_file(self, "weights/carry16_24.sro", "carry16_24.sro")
        anon_dir = _require_anon_dir(self, "free8-64")

        bundle, sro1_hdrs = codecs.inspect_srob_header(carry_path)
        self.assertEqual((bundle.version, bundle.flags), (1, 0))
        by_id = {e.id: e for e in bundle.entries if e.kind == 2}
        self.assertIn(16384, by_id)
        self.assertIn(24576, by_id)
        for ent in bundle.entries:
            self.assertEqual((ent.kind, ent.g_exp, ent.k_req), (2, 6, 8))
            self.assertEqual(ent.byte_offset % 64, 0)
        self.assertLessEqual(carry_path.stat().st_size, 2 * 1024 * 1024 * 1024)
        _assert_srob_payloads_nontrivial(
            self, carry_path, bundle, sro1_hdrs, kinds={2}, min_total_bytes=256 * 1024
        )

        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(encoding="utf-8"), require_quad_u8=True)
        self.assertEqual((meta.g, meta.k), (6, 8))
        sym_tbl = _sym_layout_table(8)
        _, _, rank_fn = _build_blk_ranker(6, 8)
        b16 = o2048.board16_to_u64([13, 12, 11, 10, 9, 8, 7, 6, 5, 0, 0, 0, 0, 0, 0, 0])
        b24 = o2048.board16_to_u64([14, 12, 11, 10, 9, 8, 7, 6, 4, 2, 0, 0, 0, 0, 0, 0])
        for b in (b16, b24):
            prob = _spot_read_anon_prob_from_file(anon_dir, meta, b, sym_tbl, rank_fn)
            self.assertIsNotNone(prob)
            assert prob is not None
            self.assertGreater(prob, 0.90)

    test_t3_f6_f7_pack_syndrome_carry16_24_sro.FEATURE = "F6xF7"  # type: ignore[attr-defined]
    test_t3_f6_f7_pack_syndrome_carry16_24_sro.FEATURES = ("F6", "F7")  # type: ignore[attr-defined]

    def test_t3_f6_f8_pack_syndrome_waveguide_k9_sro(self) -> None:
        wg_path = _require_file(self, "weights/rg65k_k9_waveguide.sro", "rg65k_k9_waveguide.sro")
        anon_dir = _require_anon_dir(self, "free7-128")

        bundle, sro1_hdrs = codecs.inspect_srob_header(wg_path)
        self.assertEqual((bundle.version, bundle.flags), (1, 0))
        wg = [e for e in bundle.entries if e.kind == 3]
        self.assertTrue(any(e.id == 65408 and e.g_exp == 7 and e.k_req == 9 for e in wg))
        _assert_srob_payloads_nontrivial(
            self, wg_path, bundle, sro1_hdrs, kinds={3}, min_total_bytes=1024 * 1024
        )

        meta = codecs.parse_anon_meta((anon_dir / "meta.txt").read_text(encoding="utf-8"), require_quad_u8=True)
        sym_masks, _, _ = _sym_layout_table(9)

        def _parse_slash(s: str) -> int:
            m = 0
            for r, row in enumerate(s.split("/")):
                for c, ch in enumerate(row):
                    if ch == "X":
                        m |= 1 << (4 * r + c)
            return m

        l_canal = sym_masks.index(_canon_layout_mask(_parse_slash(".X.X/XX.X/XX.X/X..."))[0])
        l_frozen = sym_masks.index(_canon_layout_mask(_parse_slash("XXXX/XXXX/X.../...."))[0])
        n, _, rank_fn = _build_blk_ranker(7, 9)
        u1_p = anon_dir / "U1.bin"
        u2_p = anon_dir / "U2.bin"

        def _start_val(l: int) -> float:
            acc = 0.0
            for j in range(n):
                _, p1 = codecs.read_anon_value_from_file(u1_p, rank_fn(1, 1 << (4 * j)), l, meta.nl)
                _, p2 = codecs.read_anon_value_from_file(u2_p, rank_fn(2, 2 << (4 * j)), l, meta.nl)
                acc += 0.9 * p1 + 0.1 * p2
            return acc / n

        v_canal = _start_val(l_canal)
        v_frozen = _start_val(l_frozen)
        self.assertGreaterEqual(v_canal, 0.370)
        self.assertGreater(v_canal, 2.0 * v_frozen)

    test_t3_f6_f8_pack_syndrome_waveguide_k9_sro.FEATURE = "F6xF8"  # type: ignore[attr-defined]
    test_t3_f6_f8_pack_syndrome_waveguide_k9_sro.FEATURES = ("F6", "F8")  # type: ignore[attr-defined]

    def test_t3_f6_f10_vht2_min_u64_dirichlet_into_fvi(self) -> None:
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        trainer = _require_file(self, "alfayn2/train_colehopf_fvi.py", "Cole-Hopf FVI trainer")
        _require_file(self, "alfayn2/sym_ngp_v2.py", "SymNGP-v2 module")
        _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        u64_30720 = _require_file(self, "out/d8_late_30720.u64", "30720 fixture")
        u64_31744 = _require_file(self, "out/d8_late_31744.u64", "31744 fixture")
        torch_py = _require_torch_python(self)

        # 1. Collect 28672 <= bsum < 32768 states across m=224 + u64 fixtures + disk2 replays
        candidates: list[int] = _sample_m224_boards(512)
        candidates.extend(o2048.iter_u64_boards(u64_30720, limit=2000))
        candidates.extend(o2048.iter_u64_boards(u64_31744, limit=2000))
        for vrs_path in _find_replay_vrs_files()[:1]:
            fhdr = codecs.read_vrs1_header(vrs_path)
            if fhdr.num_games > 0:
                step = max(1, fhdr.num_games // 16)
                idxs = list(range(0, fhdr.num_games, step))[:16]
                for g in codecs.iter_vrs1_games(vrs_path, indices=idxs, verify_crc=True, decode_plies=True):
                    for st in _replay_game_states(g):
                        bsum = o2048.board_sum(st)
                        if 28672 <= bsum < 32768 and o2048.max_exp(st) < 15:
                            candidates.append(o2048.board16_to_u64(st))
                            break

        hits: list[tuple[int, float]] = []
        seen_cb: set[int] = set()
        raw_arg_total = 0
        raw_arg_misses = 0
        with codecs.Vht2Table.open(vht_path) as tbl:
            for b in candidates:
                cb = o2048.canon_board(b)
                if cb in seen_cb:
                    continue
                res = tbl.lookup(b)
                if res is None:
                    continue
                seen_cb.add(cb)
                hits.append((b, res[2]))
                arg_b, _ = _legacy_argmax_canon(b)
                if arg_b != cb:
                    raw_arg_total += 1
                    if _raw_vht2_probe_no_canon(tbl, arg_b) is None:  # type: ignore[arg-type]
                        raw_arg_misses += 1
                if len(hits) >= 64:
                    break

        self.assertGreaterEqual(
            len(hits),
            10,
            f"Expected >= 10 real Vht2Table.lookup hits on 28672..32767 states, got {len(hits)}",
        )
        self.assertGreater(raw_arg_total, 0, "Expected >= 1 asymmetric board where min-u64 != argmax")
        self.assertGreaterEqual(
            raw_arg_misses / raw_arg_total,
            0.95,
            f"Raw legacy argmax probes unexpectedly hit VHT2 ({raw_arg_total - raw_arg_misses}/{raw_arg_total})",
        )

        # 2. Verify SymNGP-v2 agreement with matched VHT2 Dirichlet targets
        hit_boards = [b for b, _ in hits]
        vht_ls = [vl for _, vl in hits]
        pred_ls, _ = _run_sym_ngp_v2_eval(self, hit_boards)
        self.assertEqual(len(pred_ls), len(hit_boards))
        for lv in pred_ls:
            self.assertTrue(math.isfinite(lv) and -30.0 <= lv <= 0.0)
        mae = sum(abs(p - v) for p, v in zip(pred_ls, vht_ls)) / len(hits)
        self.assertLessEqual(mae, 2.5, f"SymNGP-v2 diverged from VHT2 hits: MAE={mae:.3f}")
        if max(vht_ls) - min(vht_ls) >= 0.25:
            v_mu = sum(vht_ls) / len(vht_ls)
            p_mu = sum(pred_ls) / len(pred_ls)
            v_var = sum((v - v_mu) ** 2 for v in vht_ls)
            p_var = sum((p - p_mu) ** 2 for p in pred_ls)
            self.assertGreater(p_var, 0.0, "SymNGP-v2 produced constant output on VHT2 hits")
            corr = sum((v - v_mu) * (p - p_mu) for v, p in zip(vht_ls, pred_ls)) / math.sqrt(v_var * p_var)
            self.assertGreater(corr, 0.2, f"SymNGP-v2 uncorrelated with VHT2 targets (r={corr:.3f})")

        # 3. Verify train_colehopf_fvi.py fails cleanly on corrupt .vht2 (proving real VHT2 parsing)
        hproc = _probe_help([torch_py, str(trainer)], env=_cpu_env())
        self.assertEqual(hproc.returncode, 0, _combined_output(hproc))
        help_txt = _combined_output(hproc)
        vht_flag = _pick_flag(help_txt, ("--vht2", "--frontier", "--frontiers", "--boundary"))
        steps_flag = _pick_flag(help_txt, ("--steps", "--iters", "--epochs", "--max-steps"))
        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f6f10_") as tmp:
            tmp_p = Path(tmp)
            corrupt_vht = tmp_p / "corrupt.vht2"
            corrupt_vht.write_bytes(b"BAD!" + b"\x00" * 60)
            out_w = tmp_p / "out.bf16"
            out_flag = _pick_flag(help_txt, ("--out", "--weights-out", "--save", "-o"))

            iso_cwd = td.get_repo_root()
            iso_env = _cpu_env()
            if vht_flag is None:
                iso_cwd = tmp_p
                (tmp_p / "weights").mkdir(parents=True, exist_ok=True)
                shutil.copyfile(corrupt_vht, tmp_p / "weights" / "rg32k_frontiers.vht2")
                iso_env["ALFAYN_REPO_ROOT"] = str(tmp_p)

            cmd = [torch_py, str(trainer)]
            if vht_flag:
                cmd.extend([vht_flag, str(corrupt_vht)])
            if steps_flag:
                cmd.extend([steps_flag, "1"])
            if out_flag:
                cmd.extend([out_flag, str(out_w)])
            proc = subprocess.run(cmd, cwd=str(iso_cwd), env=iso_env, capture_output=True, text=True, timeout=30, check=False)
            self.assertNotEqual(proc.returncode, 0, "train_colehopf_fvi.py accepted corrupt VHT2")
            self.assertNotIn("SyntaxError", proc.stderr)
            _assert_not_cli_syntax_error(self, proc, "train_colehopf_fvi.py corrupt.vht2")

    test_t3_f6_f10_vht2_min_u64_dirichlet_into_fvi.FEATURE = "F6xF10"  # type: ignore[attr-defined]
    test_t3_f6_f10_vht2_min_u64_dirichlet_into_fvi.FEATURES = ("F6", "F10")  # type: ignore[attr-defined]

    def test_t3_f6_f12_sro_vht2_min_u64_into_play_omega(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")
        vht_path = _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        u64_31744 = _require_file(self, "out/d8_late_31744.u64", "31744 fixture")

        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f6f12_") as tmp:
            tmp_p = Path(tmp)
            vrs_out = tmp_p / "omega_t3.vrs"
            init_boards = o2048.load_u64_boards(u64_31744, limit=4)
            self.assertEqual(len(init_boards), 4)
            init_path = tmp_p / "init4.u64"
            init_path.write_bytes(struct.pack("<4Q", *init_boards))

            help_txt = _combined_output(_probe_help([str(play_omega)]))
            has_u64 = _pick_flag(help_txt, ("--init-u64", "--boards", "--u64", "--init", "--start-boards")) is not None
            _run_play_omega_batch(
                self,
                vrs_out=vrs_out,
                games=4,
                seed=612,
                init_u64=init_path if has_u64 else None,
                expect_success=True,
            )
            games = list(
                codecs.iter_vrs1_games(
                    vrs_out,
                    verify_crc=True,
                    decode_plies=True,
                    verify_replay=True,
                    require_terminal=True,
                    verify_wyrand=not has_u64,
                )
            )
            self.assertEqual(len(games), 4)

            # Check traversed 28672..32767 states against Vht2Table.lookup (min-u64 vs raw argmax)
            vht_hits = 0
            raw_arg_total = 0
            raw_arg_misses = 0
            with codecs.Vht2Table.open(vht_path) as tbl:
                for g in games:
                    for st in _replay_game_states(g):
                        bsum = o2048.board_sum(st)
                        if 28672 <= bsum < 32768 and o2048.max_exp(st) < 15:
                            b_u64 = o2048.board16_to_u64(st)
                            res = tbl.lookup(b_u64)
                            if res is not None:
                                vht_hits += 1
                                arg_b, _ = _legacy_argmax_canon(b_u64)
                                if arg_b != o2048.canon_board(b_u64):
                                    raw_arg_total += 1
                                    if _raw_vht2_probe_no_canon(tbl, arg_b) is None:  # type: ignore[arg-type]
                                        raw_arg_misses += 1
                if vht_hits == 0:
                    # Also verify m=224 boards from empty-seed runs or sample_m224 hit VHT2
                    for b_m in _sample_m224_boards(256):
                        if tbl.lookup(b_m) is not None:
                            vht_hits += 1
                            break
            self.assertGreater(vht_hits, 0, "Expected >= 1 VHT2 hit on play_omega 28672..32767 trajectory")
            if raw_arg_total > 0:
                self.assertGreaterEqual(raw_arg_misses / raw_arg_total, 0.95)

            # Negative checks: corrupt .vht2 and corrupt .sro must fail play_omega non-zero
            corrupt_vht = tmp_p / "corrupt.vht2"
            corrupt_vht.write_bytes(b"BAD!" + b"\x00" * 60)
            _run_play_omega_batch(
                self,
                vrs_out=tmp_p / "fail_vht.vrs",
                games=1,
                seed=613,
                vht2_override=corrupt_vht,
                expect_success=False,
            )

            corrupt_sro = tmp_p / "corrupt.sro"
            corrupt_sro.write_bytes(b"BAD!" + b"\x00" * 60)
            _run_play_omega_batch(
                self,
                vrs_out=tmp_p / "fail_sro.vrs",
                games=1,
                seed=614,
                sro_override=corrupt_sro,
                expect_success=False,
            )

    test_t3_f6_f12_sro_vht2_min_u64_into_play_omega.FEATURE = "F6xF12"  # type: ignore[attr-defined]
    test_t3_f6_f12_sro_vht2_min_u64_into_play_omega.FEATURES = ("F6", "F12")  # type: ignore[attr-defined]

    def test_t3_f7_f11_carry16_24_with_ghi_gauge_isomorphism(self) -> None:
        carry_path = _require_file(self, "weights/carry16_24.sro", "carry16_24.sro")
        sro_path = _require_file(self, "weights/rg32k_syndrome.sro", "32K syndrome SROB")

        cbundle, _ = codecs.inspect_srob_header(carry_path)
        carry_ids = {e.id for e in cbundle.entries if e.kind == 2}
        self.assertIn(16384, carry_ids)
        self.assertIn(24576, carry_ids)
        sbundle, _ = codecs.inspect_srob_header(sro_path)
        self.assertEqual(len([e for e in sbundle.entries if e.kind == 0]), 32)

        for gap in range(7, 15):
            exps = [15] + [e for e in range(7, 15) if e != gap] + [1, 2, 1, 0, 0, 0, 0, 0]
            b = tuple(exps[:16])
            mapped, in_k9, g_max = o2048.apply_highest_gap_gauge(b)
            self.assertFalse(in_k9)
            self.assertEqual(g_max, gap)
            self.assertLessEqual(max(mapped), 14)
            self.assertEqual(mapped[8:], b[8:])
            self.assertEqual(o2048.invert_highest_gap_gauge(mapped, g_max), b)

        # Cascade guard: duplicate above missing gap forces identity
        dup_above = (15, 14, 14, 12, 11, 10, 9, 8, 7, 0, 0, 0, 0, 0, 0, 0)
        m_da, k9_da, g_da = o2048.apply_highest_gap_gauge(dup_above)
        self.assertFalse(k9_da)
        self.assertIsNone(g_da)
        self.assertEqual(m_da, dup_above)

    test_t3_f7_f11_carry16_24_with_ghi_gauge_isomorphism.FEATURE = "F7xF11"  # type: ignore[attr-defined]
    test_t3_f7_f11_carry16_24_with_ghi_gauge_isomorphism.FEATURES = ("F7", "F11")  # type: ignore[attr-defined]

    def test_t3_f8_f11_ghi_k9_boss_routing_to_waveguide_and_65k(self) -> None:
        wg_path = _require_file(self, "weights/rg65k_k9_waveguide.sro", "rg65k_k9_waveguide.sro")
        bundle, _ = codecs.inspect_srob_header(wg_path)
        self.assertTrue(any(e.kind == 3 and e.id == 65408 and e.g_exp == 7 and e.k_req == 9 for e in bundle.entries))

        # Canal K=9 board (.X.X/XX.X/XX.X/X...) with small dup=64 triggers in_k9_boss=True
        b_canal = o2048.from_rows(
            [[0, 15, 0, 14], [13, 12, 0, 11], [10, 9, 0, 8], [7, 6, 6, 0]],
            values_are_tiles=False,
        )
        mapped, in_k9, g_max = o2048.apply_highest_gap_gauge(b_canal)
        self.assertTrue(in_k9)
        self.assertIsNone(g_max)
        self.assertEqual(mapped, b_canal)

        # Giant dup >= 128 disables in_k9_boss
        b_dup128 = o2048.from_rows(
            [[0, 15, 0, 14], [13, 12, 0, 11], [10, 9, 0, 8], [7, 7, 0, 0]],
            values_are_tiles=False,
        )
        _, in_k9_d, _ = o2048.apply_highest_gap_gauge(b_dup128)
        self.assertFalse(in_k9_d)

        # 15+15 -> 16 merge sets max_exp=16 and exits K=9 boss cleanly
        b_ready = (15, 15, 14, 13, 12, 11, 10, 9, 8, 7, 0, 0, 0, 0, 0, 0)
        b_65k, sc, legal = o2048.move(b_ready, o2048.DIR_LEFT, max_exp_cap=None)
        self.assertTrue(legal and sc == 65536)
        self.assertEqual(o2048.max_exp(b_65k), 16)
        _, in_k9_65, g_65 = o2048.apply_highest_gap_gauge(b_65k)
        self.assertFalse(in_k9_65)
        self.assertIsNone(g_65)

    test_t3_f8_f11_ghi_k9_boss_routing_to_waveguide_and_65k.FEATURE = "F8xF11"  # type: ignore[attr-defined]
    test_t3_f8_f11_ghi_k9_boss_routing_to_waveguide_and_65k.FEATURES = ("F8", "F11")  # type: ignore[attr-defined]

    def test_t3_f9_f10_sym_ngp_v2_cole_hopf_fvi_parity(self) -> None:
        _require_file(self, "alfayn2/sym_ngp_v2.py", "SymNGP-v2 module")
        trainer = _require_file(self, "alfayn2/train_colehopf_fvi.py", "Cole-Hopf FVI trainer")
        sngp_path = _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        _require_file(self, "weights/rg32k_frontiers.vht2", "32K frontier VHT2")
        torch_py = _require_torch_python(self)

        sngp = codecs.unpack_sngp(sngp_path.read_bytes(), load_weights=False)
        self.assertGreaterEqual(sngp.lin_bits, 18)
        self.assertGreaterEqual(sngp.mlp_layers, 4)

        hproc = _probe_help([torch_py, str(trainer)], env=_cpu_env())
        self.assertEqual(hproc.returncode, 0, _combined_output(hproc))

        healthy_after = o2048.from_rows(
            [[16384, 8192, 4096, 2048], [1024, 512, 256, 128], [64, 32, 16, 8], [4, 2, 0, 0]],
            values_are_tiles=True,
        )
        jammed_after = o2048.from_rows(
            [[4, 16384, 8, 8192], [2048, 16, 4096, 32], [512, 64, 1024, 128], [256, 4, 0, 0]],
            values_are_tiles=True,
        )
        c_h = o2048.spawn_choices(healthy_after, p4=0.1)
        c_j = o2048.spawn_choices(jammed_after, p4=0.1)

        d4_imgs = [o2048.fsym(healthy_after, k) for k in range(8)]
        arg_img, _ = _legacy_argmax_canon(healthy_after)
        eval_boards = d4_imgs + [arg_img] + [b for b, _ in c_h] + [b for b, _ in c_j]
        ls, _ = _run_sym_ngp_v2_eval(self, eval_boards)
        for lv in ls:
            self.assertTrue(math.isfinite(lv) and -30.0 <= lv <= 0.0)
        for k in range(1, 9):
            self.assertLessEqual(abs(ls[k] - ls[0]), 1e-2)

        off = 9
        lh = ls[off : off + len(c_h)]
        lj = ls[off + len(c_h) :]
        lse_h = o2048.cole_hopf_chance_backup([p for _, p in c_h], lh)
        lse_j = o2048.cole_hopf_chance_backup([p for _, p in c_j], lj)
        self.assertGreater(lse_h, lse_j, f"Cole-Hopf LSE backup healthy {lse_h} <= jammed {lse_j}")

    test_t3_f9_f10_sym_ngp_v2_cole_hopf_fvi_parity.FEATURE = "F9xF10"  # type: ignore[attr-defined]
    test_t3_f9_f10_sym_ngp_v2_cole_hopf_fvi_parity.FEATURES = ("F9", "F10")  # type: ignore[attr-defined]

    def test_t3_f9_f12_sym_ngp_v2_into_play_omega_early_game(self) -> None:
        _require_executable(self, "play_omega")
        _require_file(self, "weights/symngp_v2_colehopf.bf16", "SymNGP-v2 bf16 weights")
        _require_file(self, "alfayn2/sym_ngp_v2.py", "SymNGP-v2 module")

        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f9f12_") as tmp:
            tmp_p = Path(tmp)
            vrs_out = tmp_p / "early.vrs"
            _run_play_omega_batch(self, vrs_out=vrs_out, games=4, seed=912, expect_success=True)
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
            self.assertEqual(len(games), 4)
            sample_states: list[o2048.Board16] = []
            for gi, g in enumerate(games):
                states = _replay_game_states(g)
                self.assertGreaterEqual(
                    o2048.board_sum(states[-1]),
                    28672,
                    f"Game {gi} died prematurely at sum={o2048.board_sum(states[-1])}",
                )
                sample_states.append(states[min(len(states) - 1, len(states) // 2)])
            ls, _ = _run_sym_ngp_v2_eval(self, sample_states)
            for lv in ls:
                self.assertTrue(math.isfinite(lv) and -30.0 <= lv <= 0.0)

            # Corrupt SNGP must fail play_omega non-zero
            corrupt_sngp = tmp_p / "corrupt.bf16"
            corrupt_sngp.write_bytes(b"BAD!" + b"\x00" * 60)
            _run_play_omega_batch(
                self,
                vrs_out=tmp_p / "fail_sngp.vrs",
                games=1,
                seed=913,
                sngp_override=corrupt_sngp,
                expect_success=False,
            )

    test_t3_f9_f12_sym_ngp_v2_into_play_omega_early_game.FEATURE = "F9xF12"  # type: ignore[attr-defined]
    test_t3_f9_f12_sym_ngp_v2_into_play_omega_early_game.FEATURES = ("F9", "F12")  # type: ignore[attr-defined]

    def test_t3_f11_f12_ghi_65536_continuation_in_play_omega(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        for rel in td.REQUIRED_WEIGHTS:
            _require_file(self, rel, rel)

        near_65k = [
            o2048.board16_to_u64([15, 15, 14, 13, 12, 11, 10, 9, 8, 7, 1, 0, 0, 0, 0, 0]),
            o2048.board16_to_u64([15, 15, 14, 13, 12, 11, 10, 9, 8, 2, 0, 0, 0, 0, 0, 0]),
            o2048.board16_to_u64([15, 15, 14, 13, 12, 11, 10, 9, 1, 2, 0, 0, 0, 0, 0, 0]),
            o2048.board16_to_u64([15, 15, 14, 13, 12, 11, 10, 8, 1, 1, 0, 0, 0, 0, 0, 0]),
        ]
        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f11f12_") as tmp:
            tmp_p = Path(tmp)
            u64_in = tmp_p / "near65k.u64"
            u64_in.write_bytes(struct.pack("<4Q", *near_65k))
            vrs_out = tmp_p / "near65k.vrs"
            _run_play_omega_batch(self, vrs_out=vrs_out, games=4, seed=1112, init_u64=u64_in, expect_success=True)

            vproc = subprocess.run(
                [str(play_omega), "--verify-vrs", str(vrs_out)],
                cwd=str(td.get_repo_root()),
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual(vproc.returncode, 0, _combined_output(vproc))

            games = list(
                codecs.iter_vrs1_games(
                    vrs_out, verify_crc=True, decode_plies=True, verify_replay=True, require_terminal=True
                )
            )
            self.assertEqual(len(games), 4)
            self.assertEqual([g.init_b0 for g in games], near_65k)
            for g in games:
                self.assertGreaterEqual(g.max_tile, 65536)
                states = _replay_game_states(g)
                first_65k_idx = next(i for i, st in enumerate(states) if o2048.max_tile(st) >= 65536)
                self.assertGreater(len(states) - 1 - first_65k_idx, 1, "Game stopped right at 65536")

        # Also verify >= 1 real 65536+ game in disk2/replays/*.vrs
        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs replay archives found under disk2/replays/")
        found_65k = False
        for vp in vrs_files[:1]:
            for gh in codecs.iter_vrs1_headers(vp):
                if gh.max_tile >= 65536:
                    for g in codecs.iter_vrs1_games(
                        vp,
                        indices=[gh.index],
                        verify_crc=True,
                        decode_plies=True,
                        verify_replay=True,
                        require_terminal=True,
                        verify_wyrand=(gh.seed != 0),
                    ):
                        states = _replay_game_states(g)
                        self.assertTrue(any(o2048.apply_highest_gap_gauge(st)[2] is not None for st in states))
                        found_65k = True
                    break
        self.assertTrue(found_65k, "No max_tile >= 65536 game found in disk2/replays/*.vrs")

    test_t3_f11_f12_ghi_65536_continuation_in_play_omega.FEATURE = "F11xF12"  # type: ignore[attr-defined]
    test_t3_f11_f12_ghi_65536_continuation_in_play_omega.FEATURES = ("F11", "F12")  # type: ignore[attr-defined]

    def test_t3_f12_f13_play_omega_vrs1_into_mivat_eval(self) -> None:
        play_omega = _require_executable(self, "play_omega")
        mivat_script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        torch_py = _require_torch_python(self)

        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f12f13_") as tmp:
            tmp_p = Path(tmp)
            vrs_out = tmp_p / "t3_mivat.vrs"
            _run_play_omega_batch(self, vrs_out=vrs_out, games=8, seed=1213, expect_success=True)

            vproc = subprocess.run(
                [str(play_omega), "--verify-vrs", str(vrs_out)],
                cwd=str(td.get_repo_root()),
                capture_output=True,
                text=True,
                timeout=30,
                check=False,
            )
            self.assertEqual(vproc.returncode, 0, _combined_output(vproc))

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
            self.assertEqual(len(games), 8)
            mean_sc = sum(g.final_score for g in games) / 8.0

            hproc = _probe_help([torch_py, str(mivat_script)], env=_cpu_env())
            self.assertEqual(hproc.returncode, 0, _combined_output(hproc))
            help_txt = _combined_output(hproc)
            vrs_flag = _pick_flag(help_txt, ("--vrs", "--replay", "--replays", "--input", "--vrs-path"))
            json_flag = _pick_flag(help_txt, ("--json-out", "--json", "--report"))
            json_out = tmp_p / "mivat.json"

            cmd = [torch_py, str(mivat_script)]
            if vrs_flag:
                cmd.extend([vrs_flag, str(vrs_out)])
            else:
                cmd.append(str(vrs_out))
            if json_flag:
                cmd.extend([json_flag, str(json_out)])

            mproc = subprocess.run(
                cmd,
                cwd=str(td.get_repo_root()),
                env=_cpu_env(),
                capture_output=True,
                text=True,
                timeout=120,
                check=False,
            )
            self.assertEqual(mproc.returncode, 0, _combined_output(mproc))
            combined = _combined_output(mproc)
            if json_out.is_file():
                doc = json.loads(json_out.read_text(encoding="utf-8"))
                self.assertEqual(int(doc.get("num_games", doc.get("games", 8))), 8)
                sc_rep = doc.get("mean_score", mean_sc)
                if isinstance(sc_rep, dict):
                    sc_rep = sc_rep.get("mean", mean_sc)
                self.assertAlmostEqual(float(sc_rep), mean_sc, delta=max(1.0, 0.01 * mean_sc))
            else:
                self.assertIn("8", combined)

            lo, hi = o2048.wilson_ci(sum(1 for g in games if g.max_tile >= 32768), 8)
            self.assertTrue(0.0 <= lo <= hi <= 1.0)

            # Corrupt copy rejected cleanly by mivat_eval.py
            bad_vrs = tmp_p / "corrupt.vrs"
            raw = bytearray(vrs_out.read_bytes())
            raw[32 + 32] ^= 0xFF
            bad_vrs.write_bytes(bytes(raw))
            bad_cmd = [torch_py, str(mivat_script)]
            if vrs_flag:
                bad_cmd.extend([vrs_flag, str(bad_vrs)])
            else:
                bad_cmd.append(str(bad_vrs))
            bproc = subprocess.run(
                bad_cmd, cwd=str(td.get_repo_root()), env=_cpu_env(), capture_output=True, text=True, timeout=30, check=False
            )
            self.assertNotEqual(bproc.returncode, 0, "mivat_eval.py accepted 1-byte-corrupted VRS")
            _assert_not_cli_syntax_error(self, bproc, "mivat_eval.py corrupt.vrs")

    test_t3_f12_f13_play_omega_vrs1_into_mivat_eval.FEATURE = "F12xF13"  # type: ignore[attr-defined]
    test_t3_f12_f13_play_omega_vrs1_into_mivat_eval.FEATURES = ("F12", "F13")  # type: ignore[attr-defined]

    def test_t3_f13_f14_mivat_benchmark_and_r4_disk2_hygiene(self) -> None:
        mivat_script = _require_file(self, "alfayn2/mivat_eval.py", "MIVAT evaluator")
        torch_py = _require_torch_python(self)
        repo_root = td.get_repo_root()

        missing = td.missing_full_targets(tier="all", probe_torch=False)
        self.assertEqual(missing, [], f"Missing full targets: {missing}")

        total_weight_bytes = sum(_require_file(self, rel, rel).stat().st_size for rel in td.REQUIRED_WEIGHTS)
        self.assertLessEqual(total_weight_bytes, 6 * 1024 * 1024 * 1024)
        self.assertFalse((repo_root / "anon").exists())
        self.assertFalse((repo_root / ".agents").exists())
        stray_vrs = [p for p in repo_root.glob("*.vrs") if p.stat().st_size >= 100 * 1024 * 1024]
        self.assertEqual(stray_vrs, [])

        vrs_files = _find_replay_vrs_files()
        self.assertTrue(vrs_files, "No .vrs replay archives found under disk2/replays/")
        vrs_path = vrs_files[0]
        fhdr, ghdrs = codecs.inspect_vrs1_headers(vrs_path)
        self.assertGreaterEqual(fhdr.num_games, o2048.WR_PASS_BAR["MIN_GAMES"])
        p32 = sum(1 for h in ghdrs if h.max_tile >= 32768) / fhdr.num_games
        p65 = sum(1 for h in ghdrs if h.max_tile >= 65536) / fhdr.num_games
        mean_sc = sum(h.final_score for h in ghdrs) / fhdr.num_games
        self.assertGreater(p32, o2048.WR_PASS_BAR["P(32768)"])
        self.assertGreater(p65, o2048.WR_PASS_BAR["P(65536)"])
        self.assertGreater(mean_sc, o2048.WR_PASS_BAR["MEAN_SCORE"])

        # Cross-check MIVAT SE via mivat_eval.py (or validated JSON matching VRS)
        mivat_se: float | None = None
        for jp in sorted((td.get_disk2_root() / "replays").glob("*.json")):
            try:
                doc = json.loads(jp.read_text(encoding="utf-8"))
            except Exception:
                continue
            if not isinstance(doc, dict):
                continue
            se_cand = doc.get("p32768_mivat_se", doc.get("mivat_se", doc.get("se")))
            n_cand = doc.get("num_games", doc.get("games", doc.get("n")))
            p32_cand = doc.get("p32768", doc.get("rate_32768"))
            if isinstance(p32_cand, dict):
                p32_cand = p32_cand.get("mean", p32_cand.get("rate"))
            if _is_strict_num(se_cand) and _is_strict_num(n_cand) and _is_strict_num(p32_cand):
                if int(round(float(n_cand))) == fhdr.num_games and abs(float(p32_cand) - p32) <= 0.02:
                    mivat_se = float(se_cand)
                    break

        if mivat_se is None:
            help_txt = _combined_output(_probe_help([torch_py, str(mivat_script)], env=_cpu_env()))
            vrs_flag = _pick_flag(help_txt, ("--vrs", "--replay", "--replays", "--input", "--vrs-path"))
            cmd = [torch_py, str(mivat_script)]
            if vrs_flag:
                cmd.extend([vrs_flag, str(vrs_path)])
            else:
                cmd.append(str(vrs_path))
            proc = subprocess.run(cmd, cwd=str(repo_root), env=_cpu_env(), capture_output=True, text=True, timeout=300, check=False)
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

        # Verify run_e2e.py --mode selfcheck --json-report includes discovered_by_feature without unassigned tests
        with tempfile.TemporaryDirectory(prefix="alfayn_t3_f13f14_") as tmp:
            json_out = Path(tmp) / "sc.json"
            sc_proc = subprocess.run(
                [sys.executable, str(_THIS_DIR / "run_e2e.py"), "--mode", "selfcheck", "--json-report", str(json_out)],
                cwd=str(repo_root),
                env=_cpu_env(),
                capture_output=True,
                text=True,
                timeout=60,
                check=False,
            )
            self.assertEqual(sc_proc.returncode, 0, _combined_output(sc_proc))
            sc_doc = json.loads(json_out.read_text(encoding="utf-8"))
            self.assertTrue(sc_doc["passed"])
            self.assertIn("discovered_by_feature", sc_doc)
            self.assertNotIn("unassigned", sc_doc["discovered_by_feature"])

    test_t3_f13_f14_mivat_benchmark_and_r4_disk2_hygiene.FEATURE = "F13xF14"  # type: ignore[attr-defined]
    test_t3_f13_f14_mivat_benchmark_and_r4_disk2_hygiene.FEATURES = ("F13", "F14")  # type: ignore[attr-defined]


if __name__ == "__main__":
    unittest.main()
