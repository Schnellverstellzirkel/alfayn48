"""Independent specification oracles for Alfayn-Omega E2E tests (Python 3.12 stdlib only).

Covers:
- Standard 4x4 2048 board physics (u64 nibbles AND extended 16-cell Board16 for e >= 16 / 65536+).
- D4 8-symmetry group fsym(b, k) matching Rust/CUDA (transpose, flip_h, flip_v) and min-u64 canonicalization.
- WyrandRng, SplitMix64, mix64 (shifts 30, 27, 31), and P(4) = 0.1 (6554/65536) spawn rules.
- Quadratic u8 companding (encode_u8 / decode_u8) and Cole-Hopf log-survival + LSE chance backup.
- Exact G_hi Highest-Gap Gauge Isomorphism and inverse.
- MIVAT zero-mean control variates, OLS beta fit, Wilson 95% CI, WR pass bar constants, max_layer_cap.
"""

from __future__ import annotations

import math
import struct
from pathlib import Path
from typing import Iterable, Sequence, Union

Board16 = tuple[int, ...]
BoardLike = Union[int, Sequence[int]]

DIR_LEFT = 0
DIR_RIGHT = 1
DIR_UP = 2
DIR_DOWN = 3
DIR_NAMES = ("LEFT", "RIGHT", "UP", "DOWN")

P4_NUMER = 6554
P4_DENOM = 65536
P4_DEFAULT = 0.1

L_FLOOR = -30.0
L_CEIL = 0.0

# World Record Pass Bar constants (ORIGINAL_REQUEST.md / PROJECT.md)
WR_PASS_BAR = {
    "P(32768)": 0.8767,
    "P(65536)": 0.0893,
    "MEAN_SCORE": 785398.0,
    "MIVAT_SE": 0.0006,
    "MIN_GAMES": 20000,
    "TARGET_GAMES": 25000,
}

WR_STRETCH_BAR = {
    "P(32768)": 0.885,
    "P(65536)": 0.125,
    "MEAN_SCORE": 890000.0,
}


def _is_strict_int(x: object) -> bool:
    return isinstance(x, int) and not isinstance(x, bool)


def _is_strict_real(x: object) -> bool:
    return isinstance(x, (int, float)) and not isinstance(x, bool)


def u64_to_board16(b: int) -> Board16:
    """Unpack a little-endian nibble u64 board into a 16-cell tuple of exponents."""
    if not _is_strict_int(b) or b < 0 or b >= (1 << 64):
        raise ValueError(f"u64 board out of range: {b!r}")
    return tuple((b >> (4 * i)) & 0xF for i in range(16))


def board16_to_u64(cells: Sequence[int]) -> int:
    """Pack a 16-cell sequence (exponents 0..15) into a little-endian nibble u64."""
    if isinstance(cells, (str, bytes, bytearray)) or not isinstance(cells, Sequence) or len(cells) != 16:
        raise ValueError(f"Expected 16-cell sequence, got {cells!r}")
    out = 0
    for i, e in enumerate(cells):
        if not _is_strict_int(e) or e < 0 or e > 15:
            raise ValueError(f"Cell {i} exponent {e!r} does not fit in u64 nibble (0..15)")
        out |= e << (4 * i)
    return out


def to_board16(b: BoardLike) -> Board16:
    """Normalize a u64 nibble integer or 16-int sequence to Board16."""
    if _is_strict_int(b):
        return u64_to_board16(b)  # type: ignore[arg-type]
    if isinstance(b, bool) or isinstance(b, (str, bytes, bytearray)) or not isinstance(b, Sequence) or len(b) != 16:
        raise ValueError(f"Expected u64 int or 16-cell sequence, got {b!r}")
    out = []
    for i, e in enumerate(b):
        if not _is_strict_int(e) or e < 0:
            raise ValueError(f"Cell {i} invalid exponent: {e!r}")
        out.append(e)
    return tuple(out)


def from_rows(rows: Sequence[Sequence[int]], values_are_tiles: bool = False) -> Board16:
    """Build a Board16 from a 4x4 nested sequence of exponents (or tile values if values_are_tiles=True)."""
    if len(rows) != 4 or any(len(r) != 4 for r in rows):
        raise ValueError("Expected 4x4 grid")
    cells: list[int] = []
    for r in rows:
        for v in r:
            if not _is_strict_int(v) or v < 0:
                raise ValueError(f"Invalid cell value: {v!r}")
            if values_are_tiles:
                if v == 0:
                    cells.append(0)
                else:
                    if v & (v - 1) != 0 or v < 2:
                        raise ValueError(f"Tile value {v} is not a power of 2 >= 2")
                    cells.append(v.bit_length() - 1)
            else:
                cells.append(v)
    return tuple(cells)


def format_board(b: BoardLike) -> str:
    """Render a 4x4 board as tile values."""
    cells = to_board16(b)
    lines = []
    for r in range(4):
        row_str = " ".join(
            f"{0 if cells[4 * r + c] == 0 else (1 << cells[4 * r + c]):>6d}"
            for c in range(4)
        )
        lines.append(row_str)
    return "\n".join(lines)


def _slide_line(line: Sequence[int], max_exp_cap: int | None) -> tuple[list[int], int]:
    """Slide a 4-cell line toward index 0, merging equal adjacent tiles once."""
    nz = [e for e in line if e != 0]
    out: list[int] = []
    score = 0
    i = 0
    n = len(nz)
    while i < n:
        e = nz[i]
        can_merge = (
            i + 1 < n
            and nz[i + 1] == e
            and (max_exp_cap is None or e < max_exp_cap)
        )
        if can_merge:
            ne = e + 1
            out.append(ne)
            score += 1 << ne
            i += 2
        else:
            out.append(e)
            i += 1
    while len(out) < 4:
        out.append(0)
    return out, score


def move(
    b: BoardLike,
    d: int,
    max_exp_cap: int | None = None,
) -> tuple[Board16, int, bool]:
    """Execute move d in {0:L, 1:R, 2:U, 3:D} on BoardLike.

    By default (max_exp_cap=None), supports e >= 16 (e.g., 15+15 -> 16 for 65536,
    16+16 -> 17 for 131072) per IC-7. Pass max_exp_cap=15 for legacy u64 behavior.
    Returns (next_board16, merge_score, is_legal).
    """
    if not _is_strict_int(d) or d not in (DIR_LEFT, DIR_RIGHT, DIR_UP, DIR_DOWN):
        raise ValueError(f"Invalid direction {d!r}; expected 0..3")
    if max_exp_cap is not None and (not _is_strict_int(max_exp_cap) or max_exp_cap < 1):
        raise ValueError(f"Invalid max_exp_cap {max_exp_cap!r}")
    cells = to_board16(b)
    out = [0] * 16
    total_score = 0

    for k in range(4):
        if d == DIR_LEFT:
            idxs = (4 * k, 4 * k + 1, 4 * k + 2, 4 * k + 3)
        elif d == DIR_RIGHT:
            idxs = (4 * k + 3, 4 * k + 2, 4 * k + 1, 4 * k)
        elif d == DIR_UP:
            idxs = (k, 4 + k, 8 + k, 12 + k)
        else:  # DIR_DOWN
            idxs = (12 + k, 8 + k, 4 + k, k)

        slid, sc = _slide_line([cells[idx] for idx in idxs], max_exp_cap)
        total_score += sc
        for pos, idx in enumerate(idxs):
            out[idx] = slid[pos]

    nb = tuple(out)
    is_legal = nb != cells
    if not is_legal:
        return cells, 0, False
    return nb, total_score, True


def move_u64(b: int, d: int, max_exp_cap: int | None = 15) -> tuple[int, int, bool]:
    """Execute move on a u64 nibble board and return (next_u64, merge_score, is_legal)."""
    nb, score, legal = move(b, d, max_exp_cap=max_exp_cap)
    return board16_to_u64(nb), score, legal


def legal_mask(b: BoardLike, max_exp_cap: int | None = None) -> int:
    """Return 4-bit mask where bit d (1 << d) is set iff direction d is legal."""
    cells = to_board16(b)
    mask = 0
    for d in range(4):
        if move(cells, d, max_exp_cap=max_exp_cap)[2]:
            mask |= 1 << d
    return mask


def is_terminal(b: BoardLike, max_exp_cap: int | None = None) -> bool:
    """Return True iff no legal moves exist."""
    return legal_mask(b, max_exp_cap=max_exp_cap) == 0


def empty_cells(b: BoardLike) -> tuple[int, ...]:
    """Return tuple of empty cell indices (0..15) in ascending order."""
    cells = to_board16(b)
    return tuple(i for i, e in enumerate(cells) if e == 0)


def count_empty(b: BoardLike) -> int:
    """Count empty cells on board."""
    cells = to_board16(b)
    return sum(1 for e in cells if e == 0)


def board_sum(b: BoardLike) -> int:
    """Compute sum of all tile values (2^e for e > 0)."""
    cells = to_board16(b)
    return sum((1 << e) for e in cells if e > 0)


def max_exp(b: BoardLike) -> int:
    """Return maximum tile exponent on board (0 if empty)."""
    return max(to_board16(b))


def max_tile(b: BoardLike) -> int:
    """Return maximum tile value (0 if empty, else 2^max_exp)."""
    me = max_exp(b)
    return 0 if me == 0 else (1 << me)


def can_make_65536(b: BoardLike) -> bool:
    """Check whether any move would merge two 32768 (e=15) tiles into 65536."""
    cells = to_board16(b)
    # Check rows
    for r in range(4):
        prev = 0
        for c in range(4):
            e = cells[4 * r + c]
            if e == 0:
                continue
            if e == 15 and prev == 15:
                return True
            prev = e
    # Check columns
    for c in range(4):
        prev = 0
        for r in range(4):
            e = cells[4 * r + c]
            if e == 0:
                continue
            if e == 15 and prev == 15:
                return True
            prev = e
    return False


# ---------------------------------------------------------------------------
# D4 8-Symmetry Group & Min-u64 Canonicalization
# ---------------------------------------------------------------------------

def _build_sym_maps() -> tuple[tuple[tuple[int, ...], ...], ...]:
    """Precompute destination-indexed permutations for k in 0..8 matching src/blkt.rs."""
    maps: list[tuple[int, ...]] = []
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
                # Source (r, c) maps to destination (r2, c2)
                perm[4 * r2 + c2] = 4 * r + c
        maps.append(tuple(perm))
    return tuple(maps)


_SYM_SRC_FOR_DST = _build_sym_maps()


def fsym(b: BoardLike, k: int) -> BoardLike:
    """Apply D4 symmetry k in 0..8 matching src/blkt.rs:fsym.

    Order: transpose if (k & 4), flip_h if (k & 1), flip_v if (k & 2).
    Preserves int (u64) -> int when input is u64; returns Board16 otherwise.
    """
    if not _is_strict_int(k) or k < 0 or k >= 8:
        raise ValueError(f"Symmetry index k must be in 0..7, got {k!r}")
    src_map = _SYM_SRC_FOR_DST[k]
    if _is_strict_int(b):
        cells = u64_to_board16(b)  # type: ignore[arg-type]
        out = 0
        for dst, src in enumerate(src_map):
            out |= cells[src] << (4 * dst)
        return out
    cells = to_board16(b)
    return tuple(cells[src] for src in src_map)


def syms(b: BoardLike) -> tuple[BoardLike, ...]:
    """Return all 8 D4 symmetric images (fsym(b, 0) .. fsym(b, 7))."""
    return tuple(fsym(b, k) for k in range(8))


def _board16_key(b: Board16) -> tuple[int, ...]:
    """Order-isomorphic comparison key matching unsigned 64-bit little-endian nibble order."""
    return tuple(reversed(b))


def canon_board_with_k(b: BoardLike) -> tuple[BoardLike, int]:
    """Return (canonical_board, k) minimizing u64 / MSB-first lex order over D4."""
    images = syms(b)
    if _is_strict_int(b):
        best_img = images[0]
        best_k = 0
        for k in range(1, 8):
            if images[k] < best_img:
                best_img = images[k]
                best_k = k
        return best_img, best_k

    best_img = images[0]
    best_key = _board16_key(best_img)  # type: ignore[arg-type]
    best_k = 0
    for k in range(1, 8):
        key = _board16_key(images[k])  # type: ignore[arg-type]
        if key < best_key:
            best_key = key
            best_img = images[k]
            best_k = k
    return best_img, best_k


def canon_board(b: BoardLike) -> BoardLike:
    """Return min_{k in 0..8} fsym(b, k) matching Rust/CUDA canonicalization."""
    return canon_board_with_k(b)[0]


def canon_move_mask(b: BoardLike, orig_mask: int, max_exp_cap: int | None = None) -> int:
    """Map a move mask from original board b onto canon_board(b) via afterstate matching."""
    if not _is_strict_int(orig_mask) or orig_mask < 0 or orig_mask > 15:
        raise ValueError(f"orig_mask must be int in 0..15, got {orig_mask!r}")
    cb, best_k = canon_board_with_k(b)
    cb16 = to_board16(cb)
    b16 = to_board16(b)
    orig_afterstates = set()
    for d in range(4):
        if (orig_mask >> d) & 1:
            nb, _, legal = move(b16, d, max_exp_cap=max_exp_cap)
            if legal:
                orig_afterstates.add(fsym(nb, best_k))

    cmask = 0
    for cd in range(4):
        cnb, _, legal = move(cb16, cd, max_exp_cap=max_exp_cap)
        if legal and cnb in orig_afterstates:
            cmask |= 1 << cd
    return cmask


def map_move_mask_from_canon(
    b: BoardLike, canon_mask: int, max_exp_cap: int | None = None
) -> int:
    """Map a move mask from canon_board(b) back onto original board b via afterstate matching."""
    if not _is_strict_int(canon_mask) or canon_mask < 0 or canon_mask > 15:
        raise ValueError(f"canon_mask must be int in 0..15, got {canon_mask!r}")
    cb, best_k = canon_board_with_k(b)
    cb16 = to_board16(cb)
    b16 = to_board16(b)
    canon_afterstates = set()
    for cd in range(4):
        if (canon_mask >> cd) & 1:
            cnb, _, legal = move(cb16, cd, max_exp_cap=max_exp_cap)
            if legal:
                canon_afterstates.add(cnb)

    omask = 0
    for d in range(4):
        nb, _, legal = move(b16, d, max_exp_cap=max_exp_cap)
        if legal and fsym(nb, best_k) in canon_afterstates:
            omask |= 1 << d
    return omask


# ---------------------------------------------------------------------------
# RNG (Wyrand + SplitMix64 + mix64) & Spawn Rules
# ---------------------------------------------------------------------------

_MASK64 = 0xFFFFFFFFFFFFFFFF


def mix64(z: int) -> int:
    """Standard SplitMix64 finalizer (shifts 30, 27, 31) matching Rust/CUDA."""
    if not _is_strict_int(z):
        raise ValueError(f"mix64 expects int, got {z!r}")
    z &= _MASK64
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & _MASK64
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & _MASK64
    return (z ^ (z >> 31)) & _MASK64


class SplitMix64:
    """64-bit SplitMix64 generator matching src/bin/play_hash.rs."""

    def __init__(self, seed: int) -> None:
        if not _is_strict_int(seed):
            raise ValueError(f"seed must be int, got {seed!r}")
        self.state = seed & _MASK64

    def next_u64(self) -> int:
        self.state = (self.state + 0x9E3779B97F4A7C15) & _MASK64
        return mix64(self.state)


class WyrandRng:
    """64-bit wyrand generator matching src/board.rs:Rng and kernels/board.cuh."""

    def __init__(self, seed: int) -> None:
        if not _is_strict_int(seed):
            raise ValueError(f"seed must be int, got {seed!r}")
        self.state = seed & _MASK64

    def next_u64(self) -> int:
        self.state = (self.state + 0xA0761D6478BD642F) & _MASK64
        t = self.state * (self.state ^ 0xE7037ED1A0B428DB)
        return ((t >> 64) ^ t) & _MASK64

    def below(self, n: int) -> int:
        if not _is_strict_int(n) or n <= 0:
            raise ValueError(f"n must be > 0 int, got {n!r}")
        return ((self.next_u64() >> 32) * n) >> 32

    def spawn(self, b: BoardLike) -> BoardLike:
        """Spawn a 2 (e=1) or 4 (e=2, P=6554/65536) onto a random empty cell."""
        empties = empty_cells(b)
        ne = len(empties)
        if ne == 0:
            return b
        r = self.next_u64()
        k = ((r >> 32) * ne) >> 32
        cell = empties[k]
        tile = 2 if (r & 0xFFFF) < P4_NUMER else 1
        if _is_strict_int(b):
            return b | (tile << (4 * cell))  # type: ignore[operator]
        cells = list(to_board16(b))
        cells[cell] = tile
        return tuple(cells)


def new_game_wyrand(seed: int) -> tuple[int, WyrandRng]:
    """Initialize a standard 2-tile starting u64 board using WyrandRng(seed)."""
    rng = WyrandRng(seed)
    b = rng.spawn(0)
    b = rng.spawn(b)
    assert isinstance(b, int)
    return b, rng


def spawn_choices(b: BoardLike, p4: float = P4_DEFAULT) -> list[tuple[Board16, float]]:
    """Return exact [(child_board16, probability)] distribution over all empty cells."""
    if not _is_strict_real(p4) or math.isnan(p4) or math.isinf(p4) or p4 < 0.0 or p4 > 1.0:
        raise ValueError(f"p4 must be in [0, 1], got {p4!r}")
    cells = to_board16(b)
    empties = [i for i, e in enumerate(cells) if e == 0]
    ne = len(empties)
    if ne == 0:
        return []
    p2_prob = (1.0 - p4) / ne
    p4_prob = p4 / ne
    out: list[tuple[Board16, float]] = []
    for idx in empties:
        c2 = list(cells)
        c2[idx] = 1
        out.append((tuple(c2), p2_prob))
        c4 = list(cells)
        c4[idx] = 2
        out.append((tuple(c4), p4_prob))
    return out


# ---------------------------------------------------------------------------
# Quadratic Companding & Cole-Hopf Log-Survival
# ---------------------------------------------------------------------------

def encode_u8(p: float) -> int:
    """Encode probability p in [0, 1] using IC-1 quadratic companding."""
    if not _is_strict_real(p) or math.isnan(p):
        raise ValueError(f"encode_u8 invalid input: {p!r}")
    if p <= 0.0:
        return 0
    if p >= 1.0:
        return 255
    q = int(round(255.0 * (1.0 - math.sqrt(1.0 - p))))
    return max(0, min(255, q))


def decode_u8(q: int) -> float:
    """Decode u8 companded value (0..255) to survival probability in [0.0, 1.0]."""
    if not _is_strict_int(q) or q < 0 or q > 255:
        raise ValueError(f"Companded u8 must be int in 0..255, got {q!r}")
    if q == 0:
        return 0.0
    if q == 255:
        return 1.0
    r = (255.0 - q) / 255.0
    return 1.0 - r * r


def q_u8_to_log_survival(q: int, l_floor: float = L_FLOOR) -> float:
    """Convert companded u8 value to Cole-Hopf log-survival l in [l_floor, 0.0]."""
    p = decode_u8(q)
    if q == 0:
        return float(l_floor)
    if p >= 1.0:
        return 0.0
    return max(float(l_floor), math.log(p))


def prob_to_log_survival(p: float, l_floor: float = L_FLOOR) -> float:
    """Convert survival probability p in [0, 1] to Cole-Hopf log-survival in [l_floor, 0.0]."""
    if not _is_strict_real(p) or math.isnan(p):
        raise ValueError(f"prob_to_log_survival invalid input: {p!r}")
    if p <= 0.0:
        return float(l_floor)
    if p >= 1.0:
        return 0.0
    return max(float(l_floor), math.log(p))


def cole_hopf_chance_backup(
    child_probs: Sequence[float],
    child_vals: Sequence[float],
    l_floor: float = L_FLOOR,
    dead_is_floor: bool = False,
) -> float:
    """Compute numerically stable Cole-Hopf log-sum-exp chance backup.

    Handles dead children (-inf, or <= l_floor when dead_is_floor=True) cleanly
    by treating their probability mass as 0 without producing -inf or NaN.
    """
    if len(child_probs) != len(child_vals) or len(child_probs) == 0:
        raise ValueError("child_probs and child_vals must be non-empty and equal length")

    prob_sum = 0.0
    live: list[tuple[float, float]] = []
    for p, v in zip(child_probs, child_vals):
        if not _is_strict_real(p) or math.isnan(p) or math.isinf(p) or p < 0.0:
            raise ValueError(f"Invalid child probability: {p!r}")
        if not _is_strict_real(v) or math.isnan(v):
            raise ValueError(f"Invalid child log-survival value: {v!r}")
        prob_sum += p
        if p == 0.0 or v == float("-inf"):
            continue
        if dead_is_floor and v <= l_floor:
            continue
        live.append((p, v))

    if abs(prob_sum - 1.0) > 1e-5:
        raise ValueError(f"child_probs must sum to 1.0, got {prob_sum}")

    if not live:
        return float(l_floor)

    m = max(v for _, v in live)
    if m == float("inf"):
        return 0.0
    acc = sum(p * math.exp(v - m) for p, v in live)
    if acc <= 0.0:
        return float(l_floor)
    res = m + math.log(acc)
    return max(float(l_floor), min(0.0, res))


# ---------------------------------------------------------------------------
# Exact Highest-Gap Gauge Isomorphism G_hi (PLAN.md § Pillar IV / IC-7)
# ---------------------------------------------------------------------------

def apply_highest_gap_gauge(
    b: BoardLike,
) -> tuple[BoardLike, bool, int | None]:
    """Apply exact Highest-Gap Gauge Isomorphism G_hi.

    Returns (mapped_board, in_k9_boss, applied_g_max):
    - Checks count[15] == 1 and max_e == 15 (explicitly handles e >= 16 without 4-bit truncation).
    - Scans g from 14 down to 7 for the highest missing exponent g_max.
    - If no gap exists in 7..14: sets in_k9_boss = ((dup_mask & 0xFF80) == 0) and returns (b, in_k9_boss, None).
    - Enforces cascade guard (dup_mask >> (g_max + 1)) == 0: if violated, returns (b, False, None).
    - Otherwise shifts every cell e > g_max down by 1 and returns (mapped, False, g_max).
    """
    is_int = _is_strict_int(b)
    cells = to_board16(b)

    cnt_ge1 = 0
    dup_mask = 0
    cnt_15 = 0
    mx = 0
    for e in cells:
        if e > mx:
            mx = e
        if e == 15:
            cnt_15 += 1
        if (cnt_ge1 >> e) & 1:
            dup_mask |= 1 << e
        cnt_ge1 |= 1 << e

    # Explicit e >= 16 and missing/duplicate 32768 handling
    if mx != 15 or cnt_15 != 1:
        return b, False, None

    g_max: int | None = None
    for g in range(14, 6, -1):
        if not ((cnt_ge1 >> g) & 1):
            g_max = g
            break

    if g_max is None:
        in_k9_boss = (dup_mask & 0xFF80) == 0
        return b, in_k9_boss, None

    if (dup_mask >> (g_max + 1)) != 0:
        return b, False, None

    mapped_cells = tuple((e - 1 if e > g_max else e) for e in cells)
    if is_int:
        return board16_to_u64(mapped_cells), False, g_max
    return mapped_cells, False, g_max


def invert_highest_gap_gauge(
    mapped_b: BoardLike,
    g_max: int | None,
) -> BoardLike:
    """Invert apply_highest_gap_gauge using the recorded shift gap g_max."""
    is_int = _is_strict_int(mapped_b)
    cells = to_board16(mapped_b)
    if g_max is None:
        return mapped_b
    if not _is_strict_int(g_max) or g_max < 7 or g_max > 14:
        raise ValueError(f"g_max must be in 7..14 or None, got {g_max!r}")

    orig_cells = tuple((e + 1 if e >= g_max else e) for e in cells)
    if is_int and max(orig_cells) <= 15:
        return board16_to_u64(orig_cells)
    return orig_cells


# ---------------------------------------------------------------------------
# MIVAT Control Variate Math, Wilson 95% CI, Search & File Helpers
# ---------------------------------------------------------------------------

def mivat_delta_luck(
    v_realized: float,
    child_probs: Sequence[float],
    child_vals: Sequence[float],
) -> float:
    """Compute per-ply zero-mean control variate Delta_luck = V(s_t) - sum_k p_k V(s_{t,k})."""
    if not _is_strict_real(v_realized) or math.isnan(v_realized) or math.isinf(v_realized):
        raise ValueError(f"v_realized must be finite real number, got {v_realized!r}")
    if len(child_probs) != len(child_vals) or len(child_probs) == 0:
        raise ValueError("child_probs and child_vals must be non-empty and equal length")
    prob_sum = 0.0
    expected = 0.0
    for p, v in zip(child_probs, child_vals):
        if not _is_strict_real(p) or math.isnan(p) or math.isinf(p) or p < 0.0:
            raise ValueError(f"Invalid child probability: {p!r}")
        if not _is_strict_real(v) or math.isnan(v) or math.isinf(v):
            raise ValueError(f"Child value must be finite real number, got {v!r}")
        prob_sum += p
        expected += p * v
    if abs(prob_sum - 1.0) > 1e-5:
        raise ValueError(f"child_probs must sum to 1.0, got {prob_sum}")
    return float(v_realized - expected)


def fit_mivat_beta(outcomes: Sequence[float], luck_sums: Sequence[float]) -> float:
    """Fit scalar OLS control-variate coefficient beta = Cov(Y, L) / Var(L)."""
    n = len(outcomes)
    if n != len(luck_sums) or n < 2:
        raise ValueError("outcomes and luck_sums must have equal length >= 2")
    mean_y = sum(outcomes) / n
    mean_l = sum(luck_sums) / n
    cov = sum((y - mean_y) * (l - mean_l) for y, l in zip(outcomes, luck_sums))
    var_l = sum((l - mean_l) ** 2 for l in luck_sums)
    if var_l == 0.0:
        return 0.0
    return cov / var_l


def mivat_estimate(
    outcomes: Sequence[float],
    luck_sums: Sequence[float],
    beta: float = 1.0,
) -> dict[str, float]:
    """Compute MIVAT mean, sample std, and standard error for Z_g = Y_g - beta * L_g."""
    n = len(outcomes)
    if n == 0 or n != len(luck_sums):
        raise ValueError("outcomes and luck_sums must be non-empty and equal length")

    adjusted = [y - beta * l for y, l in zip(outcomes, luck_sums)]
    mean = sum(adjusted) / n
    raw_mean = sum(outcomes) / n
    luck_mean = sum(luck_sums) / n

    if n >= 2:
        var = sum((z - mean) ** 2 for z in adjusted) / (n - 1)
        std = math.sqrt(max(0.0, var))
        se = std / math.sqrt(n)
        raw_var = sum((y - raw_mean) ** 2 for y in outcomes) / (n - 1)
        raw_se = math.sqrt(max(0.0, raw_var) / n)
    else:
        std = 0.0
        se = 0.0
        raw_se = 0.0

    return {
        "n": float(n),
        "beta": float(beta),
        "mean": mean,
        "std": std,
        "se": se,
        "raw_mean": raw_mean,
        "raw_se": raw_se,
        "luck_mean": luck_mean,
    }


def wilson_ci(
    successes: int,
    n: int,
    z: float = 1.959963984540054,
) -> tuple[float, float]:
    """Compute Wilson 95% confidence interval [lo, hi] for successes / n."""
    if not _is_strict_int(n) or n <= 0:
        raise ValueError(f"n must be > 0 int, got {n!r}")
    if not _is_strict_int(successes) or successes < 0 or successes > n:
        raise ValueError(f"successes ({successes!r}) must be int in [0, {n}]")
    if not _is_strict_real(z) or math.isnan(z) or math.isinf(z) or z <= 0.0:
        raise ValueError(f"z must be > 0 finite number, got {z!r}")

    p = successes / n
    z2 = z * z
    denom = 1.0 + z2 / n
    center = (p + z2 / (2.0 * n)) / denom
    half = z * math.sqrt((p * (1.0 - p) / n) + (z2 / (4.0 * n * n))) / denom
    lo = 0.0 if successes == 0 else max(0.0, center - half)
    hi = 1.0 if successes == n else min(1.0, center + half)
    return (lo, hi)


def max_layer_cap(d: int) -> int:
    """Quotient-DAG sum-increment cap ceil(d * 1.1 + 3.72 * sqrt(0.09 * d))."""
    if not _is_strict_int(d) or d < 0:
        raise ValueError(f"d must be non-negative integer, got {d!r}")
    return math.ceil(d * 1.1 + 3.72 * math.sqrt(0.09 * d))


def load_u64_boards(path: str | Path, limit: int | None = None) -> list[int]:
    """Read raw little-endian <Q u64 board fixtures (e.g. out/*.u64)."""
    p = Path(path)
    data = p.read_bytes()
    if len(data) % 8 != 0:
        raise ValueError(f"{p} byte length {len(data)} is not a multiple of 8")
    total = len(data) // 8
    count = total if limit is None else min(total, max(0, limit))
    return [val for (val,) in struct.iter_unpack("<Q", data[: count * 8])]


def iter_u64_boards(path: str | Path, limit: int | None = None) -> Iterable[int]:
    """Stream raw little-endian <Q u64 board fixtures without loading huge files."""
    p = Path(path)
    size = p.stat().st_size
    if size % 8 != 0:
        raise ValueError(f"{p} byte length {size} is not a multiple of 8")
    with p.open("rb") as f:
        remaining = size // 8 if limit is None else min(size // 8, max(0, limit))
        while remaining > 0:
            chunk_n = min(remaining, 65536)
            buf = f.read(chunk_n * 8)
            if not buf:
                break
            for (val,) in struct.iter_unpack("<Q", buf):
                yield val
            remaining -= len(buf) // 8
