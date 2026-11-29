"""Strict-yet-tolerant binary codecs and validators for Alfayn-Omega (Python 3.12 stdlib).

Implements IC-1, IC-3, IC-4, IC-6, IC-7:
1. anon/ (meta.txt + U{h}.bin)
2. .sro (SRO1 chunk + SROB bundle)
3. .vht2 (VHT2 frontier hash table + 4-probe mix64 lookup)
4. .bf16 (SNGP SymNGP-v2 weight container)
5. .vrs (VRS1 replay archive + full 2048 oracle replay verifier)
"""

from __future__ import annotations

import math
import mmap
import struct
import zlib
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable, Iterator, Sequence

from . import oracle_2048 as o2048

MAGIC_SRO1 = 0x314F5253  # "SRO1" LE
MAGIC_SROB = 0x424F5253  # "SROB" LE
MAGIC_VHT2 = 0x32544856  # "VHT2" LE
MAGIC_SNGP = b"SNGP"
MAGIC_VRS1 = 0x31535256  # "VRS1" LE

SRO1_HEADER_STRUCT = struct.Struct("<IIQQQQ")  # 40 bytes
SROB_HEADER_STRUCT = struct.Struct("<IIII")    # 16 bytes
SROB_ENTRY_STRUCT = struct.Struct("<IIIIQQ")   # 32 bytes
VHT2_HEADER_STRUCT = struct.Struct("<IIQQiI")  # 32 bytes
SNGP_HEADER_STRUCT = struct.Struct("<4sIIIIIII")  # 32 bytes
SNGP_TENSOR_STRUCT = struct.Struct("<28sI4IQQ")  # 64 bytes (8-byte aligned)
VRS1_FILE_STRUCT = struct.Struct("<IIQIIQ")    # 32 bytes
VRS1_GAME_STRUCT = struct.Struct("<QQQIII")    # 36 bytes
VRS1_GAME_WO_CRC_STRUCT = struct.Struct("<QQQII")  # 32 bytes


class CodecError(ValueError):
    """Raised when a binary artifact violates its IC-1..IC-7 specification."""


def _is_strict_int(x: object) -> bool:
    return isinstance(x, int) and not isinstance(x, bool)


def _require_uint(val: object, bits: int, name: str) -> int:
    if not _is_strict_int(val) or val < 0 or val >= (1 << bits):  # type: ignore[operator]
        raise CodecError(f"{name} must be uint{bits} (0..{(1 << bits) - 1}), got {val!r}")
    return val  # type: ignore[return-value]


# ---------------------------------------------------------------------------
# 1. anon/ (meta.txt + U{h}.bin) — IC-1
# ---------------------------------------------------------------------------

def blk_half_val(e: int) -> int:
    """Half-sum weight hv(e) matching src/blkt.rs:8."""
    return 0 if e == 0 else (1 << (e - 1))


def blk_hmax(g: int, k: int, rows: int = 4) -> int:
    """Exact maximum half-sum hmax = (4*rows - k) * hv(g - 1)."""
    if rows < 2 or rows > 4 or g < 3 or g > 11 or k < 1 or k >= 4 * rows:
        raise CodecError(f"Invalid Blk parameters rows={rows}, g={g}, k={k}")
    n = 4 * rows - k
    return n * blk_half_val(g - 1)


def blk_layer_lengths(g: int, k: int, rows: int = 4) -> list[int]:
    """Compute exact Blk::len(h) for h in 0..=hmax via generating-function DP."""
    hmax = blk_hmax(g, k, rows=rows)
    n = 4 * rows - k
    weights = [blk_half_val(d) for d in range(g)]
    dp = [0] * (hmax + 1)
    dp[0] = 1
    for _ in range(n):
        nxt = [0] * (hmax + 1)
        for s, cnt in enumerate(dp):
            if cnt == 0:
                continue
            for w in weights:
                if s + w <= hmax:
                    nxt[s + w] += cnt
        dp = nxt
    return dp


def blk_layer_len(g: int, k: int, h: int, rows: int = 4) -> int:
    """Exact Blk::len(h) for a single half-sum h."""
    if h < 0:
        return 0
    lengths = blk_layer_lengths(g, k, rows=rows)
    return 0 if h >= len(lengths) else lengths[h]


@dataclass(frozen=True)
class AnonMeta:
    rows: int
    g: int
    k: int
    nl: int
    usesym: bool
    hmax: int
    h_start: int
    only: str
    compand: str
    format_kind: str


def _parse_bool_flag(raw: str, field_name: str) -> bool:
    if raw in ("1", "true", "True"):
        return True
    if raw in ("0", "false", "False"):
        return False
    raise CodecError(f"Invalid boolean for {field_name}: {raw!r}")


def parse_anon_meta(text: str, require_quad_u8: bool = True) -> AnonMeta:
    """Parse both blk_gpu --v8out key=value meta.txt and --maskout positional meta.txt."""
    lines = [ln.strip() for ln in text.splitlines() if ln.strip() and not ln.strip().startswith("#")]
    if not lines:
        raise CodecError("Empty anon/ meta.txt")

    has_kv = any("=" in ln for ln in lines)
    first_tokens = lines[0].split()
    if has_kv and "=" in lines[0]:
        kv: dict[str, str] = {}
        for ln in lines:
            if "=" not in ln:
                raise CodecError(f"Malformed key=value line in meta.txt: {ln!r}")
            key, val = ln.split("=", 1)
            kv[key.strip()] = val.strip()
        try:
            rows = int(kv.get("rows", "4"))
            g = int(kv["g"])
            k = int(kv["k"])
            nl = int(kv["nl"])
            usesym = _parse_bool_flag(kv["usesym"], "usesym")
        except (KeyError, ValueError) as exc:
            raise CodecError(f"Missing or invalid required field in meta.txt: {exc}") from exc

        if rows != 4:
            raise CodecError(f"Unsupported rows={rows} in meta.txt (expected 4)")
        if nl <= 0:
            raise CodecError(f"nl must be > 0, got {nl}")
        expected_hmax = blk_hmax(g, k, rows=rows)
        try:
            hmax = int(kv["hmax"]) if "hmax" in kv else expected_hmax
            h_start = int(kv["h_start"]) if "h_start" in kv else hmax
        except ValueError as exc:
            raise CodecError(f"Invalid integer hmax/h_start in meta.txt: {exc}") from exc
        if hmax < 1 or hmax != expected_hmax:
            raise CodecError(f"hmax={hmax} does not match Blk(4,{g},{k}) hmax={expected_hmax}")
        if h_start < 0 or h_start > hmax:
            raise CodecError(f"h_start={h_start} out of range 0..{hmax}")
        compand = kv.get("compand", "")
        if require_quad_u8 and compand != "quad_u8":
            raise CodecError(f"Unsupported compand={compand!r} (expected 'quad_u8')")
        only = kv.get("only", "all")
        return AnonMeta(
            rows=rows,
            g=g,
            k=k,
            nl=nl,
            usesym=usesym,
            hmax=hmax,
            h_start=h_start,
            only=only,
            compand=compand or "unknown",
            format_kind="kv",
        )

    # Positional --maskout format: "4 {g} {k} {usesym} {nl} {meps}\n{only_str}" (+ optional kv lines)
    if len(first_tokens) < 5:
        raise CodecError(f"Invalid positional meta.txt header: {lines[0]!r}")
    try:
        rows = int(first_tokens[0])
        g = int(first_tokens[1])
        k = int(first_tokens[2])
        usesym = _parse_bool_flag(first_tokens[3], "usesym")
        nl = int(first_tokens[4])
        if len(first_tokens) >= 6:
            meps = float(first_tokens[5])
            if math.isnan(meps) or math.isinf(meps) or meps < 0.0:
                raise CodecError(f"Invalid meps={first_tokens[5]!r} in positional meta.txt")
    except ValueError as exc:
        raise CodecError(f"Invalid numeric field in positional meta.txt: {exc}") from exc

    if rows != 4:
        raise CodecError(f"Unsupported rows={rows} in meta.txt (expected 4)")
    if nl <= 0:
        raise CodecError(f"nl must be > 0, got {nl}")
    expected_hmax = blk_hmax(g, k, rows=rows)
    kv_extra: dict[str, str] = {}
    only_tokens: list[str] = []
    for ln in lines[1:]:
        if "=" in ln:
            for tok in ln.split():
                if "=" in tok:
                    ek, ev = tok.split("=", 1)
                    kv_extra[ek.strip()] = ev.strip()
        else:
            only_tokens.append(ln)
    compand = kv_extra.get("compand", "mask4")
    try:
        hmax = int(kv_extra["hmax"]) if "hmax" in kv_extra else expected_hmax
        h_start = int(kv_extra["h_start"]) if "h_start" in kv_extra else hmax
    except ValueError as exc:
        raise CodecError(f"Invalid integer hmax/h_start in positional meta.txt: {exc}") from exc
    if hmax < 1 or hmax != expected_hmax:
        raise CodecError(f"hmax={hmax} mismatch with Blk(4,{g},{k})={expected_hmax}")
    if h_start < 0 or h_start > hmax:
        raise CodecError(f"h_start={h_start} out of range 0..{hmax}")
    if require_quad_u8 and compand != "quad_u8":
        raise CodecError(f"Positional meta.txt lacks compand=quad_u8 (got {compand!r})")
    return AnonMeta(
        rows=rows,
        g=g,
        k=k,
        nl=nl,
        usesym=usesym,
        hmax=hmax,
        h_start=h_start,
        only=",".join(only_tokens) if only_tokens else "all",
        compand=compand,
        format_kind="positional",
    )


def validate_anon_dir(
    dir_path: str | Path,
    *,
    require_quad_u8: bool = True,
    require_any_layer: bool = True,
    sample_hs: Iterable[int] | None = None,
) -> tuple[AnonMeta, dict[int, int]]:
    """Validate an anon/ directory (meta.txt + U{h}.bin byte lengths == len(h)*nl).

    Returns (AnonMeta, {h: file_bytes}) for checked U{h}.bin layers.
    """
    d = Path(dir_path)
    meta_file = d / "meta.txt"
    if not meta_file.is_file():
        raise CodecError(f"Missing meta.txt in {d}")
    try:
        meta_text = meta_file.read_text(encoding="utf-8")
    except UnicodeDecodeError as exc:
        raise CodecError(f"Invalid UTF-8 in {meta_file}: {exc}") from exc
    meta = parse_anon_meta(meta_text, require_quad_u8=require_quad_u8)
    if meta.nl <= 0:
        raise CodecError(f"nl must be > 0, got {meta.nl}")

    lengths = blk_layer_lengths(meta.g, meta.k, rows=meta.rows)
    checked: dict[int, int] = {}

    hs_to_check = range(0, meta.hmax + 1) if sample_hs is None else sample_hs
    for h in hs_to_check:
        if h < 0 or h > meta.hmax:
            raise CodecError(f"Layer h={h} out of range 0..{meta.hmax}")
        p = d / f"U{h}.bin"
        if p.is_file():
            expected_bytes = lengths[h] * meta.nl
            actual_bytes = p.stat().st_size
            if actual_bytes != expected_bytes:
                raise CodecError(
                    f"{p}: expected {expected_bytes} bytes (len({h})={lengths[h]} * nl={meta.nl}), got {actual_bytes}"
                )
            checked[h] = actual_bytes

    if require_any_layer and not checked:
        raise CodecError(f"No U{{h}}.bin layer files found in {d}")
    return meta, checked


def write_anon_dir(
    dir_path: str | Path,
    g: int,
    k: int,
    nl: int,
    usesym: bool,
    layers: dict[int, bytes],
    *,
    only: str = "all",
    h_start: int | None = None,
) -> Path:
    """Write a compliant IC-1 anon/ directory for selfcheck tests."""
    if not _is_strict_int(nl) or nl <= 0:
        raise CodecError(f"nl must be > 0 int, got {nl!r}")
    lengths = blk_layer_lengths(g, k, rows=4)
    hmax = len(lengths) - 1
    hs = hmax if h_start is None else h_start
    if not _is_strict_int(hs) or hs < 0 or hs > hmax:
        raise CodecError(f"h_start={hs!r} out of range 0..{hmax}")
    d = Path(dir_path)
    d.mkdir(parents=True, exist_ok=True)
    meta_text = (
        f"rows=4\ng={g}\nk={k}\nnl={nl}\nonly={only}\n"
        f"usesym={1 if usesym else 0}\nhmax={hmax}\nh_start={hs}\ncompand=quad_u8\n"
    )
    (d / "meta.txt").write_text(meta_text, encoding="utf-8")
    for h, payload in layers.items():
        if not _is_strict_int(h) or h < 0 or h > hmax:
            raise CodecError(f"Layer h={h!r} out of range 0..{hmax}")
        expected = lengths[h] * nl
        if len(payload) != expected:
            raise CodecError(f"Layer {h} payload length {len(payload)} != {expected}")
        (d / f"U{h}.bin").write_bytes(payload)
    return d


def read_anon_value(
    layer_bytes: bytes | bytearray | memoryview,
    p: int,
    l: int,
    nl: int,
) -> tuple[int, float]:
    """Read (q_u8, decoded_prob) at content p, layout l from U{h}.bin bytes."""
    if not _is_strict_int(nl) or nl <= 0:
        raise CodecError(f"nl must be > 0 int, got {nl!r}")
    if not _is_strict_int(p) or p < 0:
        raise CodecError(f"Anon content index p must be >= 0 int, got {p!r}")
    if not _is_strict_int(l) or l < 0 or l >= nl:
        raise CodecError(f"Anon layout index l={l!r} out of range 0..{nl - 1}")
    idx = p * nl + l
    if idx >= len(layer_bytes):
        raise CodecError(f"Anon index p={p}, l={l} (offset {idx}) out of bounds ({len(layer_bytes)})")
    q = layer_bytes[idx]
    return q, o2048.decode_u8(q)


def read_anon_value_from_file(
    path: str | Path,
    p: int,
    l: int,
    nl: int,
) -> tuple[int, float]:
    """O(1)-seek read of (q_u8, decoded_prob) from a U{h}.bin file without loading it into RAM."""
    if not _is_strict_int(nl) or nl <= 0:
        raise CodecError(f"nl must be > 0 int, got {nl!r}")
    if not _is_strict_int(p) or p < 0:
        raise CodecError(f"Anon content index p must be >= 0 int, got {p!r}")
    if not _is_strict_int(l) or l < 0 or l >= nl:
        raise CodecError(f"Anon layout index l={l!r} out of range 0..{nl - 1}")
    file_path = Path(path)
    if not file_path.is_file():
        raise CodecError(f"Missing anon layer file: {file_path}")
    offset = p * nl + l
    fsize = file_path.stat().st_size
    if offset >= fsize:
        raise CodecError(
            f"Anon offset {offset} (p={p}, l={l}, nl={nl}) out of bounds ({fsize}) in {file_path}"
        )
    with file_path.open("rb") as f:
        f.seek(offset)
        raw = f.read(1)
    if len(raw) != 1:
        raise CodecError(f"Short read at offset {offset} in {file_path}")
    q = raw[0]
    return q, o2048.decode_u8(q)


# ---------------------------------------------------------------------------
# 2. .sro Syndrome Formats (SRO1 & SROB) — IC-3
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class Sro1Header:
    rung_id: int
    l1_blocks: int
    l2_blocks: int
    seed_l1: int
    seed_l2: int

    def unpadded_len(self) -> int:
        return SRO1_HEADER_STRUCT.size + 40 * self.l1_blocks + 16 * self.l2_blocks

    def padded_len(self) -> int:
        u = self.unpadded_len()
        return (u + 63) & ~63


@dataclass(frozen=True)
class Sro1Chunk:
    rung_id: int
    l1_blocks: int
    l2_blocks: int
    seed_l1: int
    seed_l2: int
    f1_words: tuple[int, ...]
    r2_words: tuple[int, ...]

    def unpadded_len(self) -> int:
        return SRO1_HEADER_STRUCT.size + 40 * self.l1_blocks + 16 * self.l2_blocks

    def padded_len(self) -> int:
        u = self.unpadded_len()
        return (u + 63) & ~63


@dataclass(frozen=True)
class SrobEntry:
    kind: int
    id: int
    g_exp: int
    k_req: int
    byte_offset: int
    byte_len: int
    chunk: Sro1Chunk | None = None


@dataclass(frozen=True)
class SrobBundle:
    version: int
    flags: int
    entries: tuple[SrobEntry, ...]

    @classmethod
    def open(cls, path: str | Path, parse_chunks: bool = False) -> "SrobBundle":
        """Open and validate an SROB bundle via bounded seeks (O(num_entries) RAM when parse_chunks=False)."""
        bundle, _ = inspect_srob_header(path)
        if not parse_chunks:
            return bundle
        p = Path(path)
        parsed_entries: list[SrobEntry] = []
        with p.open("rb") as f:
            for ent in bundle.entries:
                f.seek(ent.byte_offset)
                raw = f.read(ent.byte_len)
                if len(raw) != ent.byte_len:
                    raise CodecError(f"{p}: short read for SRO1 entry id={ent.id}")
                chunk = unpack_sro1(raw, allow_unpadded=True)
                parsed_entries.append(
                    SrobEntry(
                        kind=ent.kind,
                        id=ent.id,
                        g_exp=ent.g_exp,
                        k_req=ent.k_req,
                        byte_offset=ent.byte_offset,
                        byte_len=ent.byte_len,
                        chunk=chunk,
                    )
                )
        return cls(version=bundle.version, flags=bundle.flags, entries=tuple(parsed_entries))

    def close(self) -> None:
        return None

    def __enter__(self) -> "SrobBundle":
        return self

    def __exit__(self, exc_type, exc, tb) -> None:
        self.close()


def pack_sro1(chunk: Sro1Chunk, align64: bool = True) -> bytes:
    """Serialize an SRO1 chunk (40B header + F1 + R2, optional 64B zero-padding)."""
    if not isinstance(chunk, Sro1Chunk):
        raise CodecError(f"Expected Sro1Chunk, got {chunk!r}")
    rung_id = _require_uint(chunk.rung_id, 32, "SRO1 rung_id")
    l1_blocks = _require_uint(chunk.l1_blocks, 64, "SRO1 l1_blocks")
    l2_blocks = _require_uint(chunk.l2_blocks, 64, "SRO1 l2_blocks")
    seed_l1 = _require_uint(chunk.seed_l1, 64, "SRO1 seed_l1")
    seed_l2 = _require_uint(chunk.seed_l2, 64, "SRO1 seed_l2")

    if len(chunk.f1_words) != 5 * l1_blocks:
        raise CodecError(
            f"f1_words len {len(chunk.f1_words)} != 5 * l1_blocks ({5 * l1_blocks})"
        )
    if len(chunk.r2_words) != 2 * l2_blocks:
        raise CodecError(
            f"r2_words len {len(chunk.r2_words)} != 2 * l2_blocks ({2 * l2_blocks})"
        )
    for idx, w in enumerate(chunk.f1_words):
        _require_uint(w, 64, f"SRO1 f1_words[{idx}]")
    for idx, w in enumerate(chunk.r2_words):
        _require_uint(w, 64, f"SRO1 r2_words[{idx}]")

    try:
        buf = bytearray(
            SRO1_HEADER_STRUCT.pack(
                MAGIC_SRO1,
                rung_id,
                l1_blocks,
                l2_blocks,
                seed_l1,
                seed_l2,
            )
        )
        if chunk.f1_words:
            buf.extend(struct.pack(f"<{len(chunk.f1_words)}Q", *chunk.f1_words))
        if chunk.r2_words:
            buf.extend(struct.pack(f"<{len(chunk.r2_words)}Q", *chunk.r2_words))
    except struct.error as exc:
        raise CodecError(f"Failed to pack SRO1 chunk: {exc}") from exc
    if align64:
        pad = (-len(buf)) & 63
        if pad:
            buf.extend(b"\x00" * pad)
    return bytes(buf)


def unpack_sro1(data: bytes, allow_unpadded: bool = True) -> Sro1Chunk:
    """Parse and validate an SRO1 chunk."""
    if len(data) < SRO1_HEADER_STRUCT.size:
        raise CodecError(f"SRO1 truncated header: {len(data)} < {SRO1_HEADER_STRUCT.size}")
    magic, rung_id, l1_blocks, l2_blocks, seed_l1, seed_l2 = SRO1_HEADER_STRUCT.unpack_from(data, 0)
    if magic != MAGIC_SRO1:
        raise CodecError(f"Bad SRO1 magic: 0x{magic:08X} (expected 0x{MAGIC_SRO1:08X})")
    f1_bytes = 40 * l1_blocks
    r2_bytes = 16 * l2_blocks
    u_len = SRO1_HEADER_STRUCT.size + f1_bytes + r2_bytes
    p_len = (u_len + 63) & ~63
    if len(data) < u_len:
        raise CodecError(f"SRO1 truncated payload: {len(data)} < {u_len}")
    if not allow_unpadded and len(data) != p_len:
        raise CodecError(f"SRO1 unaligned length {len(data)} != 64B-aligned {p_len}")
    if len(data) > p_len:
        raise CodecError(f"SRO1 trailing bytes: {len(data)} > {p_len}")

    off = SRO1_HEADER_STRUCT.size
    f1_words = struct.unpack_from(f"<{5 * l1_blocks}Q", data, off) if l1_blocks else ()
    off += f1_bytes
    r2_words = struct.unpack_from(f"<{2 * l2_blocks}Q", data, off) if l2_blocks else ()
    return Sro1Chunk(
        rung_id=rung_id,
        l1_blocks=l1_blocks,
        l2_blocks=l2_blocks,
        seed_l1=seed_l1,
        seed_l2=seed_l2,
        f1_words=f1_words,
        r2_words=r2_words,
    )


def pack_srob(
    entries: Sequence[tuple[int, int, int, int, Sro1Chunk]],
    *,
    version: int = 1,
    flags: int = 0,
) -> bytes:
    """Serialize an SROB bundle: Sequence of (kind, id, g_exp, k_req, Sro1Chunk)."""
    if not _is_strict_int(version) or version != 1 or not _is_strict_int(flags) or flags != 0:
        raise CodecError(f"Unsupported SROB version={version!r}, flags={flags!r}")
    num_entries = _require_uint(len(entries), 32, "SROB num_entries")
    table_end = SROB_HEADER_STRUCT.size + num_entries * SROB_ENTRY_STRUCT.size
    cur_off = (table_end + 63) & ~63

    header = SROB_HEADER_STRUCT.pack(MAGIC_SROB, version, num_entries, flags)
    entry_buf = bytearray()
    payload_buf = bytearray(b"\x00" * (cur_off - table_end))

    for idx, item in enumerate(entries):
        if not isinstance(item, (tuple, list)) or len(item) != 5:
            raise CodecError(f"SROB entry {idx} must be (kind, id, g_exp, k_req, Sro1Chunk)")
        kind, entry_id, g_exp, k_req, chunk = item
        kind = _require_uint(kind, 32, f"SROB entry {idx} kind")
        if kind not in (0, 1, 2, 3):
            raise CodecError(f"Invalid SROB entry kind={kind} (expected 0..3)")
        entry_id = _require_uint(entry_id, 32, f"SROB entry {idx} id")
        g_exp = _require_uint(g_exp, 32, f"SROB entry {idx} g_exp")
        if g_exp not in (6, 7):
            raise CodecError(f"Invalid SROB g_exp={g_exp} (expected 6 or 7)")
        k_req = _require_uint(k_req, 32, f"SROB entry {idx} k_req")
        if k_req < 1 or k_req > 9:
            raise CodecError(f"Invalid SROB k_req={k_req} (expected 1..9)")
        raw_chunk = pack_sro1(chunk, align64=True)
        if entry_id != chunk.rung_id:
            raise CodecError(
                f"SROB entry {idx}: entry_id={entry_id} != chunk.rung_id={chunk.rung_id}"
            )
        _require_uint(cur_off, 64, f"SROB entry {idx} byte_offset")
        _require_uint(len(raw_chunk), 64, f"SROB entry {idx} byte_len")
        entry_buf.extend(
            SROB_ENTRY_STRUCT.pack(kind, entry_id, g_exp, k_req, cur_off, len(raw_chunk))
        )
        payload_buf.extend(raw_chunk)
        cur_off += len(raw_chunk)

    return header + bytes(entry_buf) + bytes(payload_buf)


def unpack_srob(data: bytes, parse_chunks: bool = True) -> SrobBundle:
    """Parse and validate an SROB bundle and its 64B-aligned SRO1 chunks."""
    if len(data) < SROB_HEADER_STRUCT.size:
        raise CodecError(f"SROB truncated header: {len(data)} < {SROB_HEADER_STRUCT.size}")
    magic, version, num_entries, flags = SROB_HEADER_STRUCT.unpack_from(data, 0)
    if magic != MAGIC_SROB:
        raise CodecError(f"Bad SROB magic: 0x{magic:08X} (expected 0x{MAGIC_SROB:08X})")
    if version != 1:
        raise CodecError(f"Unsupported SROB version={version} (expected 1)")
    if flags != 0:
        raise CodecError(f"Unsupported SROB flags={flags} (expected 0)")

    table_end = SROB_HEADER_STRUCT.size + num_entries * SROB_ENTRY_STRUCT.size
    if len(data) < table_end:
        raise CodecError(f"SROB truncated entry table: {len(data)} < {table_end}")

    parsed: list[SrobEntry] = []
    ranges: list[tuple[int, int]] = []
    for i in range(num_entries):
        off = SROB_HEADER_STRUCT.size + i * SROB_ENTRY_STRUCT.size
        kind, entry_id, g_exp, k_req, byte_offset, byte_len = SROB_ENTRY_STRUCT.unpack_from(data, off)
        if kind not in (0, 1, 2, 3):
            raise CodecError(f"Entry {i}: invalid kind={kind} (expected 0..3)")
        if g_exp not in (6, 7):
            raise CodecError(f"Entry {i}: invalid g_exp={g_exp} (expected 6 or 7)")
        if k_req < 1 or k_req > 9:
            raise CodecError(f"Entry {i}: invalid k_req={k_req} (expected 1..9)")
        if byte_offset % 64 != 0:
            raise CodecError(f"Entry {i}: byte_offset={byte_offset} not 64-byte aligned")
        if byte_offset < table_end:
            raise CodecError(f"Entry {i}: byte_offset={byte_offset} overlaps header/table (< {table_end})")
        if byte_len < SRO1_HEADER_STRUCT.size or byte_offset + byte_len > len(data):
            raise CodecError(
                f"Entry {i}: chunk [{byte_offset}, {byte_offset + byte_len}) out of bounds ({len(data)})"
            )
        ranges.append((byte_offset, byte_offset + byte_len))
        chunk = (
            unpack_sro1(data[byte_offset : byte_offset + byte_len], allow_unpadded=True)
            if parse_chunks
            else None
        )
        if chunk is not None and entry_id != chunk.rung_id:
            raise CodecError(
                f"Entry {i}: SROB entry id={entry_id} != SRO1 chunk rung_id={chunk.rung_id}"
            )
        parsed.append(
            SrobEntry(
                kind=kind,
                id=entry_id,
                g_exp=g_exp,
                k_req=k_req,
                byte_offset=byte_offset,
                byte_len=byte_len,
                chunk=chunk,
            )
        )

    # Check non-overlapping payload ranges
    sorted_ranges = sorted(ranges)
    for (s0, e0), (s1, _) in zip(sorted_ranges, sorted_ranges[1:]):
        if s1 < e0:
            raise CodecError(f"Overlapping SRO1 chunks: [{s0}, {e0}) and [{s1}, ...)")

    return SrobBundle(version=version, flags=flags, entries=tuple(parsed))


def inspect_srob_header(path: str | Path) -> tuple[SrobBundle, tuple[Sro1Header, ...]]:
    """Bounded-seek SROB + 40B SRO1 header inspector without reading multi-GB payloads."""
    p = Path(path)
    fsize = p.stat().st_size
    if fsize < SROB_HEADER_STRUCT.size:
        raise CodecError(f"{p}: SROB truncated header ({fsize} < {SROB_HEADER_STRUCT.size})")

    with p.open("rb") as f:
        magic, version, num_entries, flags = SROB_HEADER_STRUCT.unpack(
            f.read(SROB_HEADER_STRUCT.size)
        )
        if magic != MAGIC_SROB:
            raise CodecError(f"{p}: bad SROB magic: 0x{magic:08X} (expected 0x{MAGIC_SROB:08X})")
        if version != 1:
            raise CodecError(f"{p}: unsupported SROB version={version} (expected 1)")
        if flags != 0:
            raise CodecError(f"{p}: unsupported SROB flags={flags} (expected 0)")

        table_end = SROB_HEADER_STRUCT.size + num_entries * SROB_ENTRY_STRUCT.size
        if table_end > fsize:
            raise CodecError(
                f"{p}: SROB entry table exceeds file size ({table_end} > {fsize} for num_entries={num_entries})"
            )

        table_bytes = f.read(num_entries * SROB_ENTRY_STRUCT.size)
        if len(table_bytes) != num_entries * SROB_ENTRY_STRUCT.size:
            raise CodecError(f"{p}: truncated SROB entry table")

        entries: list[SrobEntry] = []
        sro1_headers: list[Sro1Header] = []
        ranges: list[tuple[int, int]] = []

        for i in range(num_entries):
            kind, entry_id, g_exp, k_req, byte_offset, byte_len = SROB_ENTRY_STRUCT.unpack_from(
                table_bytes, i * SROB_ENTRY_STRUCT.size
            )
            if kind not in (0, 1, 2, 3):
                raise CodecError(f"{p} entry {i}: invalid kind={kind} (expected 0..3)")
            if g_exp not in (6, 7):
                raise CodecError(f"{p} entry {i}: invalid g_exp={g_exp} (expected 6 or 7)")
            if k_req < 1 or k_req > 9:
                raise CodecError(f"{p} entry {i}: invalid k_req={k_req} (expected 1..9)")
            if byte_offset % 64 != 0:
                raise CodecError(f"{p} entry {i}: byte_offset={byte_offset} not 64-byte aligned")
            if byte_offset < table_end:
                raise CodecError(
                    f"{p} entry {i}: byte_offset={byte_offset} overlaps header/table (< {table_end})"
                )
            if byte_len < SRO1_HEADER_STRUCT.size or byte_offset + byte_len > fsize:
                raise CodecError(
                    f"{p} entry {i}: chunk [{byte_offset}, {byte_offset + byte_len}) out of bounds ({fsize})"
                )

            f.seek(byte_offset)
            hdr_raw = f.read(SRO1_HEADER_STRUCT.size)
            if len(hdr_raw) != SRO1_HEADER_STRUCT.size:
                raise CodecError(f"{p} entry {i}: short read on SRO1 header at {byte_offset}")
            c_magic, rung_id, l1_blocks, l2_blocks, seed_l1, seed_l2 = SRO1_HEADER_STRUCT.unpack(
                hdr_raw
            )
            if c_magic != MAGIC_SRO1:
                raise CodecError(
                    f"{p} entry {i}: bad SRO1 magic 0x{c_magic:08X} at {byte_offset}"
                )
            if rung_id != entry_id:
                raise CodecError(
                    f"{p} entry {i}: SROB entry id={entry_id} != SRO1 chunk rung_id={rung_id}"
                )
            sro1_hdr = Sro1Header(
                rung_id=rung_id,
                l1_blocks=l1_blocks,
                l2_blocks=l2_blocks,
                seed_l1=seed_l1,
                seed_l2=seed_l2,
            )
            u_len = sro1_hdr.unpadded_len()
            p_len = sro1_hdr.padded_len()
            if byte_len < u_len or byte_len > p_len:
                raise CodecError(
                    f"{p} entry {i}: byte_len={byte_len} outside [{u_len}, {p_len}]"
                )
            ranges.append((byte_offset, byte_offset + byte_len))
            entries.append(
                SrobEntry(
                    kind=kind,
                    id=entry_id,
                    g_exp=g_exp,
                    k_req=k_req,
                    byte_offset=byte_offset,
                    byte_len=byte_len,
                    chunk=None,
                )
            )
            sro1_headers.append(sro1_hdr)

        sorted_ranges = sorted(ranges)
        for (s0, e0), (s1, _) in zip(sorted_ranges, sorted_ranges[1:]):
            if s1 < e0:
                raise CodecError(f"{p}: overlapping SRO1 chunks [{s0}, {e0}) and [{s1}, ...)")

    return SrobBundle(version=version, flags=flags, entries=tuple(entries)), tuple(sro1_headers)


# ---------------------------------------------------------------------------
# 3. .vht2 Frontier Value Table (VHT2) — IC-4
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class Vht2Header:
    version: int
    num_slots: int
    num_entries: int
    l_floor_x100: int
    reserved: int


def _vht2_tag20(h: int) -> int:
    t = (h >> 44) & 0xFFFFF
    return 1 if t == 0 else t


class Vht2Table:
    """Reader and 4-probe lookup engine for VHT2 frontier hash tables (IC-4)."""

    def __init__(self, header: Vht2Header, buffer: bytes | mmap.mmap) -> None:
        self.header = header
        self._buf = buffer
        self._mask = header.num_slots - 1
        self._l_floor = header.l_floor_x100 / 100.0

    @staticmethod
    def parse_header(data: bytes | mmap.mmap) -> Vht2Header:
        if len(data) < VHT2_HEADER_STRUCT.size:
            raise CodecError(f"VHT2 truncated header: {len(data)} < {VHT2_HEADER_STRUCT.size}")
        magic, version, num_slots, num_entries, l_floor_x100, reserved = VHT2_HEADER_STRUCT.unpack_from(
            data, 0
        )
        if magic != MAGIC_VHT2:
            raise CodecError(f"Bad VHT2 magic: 0x{magic:08X} (expected 0x{MAGIC_VHT2:08X})")
        if version != 1:
            raise CodecError(f"Unsupported VHT2 version={version} (expected 1)")
        if num_slots < 1 or (num_slots & (num_slots - 1)) != 0:
            raise CodecError(f"VHT2 num_slots={num_slots} must be a power of 2 >= 1")
        if num_entries > num_slots:
            raise CodecError(f"VHT2 num_entries={num_entries} > num_slots={num_slots}")
        if l_floor_x100 != -3000:
            raise CodecError(f"VHT2 l_floor_x100={l_floor_x100} (expected -3000)")
        if reserved != 0:
            raise CodecError(f"VHT2 reserved={reserved} (expected 0)")
        expected_size = VHT2_HEADER_STRUCT.size + 4 * num_slots
        if len(data) != expected_size:
            raise CodecError(f"VHT2 file length {len(data)} != expected {expected_size}")
        return Vht2Header(
            version=version,
            num_slots=num_slots,
            num_entries=num_entries,
            l_floor_x100=l_floor_x100,
            reserved=reserved,
        )

    @classmethod
    def from_bytes(cls, data: bytes) -> "Vht2Table":
        hdr = cls.parse_header(data)
        return cls(hdr, data)

    @classmethod
    def open(cls, path: str | Path) -> "Vht2Table":
        p = Path(path)
        size = p.stat().st_size
        if size < VHT2_HEADER_STRUCT.size:
            raise CodecError(f"VHT2 file too small: {size}")
        f = p.open("rb")
        mm = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        f.close()
        try:
            hdr = cls.parse_header(mm)
        except Exception:
            mm.close()
            raise
        return cls(hdr, mm)

    def close(self) -> None:
        if isinstance(self._buf, mmap.mmap) and not self._buf.closed:
            self._buf.close()

    def __enter__(self) -> "Vht2Table":
        return self

    def __exit__(self, exc_type, exc, tb) -> None:
        self.close()

    def slot_value(self, slot: int) -> int:
        if slot < 0 or slot >= self.header.num_slots:
            raise CodecError(f"Slot {slot} out of bounds 0..{self.header.num_slots}")
        return struct.unpack_from("<I", self._buf, VHT2_HEADER_STRUCT.size + 4 * slot)[0]

    def lookup(self, b: o2048.BoardLike) -> tuple[int, int, float] | None:
        """Lookup board b via canon_board + mix64 + 4-probe linear probing.

        Returns (q_u8, cmask4, log_survival) or None on miss.
        """
        try:
            cb = o2048.canon_board(b)
            cb_u64 = cb if isinstance(cb, int) and not isinstance(cb, bool) else o2048.board16_to_u64(cb)  # type: ignore[arg-type]
        except (ValueError, TypeError) as exc:
            raise CodecError(f"Invalid board for VHT2 lookup {b!r}: {exc}") from exc
        h = o2048.mix64(cb_u64)
        tag20 = _vht2_tag20(h)
        for probe in range(4):
            slot = (h + probe) & self._mask
            entry = struct.unpack_from("<I", self._buf, VHT2_HEADER_STRUCT.size + 4 * slot)[0]
            if entry == 0:
                return None
            cmask4 = entry & 0xF
            if cmask4 == 0:
                continue
            slot_tag = (entry >> 12) & 0xFFFFF
            if slot_tag == tag20:
                q_u8 = (entry >> 4) & 0xFF
                log_s = o2048.q_u8_to_log_survival(q_u8, l_floor=self._l_floor)
                return q_u8, cmask4, log_s
        return None


def pack_vht2(
    entries: dict[o2048.BoardLike, tuple[int, int]],
    num_slots: int,
    *,
    l_floor_x100: int = -3000,
) -> bytes:
    """Pack {board_u64_or_Board16: (q_u8, cmask4)} into a VHT2 binary table."""
    if not _is_strict_int(num_slots) or num_slots < 1 or (num_slots & (num_slots - 1)) != 0:
        raise CodecError(f"num_slots={num_slots!r} must be a power of 2 >= 1")
    _require_uint(num_slots, 64, "VHT2 num_slots")
    if not _is_strict_int(l_floor_x100) or l_floor_x100 != -3000:
        raise CodecError(f"l_floor_x100={l_floor_x100!r} must be -3000")
    if not isinstance(entries, dict):
        raise CodecError(f"entries must be dict, got {type(entries).__name__}")
    if len(entries) > num_slots:
        raise CodecError(f"Too many entries ({len(entries)}) for num_slots={num_slots}")

    slots = [0] * num_slots
    mask = num_slots - 1
    inserted = 0
    seen_canon: set[int] = set()

    for b_raw, val in entries.items():
        if not isinstance(val, (tuple, list)) or len(val) != 2:
            raise CodecError(f"VHT2 entry value must be (q_u8, cmask4), got {val!r}")
        q_u8, cmask4 = val
        if not _is_strict_int(q_u8) or not (0 <= q_u8 <= 255):
            raise CodecError(f"q_u8={q_u8!r} out of range 0..255")
        if not _is_strict_int(cmask4) or not (1 <= cmask4 <= 15):
            raise CodecError(f"cmask4={cmask4!r} out of range 1..15")
        try:
            cb = o2048.canon_board(b_raw)
            cb_u64 = cb if _is_strict_int(cb) else o2048.board16_to_u64(cb)  # type: ignore[arg-type]
        except (ValueError, TypeError) as exc:
            raise CodecError(f"Invalid VHT2 board key {b_raw!r}: {exc}") from exc
        if cb_u64 in seen_canon:
            raise CodecError(f"Duplicate canonical board 0x{cb_u64:016x} in VHT2 input")
        seen_canon.add(cb_u64)
        h = o2048.mix64(cb_u64)
        tag20 = _vht2_tag20(h)
        packed = (tag20 << 12) | (q_u8 << 4) | cmask4
        placed = False
        for probe in range(4):
            slot = (h + probe) & mask
            if slots[slot] == 0:
                slots[slot] = packed
                placed = True
                inserted += 1
                break
        if not placed:
            raise CodecError(f"VHT2 4-probe insertion failed for board 0x{cb_u64:016x}")

    header = VHT2_HEADER_STRUCT.pack(MAGIC_VHT2, 1, num_slots, inserted, l_floor_x100, 0)
    payload = struct.pack(f"<{num_slots}I", *slots)
    return header + payload


# ---------------------------------------------------------------------------
# 4. .bf16 SymNGP-v2 Weight Container (SNGP) — IC-6
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class SngpTensorDesc:
    name: str
    shape: tuple[int, ...]
    byte_offset: int
    byte_len: int
    bf16_u16: tuple[int, ...] = ()


@dataclass(frozen=True)
class SngpFile:
    version: int
    header_bytes: int
    lin_bits: int
    emb_dim: int
    mlp_dim: int
    mlp_layers: int
    tensors: tuple[SngpTensorDesc, ...]


def pack_sngp(
    *,
    lin_bits: int,
    emb_dim: int,
    mlp_dim: int,
    mlp_layers: int,
    tensors: dict[str, tuple[tuple[int, ...], Sequence[int]]],
    version: int = 1,
) -> bytes:
    """Pack canonical self-describing SNGP bf16 weights container."""
    if not _is_strict_int(version) or version != 1:
        raise CodecError(f"Unsupported SNGP version={version!r}")
    for fname, val in (("lin_bits", lin_bits), ("emb_dim", emb_dim), ("mlp_dim", mlp_dim), ("mlp_layers", mlp_layers)):
        _require_uint(val, 32, f"SNGP {fname}")
        if val <= 0:
            raise CodecError(f"SNGP {fname} must be > 0, got {val}")
    if not isinstance(tensors, dict) or not tensors:
        raise CodecError("SNGP must contain a non-empty dict of tensors")

    num_tensors = _require_uint(len(tensors), 32, "SNGP num_tensors")
    raw_hdr_bytes = SNGP_HEADER_STRUCT.size + num_tensors * SNGP_TENSOR_STRUCT.size
    header_bytes = _require_uint((raw_hdr_bytes + 63) & ~63, 32, "SNGP header_bytes")

    dir_buf = bytearray()
    payload_buf = bytearray()
    cur_off = header_bytes

    for name, entry in tensors.items():
        if not isinstance(name, str):
            raise CodecError(f"Tensor name must be str, got {name!r}")
        if "\x00" in name:
            raise CodecError(f"Tensor name {name!r} must not contain embedded NUL bytes")
        name_b = name.encode("utf-8")
        if not name_b or len(name_b) > 28:
            raise CodecError(f"Tensor name {name!r} must be 1..28 UTF-8 bytes")
        if not isinstance(entry, (tuple, list)) or len(entry) != 2:
            raise CodecError(f"Tensor {name!r} value must be (shape, vals)")
        shape, vals = entry
        if not isinstance(shape, (tuple, list)) or not (1 <= len(shape) <= 4):
            raise CodecError(f"Invalid tensor shape {shape!r} for {name!r}")
        for d in shape:
            _require_uint(d, 32, f"Tensor {name!r} shape dim")
            if d <= 0:
                raise CodecError(f"Invalid tensor shape {shape!r} for {name!r}")
        numel = 1
        for d in shape:
            numel *= d
        if isinstance(vals, (str, bytes, bytearray)) or not isinstance(vals, Sequence) or len(vals) != numel:
            raise CodecError(f"Tensor {name!r} element count {len(vals) if isinstance(vals, Sequence) else type(vals).__name__} != shape prod {numel}")
        for idx, v in enumerate(vals):
            _require_uint(v, 16, f"Tensor {name!r} vals[{idx}]")
        padded_shape = list(shape) + [0] * (4 - len(shape))
        byte_len = _require_uint(numel * 2, 64, f"Tensor {name!r} byte_len")
        _require_uint(cur_off, 64, f"Tensor {name!r} byte_offset")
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
        payload_buf.extend(struct.pack(f"<{numel}H", *vals))
        pad = (-byte_len) & 63
        if pad:
            payload_buf.extend(b"\x00" * pad)
        cur_off += byte_len + pad

    hdr = SNGP_HEADER_STRUCT.pack(
        MAGIC_SNGP,
        version,
        header_bytes,
        lin_bits,
        emb_dim,
        mlp_dim,
        mlp_layers,
        num_tensors,
    )
    hdr_pad = b"\x00" * (header_bytes - raw_hdr_bytes)
    return hdr + bytes(dir_buf) + hdr_pad + bytes(payload_buf)


def unpack_sngp(data: bytes, load_weights: bool = True) -> SngpFile:
    """Parse and validate an SNGP .bf16 weight container."""
    if len(data) < SNGP_HEADER_STRUCT.size:
        raise CodecError(f"SNGP truncated header: {len(data)} < {SNGP_HEADER_STRUCT.size}")
    magic, version, header_bytes, lin_bits, emb_dim, mlp_dim, mlp_layers, num_tensors = (
        SNGP_HEADER_STRUCT.unpack_from(data, 0)
    )
    if magic != MAGIC_SNGP:
        raise CodecError(f"Bad SNGP magic: {magic!r} (expected {MAGIC_SNGP!r})")
    if version != 1:
        raise CodecError(f"Unsupported SNGP version={version}")
    for name, val in (
        ("lin_bits", lin_bits),
        ("emb_dim", emb_dim),
        ("mlp_dim", mlp_dim),
        ("mlp_layers", mlp_layers),
        ("num_tensors", num_tensors),
    ):
        if val <= 0:
            raise CodecError(f"SNGP {name} must be > 0, got {val}")

    min_hdr = SNGP_HEADER_STRUCT.size + num_tensors * SNGP_TENSOR_STRUCT.size
    if header_bytes < min_hdr or header_bytes > len(data):
        raise CodecError(f"SNGP invalid header_bytes={header_bytes} (min={min_hdr}, file={len(data)})")

    tensors: list[SngpTensorDesc] = []
    ranges: list[tuple[int, int]] = []
    seen_names: set[str] = set()
    for i in range(num_tensors):
        off = SNGP_HEADER_STRUCT.size + i * SNGP_TENSOR_STRUCT.size
        raw_name, ndim, s0, s1, s2, s3, byte_offset, byte_len = SNGP_TENSOR_STRUCT.unpack_from(data, off)
        try:
            tname = raw_name.split(b"\x00", 1)[0].decode("utf-8", errors="strict")
        except UnicodeDecodeError as exc:
            raise CodecError(f"SNGP tensor {i} has invalid UTF-8 name: {exc}") from exc
        if not tname:
            raise CodecError(f"SNGP tensor {i} has empty name")
        if tname in seen_names:
            raise CodecError(f"Duplicate SNGP tensor name {tname!r}")
        seen_names.add(tname)
        if not (1 <= ndim <= 4):
            raise CodecError(f"SNGP tensor {tname!r} invalid ndim={ndim}")
        dims = (s0, s1, s2, s3)
        if any(d != 0 for d in dims[ndim:]):
            raise CodecError(f"SNGP tensor {tname!r} has non-zero unused shape dims {dims[ndim:]}")
        shape = dims[:ndim]
        if any(d <= 0 for d in shape):
            raise CodecError(f"SNGP tensor {tname!r} invalid shape={shape}")
        if byte_len % 2 != 0:
            raise CodecError(f"SNGP tensor {tname!r} odd byte_len={byte_len} (must be even for bf16)")
        numel = 1
        for d in shape:
            numel *= d
        if byte_len != 2 * numel:
            raise CodecError(f"SNGP tensor {tname!r} byte_len={byte_len} != 2 * numel ({2 * numel})")
        if byte_offset < header_bytes or byte_offset + byte_len > len(data):
            raise CodecError(
                f"SNGP tensor {tname!r} range [{byte_offset}, {byte_offset + byte_len}) out of bounds"
            )
        ranges.append((byte_offset, byte_offset + byte_len))
        bf16_u16 = struct.unpack_from(f"<{numel}H", data, byte_offset) if load_weights else ()
        tensors.append(
            SngpTensorDesc(
                name=tname,
                shape=shape,
                byte_offset=byte_offset,
                byte_len=byte_len,
                bf16_u16=bf16_u16,
            )
        )

    sorted_ranges = sorted(ranges)
    for (s0, e0), (s1, _) in zip(sorted_ranges, sorted_ranges[1:]):
        if s1 < e0:
            raise CodecError(f"Overlapping SNGP tensor ranges: [{s0}, {e0}) and [{s1}, ...)")

    return SngpFile(
        version=version,
        header_bytes=header_bytes,
        lin_bits=lin_bits,
        emb_dim=emb_dim,
        mlp_dim=mlp_dim,
        mlp_layers=mlp_layers,
        tensors=tuple(tensors),
    )


def bf16_u16_to_f32(u16: int) -> float:
    """Convert an IEEE-754 bfloat16 uint16 bit pattern to Python float (float32 exact)."""
    val = _require_uint(u16, 16, "bf16 u16")
    return struct.unpack("<f", struct.pack("<HH", 0, val))[0]


def f32_to_bf16_u16(val: float) -> int:
    """Convert a Python real number to IEEE-754 bfloat16 uint16 using round-to-nearest-even."""
    if not isinstance(val, (int, float)) or isinstance(val, bool):
        raise CodecError(f"f32_to_bf16_u16 expects int/float (non-bool), got {val!r}")
    fval = float(val)
    if math.isnan(fval):
        u32 = struct.unpack("<I", struct.pack("<f", fval))[0]
        return ((u32 >> 16) & 0xFFFF) | 0x0040
    if math.isinf(fval):
        return 0x7F80 if fval > 0.0 else 0xFF80
    try:
        raw_f32 = struct.pack("<f", fval)
    except OverflowError as exc:
        raise CodecError(f"Float value {val!r} overflows float32 range") from exc
    u32 = struct.unpack("<I", raw_f32)[0]
    rounding_bias = 0x7FFF + ((u32 >> 16) & 1)
    return ((u32 + rounding_bias) >> 16) & 0xFFFF


# ---------------------------------------------------------------------------
# 5. .vrs Replay Archive (VRS1) & Verifier — IC-7
# ---------------------------------------------------------------------------

@dataclass(frozen=True)
class VrsPly:
    direction: int
    spawn_cell: int
    spawn_val_is4: int
    reserved: int = 0

    def pack_u16(self) -> int:
        if not _is_strict_int(self.direction) or self.direction not in (0, 1, 2, 3):
            raise CodecError(f"Invalid ply direction {self.direction!r}")
        if not _is_strict_int(self.spawn_cell) or not (0 <= self.spawn_cell <= 15):
            raise CodecError(f"Invalid ply spawn_cell {self.spawn_cell!r}")
        if not _is_strict_int(self.spawn_val_is4) or self.spawn_val_is4 not in (0, 1):
            raise CodecError(f"Invalid ply spawn_val_is4 {self.spawn_val_is4!r}")
        if not _is_strict_int(self.reserved) or self.reserved != 0:
            raise CodecError(f"Invalid ply reserved bits {self.reserved!r}")
        return self.direction | (self.spawn_cell << 2) | (self.spawn_val_is4 << 6)

    @classmethod
    def from_u16(cls, w: int) -> "VrsPly":
        return cls(
            direction=w & 0x3,
            spawn_cell=(w >> 2) & 0xF,
            spawn_val_is4=(w >> 6) & 0x1,
            reserved=(w >> 7) & 0x1FF,
        )


@dataclass(frozen=True)
class VrsGame:
    seed: int
    init_b0: int
    final_score: int
    max_tile: int
    plies: tuple[VrsPly, ...]
    crc32: int | None = None


@dataclass(frozen=True)
class Vrs1FileHeader:
    version: int
    num_games: int
    p4_numer: int
    p4_denom: int
    index_offset: int


@dataclass(frozen=True)
class VrsGameHeader:
    index: int
    byte_offset: int
    seed: int
    init_b0: int
    final_score: int
    max_tile: int
    num_plies: int
    crc32: int


@dataclass(frozen=True)
class VrsArchive:
    version: int
    p4_numer: int
    p4_denom: int
    index_offset: int
    games: tuple[VrsGame, ...]
    game_offsets: tuple[int, ...]


@dataclass(frozen=True)
class VrsVerificationReport:
    num_games: int
    reached_32768: int
    reached_65536: int
    mean_score: float
    total_plies: int


def pack_vrs1(
    games: Sequence[VrsGame],
    *,
    p4_numer: int = 6554,
    p4_denom: int = 65536,
    crc_include_header: bool = False,
) -> bytes:
    """Serialize games into a VRS1 archive with trailing u64 index table."""
    p4_numer = _require_uint(p4_numer, 32, "VRS1 p4_numer")
    p4_denom = _require_uint(p4_denom, 32, "VRS1 p4_denom")
    if p4_denom <= 0 or abs((p4_numer / p4_denom) - 0.1) >= 1e-4:
        raise CodecError(f"Invalid VRS1 p4={p4_numer}/{p4_denom} (must be ~0.1)")
    _require_uint(len(games), 64, "VRS1 num_games")

    body = bytearray()
    offsets: list[int] = []
    cur = VRS1_FILE_STRUCT.size

    for gi, g in enumerate(games):
        if not isinstance(g, VrsGame):
            raise CodecError(f"VRS1 game {gi} must be VrsGame, got {g!r}")
        seed = _require_uint(g.seed, 64, f"VRS1 game {gi} seed")
        init_b0 = _require_uint(g.init_b0, 64, f"VRS1 game {gi} init_b0")
        final_score = _require_uint(g.final_score, 64, f"VRS1 game {gi} final_score")
        max_tile = _require_uint(g.max_tile, 32, f"VRS1 game {gi} max_tile")
        num_plies = _require_uint(len(g.plies), 32, f"VRS1 game {gi} num_plies")
        _require_uint(cur, 64, f"VRS1 game {gi} offset")
        offsets.append(cur)
        ply_words = []
        for pi, p in enumerate(g.plies):
            if not isinstance(p, VrsPly):
                raise CodecError(f"VRS1 game {gi} ply {pi} must be VrsPly, got {p!r}")
            ply_words.append(p.pack_u16())
        rec_bytes = struct.pack(f"<{num_plies}H", *ply_words) if ply_words else b""
        hdr_wo_crc = VRS1_GAME_WO_CRC_STRUCT.pack(
            seed, init_b0, final_score, max_tile, num_plies
        )
        if g.crc32 is not None:
            crc = _require_uint(g.crc32, 32, f"VRS1 game {gi} crc32")
        elif crc_include_header:
            crc = zlib.crc32(hdr_wo_crc + rec_bytes) & 0xFFFFFFFF
        else:
            crc = zlib.crc32(rec_bytes) & 0xFFFFFFFF
        body.extend(hdr_wo_crc)
        body.extend(struct.pack("<I", crc))
        body.extend(rec_bytes)
        cur += VRS1_GAME_STRUCT.size + len(rec_bytes)

    index_offset = _require_uint(cur, 64, "VRS1 index_offset")
    index_bytes = struct.pack(f"<{len(offsets)}Q", *offsets) if offsets else b""
    file_hdr = VRS1_FILE_STRUCT.pack(
        MAGIC_VRS1, 1, len(games), p4_numer, p4_denom, index_offset
    )
    return file_hdr + bytes(body) + index_bytes


def unpack_vrs1(data: bytes) -> VrsArchive:
    """Parse VRS1 header, per-game headers + CRC32 + ply records, and index table."""
    if len(data) < VRS1_FILE_STRUCT.size:
        raise CodecError(f"VRS1 truncated header: {len(data)} < {VRS1_FILE_STRUCT.size}")
    magic, version, num_games, p4_numer, p4_denom, index_offset = VRS1_FILE_STRUCT.unpack_from(
        data, 0
    )
    if magic != MAGIC_VRS1:
        raise CodecError(f"Bad VRS1 magic: 0x{magic:08X} (expected 0x{MAGIC_VRS1:08X})")
    if version != 1:
        raise CodecError(f"Unsupported VRS1 version={version} (expected 1)")
    if p4_denom <= 0 or abs((p4_numer / p4_denom) - 0.1) >= 1e-4:
        raise CodecError(f"Invalid VRS1 p4={p4_numer}/{p4_denom}")

    if num_games == 0:
        if index_offset not in (0, VRS1_FILE_STRUCT.size) or len(data) != VRS1_FILE_STRUCT.size:
            raise CodecError(
                f"Invalid empty VRS1 index_offset={index_offset}, len={len(data)}"
            )
        return VrsArchive(
            version=version,
            p4_numer=p4_numer,
            p4_denom=p4_denom,
            index_offset=index_offset,
            games=(),
            game_offsets=(),
        )

    expected_total = index_offset + 8 * num_games
    if index_offset < VRS1_FILE_STRUCT.size or len(data) != expected_total:
        raise CodecError(
            f"VRS1 index_offset={index_offset} inconsistent with len={len(data)} for {num_games} games"
        )
    idx_offsets = struct.unpack_from(f"<{num_games}Q", data, index_offset)

    games: list[VrsGame] = []
    actual_offsets: list[int] = []
    cur = VRS1_FILE_STRUCT.size

    for gi in range(num_games):
        if cur + VRS1_GAME_STRUCT.size > index_offset:
            raise CodecError(f"VRS1 game {gi} header exceeds index_offset={index_offset}")
        actual_offsets.append(cur)
        if idx_offsets[gi] != cur:
            raise CodecError(f"VRS1 game {gi} index offset {idx_offsets[gi]} != actual {cur}")

        seed, init_b0, final_score, max_tile, num_plies, crc32 = VRS1_GAME_STRUCT.unpack_from(
            data, cur
        )
        rec_start = cur + VRS1_GAME_STRUCT.size
        rec_end = rec_start + 2 * num_plies
        if rec_end > index_offset:
            raise CodecError(f"VRS1 game {gi} plies exceed index_offset={index_offset}")
        rec_bytes = data[rec_start:rec_end]
        hdr_wo_crc = data[cur : cur + VRS1_GAME_WO_CRC_STRUCT.size]

        crc_rec = zlib.crc32(rec_bytes) & 0xFFFFFFFF
        crc_both = zlib.crc32(hdr_wo_crc + rec_bytes) & 0xFFFFFFFF
        if crc32 not in (crc_rec, crc_both):
            raise CodecError(
                f"VRS1 game {gi} CRC32 mismatch: stored=0x{crc32:08X}, "
                f"rec=0x{crc_rec:08X}, hdr+rec=0x{crc_both:08X}"
            )

        words = struct.unpack_from(f"<{num_plies}H", data, rec_start) if num_plies else ()
        plies = tuple(VrsPly.from_u16(w) for w in words)
        for pi, p in enumerate(plies):
            if p.reserved != 0:
                raise CodecError(f"VRS1 game {gi} ply {pi} has non-zero reserved bits {p.reserved}")

        games.append(
            VrsGame(
                seed=seed,
                init_b0=init_b0,
                final_score=final_score,
                max_tile=max_tile,
                plies=plies,
                crc32=crc32,
            )
        )
        cur = rec_end

    if cur != index_offset:
        raise CodecError(f"VRS1 game stream ended at {cur} != index_offset {index_offset}")

    return VrsArchive(
        version=version,
        p4_numer=p4_numer,
        p4_denom=p4_denom,
        index_offset=index_offset,
        games=tuple(games),
        game_offsets=tuple(actual_offsets),
    )


def _validate_vrs1_file_header_fields(
    magic: int,
    version: int,
    num_games: int,
    p4_numer: int,
    p4_denom: int,
    index_offset: int,
    total_len: int,
) -> Vrs1FileHeader:
    if magic != MAGIC_VRS1:
        raise CodecError(f"Bad VRS1 magic: 0x{magic:08X} (expected 0x{MAGIC_VRS1:08X})")
    if version != 1:
        raise CodecError(f"Unsupported VRS1 version={version} (expected 1)")
    if p4_denom <= 0 or abs((p4_numer / p4_denom) - 0.1) >= 1e-4:
        raise CodecError(f"Invalid VRS1 p4={p4_numer}/{p4_denom}")
    if num_games == 0:
        if index_offset not in (0, VRS1_FILE_STRUCT.size) or total_len != VRS1_FILE_STRUCT.size:
            raise CodecError(
                f"Invalid empty VRS1 index_offset={index_offset}, len={total_len}"
            )
    else:
        expected_total = index_offset + 8 * num_games
        if index_offset < VRS1_FILE_STRUCT.size + VRS1_GAME_STRUCT.size or total_len != expected_total:
            raise CodecError(
                f"VRS1 index_offset={index_offset} inconsistent with len={total_len} for {num_games} games"
            )
    return Vrs1FileHeader(
        version=version,
        num_games=num_games,
        p4_numer=p4_numer,
        p4_denom=p4_denom,
        index_offset=index_offset,
    )


def _read_and_validate_vrs1_index(
    f,
    hdr: Vrs1FileHeader,
) -> tuple[int, ...]:
    if hdr.num_games == 0:
        return ()
    f.seek(hdr.index_offset)
    idx_bytes = f.read(8 * hdr.num_games)
    if len(idx_bytes) != 8 * hdr.num_games:
        raise CodecError(f"VRS1 truncated index table ({len(idx_bytes)} < {8 * hdr.num_games})")
    offsets = struct.unpack(f"<{hdr.num_games}Q", idx_bytes)
    if offsets[0] != VRS1_FILE_STRUCT.size:
        raise CodecError(
            f"VRS1 game 0 index offset {offsets[0]} != {VRS1_FILE_STRUCT.size}"
        )
    if offsets[-1] + VRS1_GAME_STRUCT.size > hdr.index_offset:
        raise CodecError(
            f"VRS1 last game offset {offsets[-1]} exceeds index_offset={hdr.index_offset}"
        )
    for gi in range(1, hdr.num_games):
        if offsets[gi] < offsets[gi - 1] + VRS1_GAME_STRUCT.size:
            raise CodecError(
                f"VRS1 non-monotonic/overlapping offset at game {gi}: "
                f"{offsets[gi]} < {offsets[gi - 1]} + {VRS1_GAME_STRUCT.size}"
            )
    return offsets


def _select_vrs1_indices(
    num_games: int,
    indices: Iterable[int] | None,
    limit: int | None,
) -> list[int]:
    if limit is not None and (not _is_strict_int(limit) or limit < 0):
        raise CodecError(f"VRS1 limit must be >= 0 int or None, got {limit!r}")
    if indices is None:
        count = num_games if limit is None else min(num_games, limit)
        return list(range(count))
    selected: list[int] = []
    for gi in indices:
        if not _is_strict_int(gi) or gi < 0 or gi >= num_games:
            raise CodecError(f"VRS1 game index {gi!r} out of range 0..{num_games - 1}")
        selected.append(gi)
        if limit is not None and len(selected) >= limit:
            break
    return selected


def _verify_single_vrs_game(
    gi: int,
    g: VrsGame,
    p4_numer: int,
    p4_denom: int,
    *,
    require_terminal: bool,
    verify_wyrand: bool,
) -> int:
    board = o2048.u64_to_board16(g.init_b0)
    score = 0
    rng = None
    if verify_wyrand:
        b0_expected, rng = o2048.new_game_wyrand(g.seed)
        if b0_expected != g.init_b0:
            raise CodecError(
                f"VRS1 game {gi} init_b0 0x{g.init_b0:016X} != wyrand(seed={g.seed}) 0x{b0_expected:016X}"
            )

    for pi, ply in enumerate(g.plies):
        if ply.reserved != 0:
            raise CodecError(f"VRS1 game {gi} ply {pi} non-zero reserved={ply.reserved}")
        nb, merge_score, is_legal = o2048.move(board, ply.direction, max_exp_cap=None)
        if not is_legal:
            raise CodecError(f"VRS1 game {gi} ply {pi}: illegal move dir={ply.direction}")
        score += merge_score

        if nb[ply.spawn_cell] != 0:
            raise CodecError(
                f"VRS1 game {gi} ply {pi}: spawn_cell={ply.spawn_cell} is occupied (exp={nb[ply.spawn_cell]})"
            )
        spawn_exp = 2 if ply.spawn_val_is4 else 1

        if rng is not None:
            empties = o2048.empty_cells(nb)
            r = rng.next_u64()
            k = ((r >> 32) * len(empties)) >> 32
            exp_cell = empties[k]
            exp_tile = 2 if ((r & 0xFFFF) * p4_denom) < (p4_numer * 65536) else 1
            if ply.spawn_cell != exp_cell or spawn_exp != exp_tile:
                raise CodecError(
                    f"VRS1 game {gi} ply {pi}: wyrand spawn ({exp_cell}, exp={exp_tile}) "
                    f"!= recorded ({ply.spawn_cell}, exp={spawn_exp})"
                )

        cells = list(nb)
        cells[ply.spawn_cell] = spawn_exp
        board = tuple(cells)

    if require_terminal and not o2048.is_terminal(board, max_exp_cap=None):
        raise CodecError(f"VRS1 game {gi} ended in non-terminal board")
    if score != g.final_score:
        raise CodecError(f"VRS1 game {gi} score mismatch: replayed={score} != header={g.final_score}")
    actual_max_tile = o2048.max_tile(board)
    if actual_max_tile != g.max_tile:
        raise CodecError(
            f"VRS1 game {gi} max_tile mismatch: replayed={actual_max_tile} != header={g.max_tile}"
        )
    return actual_max_tile


def read_vrs1_header(path: str | Path) -> Vrs1FileHeader:
    """Read and validate only the 32-byte VRS1 file header against file size."""
    p = Path(path)
    fsize = p.stat().st_size
    if fsize < VRS1_FILE_STRUCT.size:
        raise CodecError(f"{p}: VRS1 truncated header: {fsize} < {VRS1_FILE_STRUCT.size}")
    with p.open("rb") as f:
        magic, version, num_games, p4_numer, p4_denom, index_offset = VRS1_FILE_STRUCT.unpack(
            f.read(VRS1_FILE_STRUCT.size)
        )
    return _validate_vrs1_file_header_fields(
        magic, version, num_games, p4_numer, p4_denom, index_offset, fsize
    )


def iter_vrs1_headers(
    path: str | Path,
    *,
    indices: Iterable[int] | None = None,
    limit: int | None = None,
) -> Iterator[VrsGameHeader]:
    """Stream validated 36-byte VrsGameHeader records without loading ply arrays into RAM."""
    p = Path(path)
    fsize = p.stat().st_size
    if fsize < VRS1_FILE_STRUCT.size:
        raise CodecError(f"{p}: VRS1 truncated header: {fsize} < {VRS1_FILE_STRUCT.size}")
    with p.open("rb") as f:
        magic, version, num_games, p4_numer, p4_denom, index_offset = VRS1_FILE_STRUCT.unpack(
            f.read(VRS1_FILE_STRUCT.size)
        )
        hdr = _validate_vrs1_file_header_fields(
            magic, version, num_games, p4_numer, p4_denom, index_offset, fsize
        )
        offsets = _read_and_validate_vrs1_index(f, hdr)
        selected = _select_vrs1_indices(hdr.num_games, indices, limit)
        for gi in selected:
            off = offsets[gi]
            next_off = offsets[gi + 1] if gi + 1 < hdr.num_games else hdr.index_offset
            f.seek(off)
            raw_hdr = f.read(VRS1_GAME_STRUCT.size)
            if len(raw_hdr) != VRS1_GAME_STRUCT.size:
                raise CodecError(f"{p}: short read on game {gi} header at {off}")
            seed, init_b0, final_score, max_tile, num_plies, crc32 = VRS1_GAME_STRUCT.unpack(
                raw_hdr
            )
            rec_end = off + VRS1_GAME_STRUCT.size + 2 * num_plies
            if rec_end != next_off:
                raise CodecError(
                    f"{p}: game {gi} end {rec_end} != next offset {next_off} (num_plies={num_plies})"
                )
            yield VrsGameHeader(
                index=gi,
                byte_offset=off,
                seed=seed,
                init_b0=init_b0,
                final_score=final_score,
                max_tile=max_tile,
                num_plies=num_plies,
                crc32=crc32,
            )


def inspect_vrs1_headers(
    path: str | Path,
    *,
    limit: int | None = None,
) -> tuple[Vrs1FileHeader, tuple[VrsGameHeader, ...]]:
    """Return (Vrs1FileHeader, tuple[VrsGameHeader, ...]) using bounded O(num_games) memory."""
    fhdr = read_vrs1_header(path)
    ghdrs = tuple(iter_vrs1_headers(path, limit=limit))
    return fhdr, ghdrs


def iter_vrs1_games(
    path: str | Path,
    *,
    indices: Iterable[int] | None = None,
    limit: int | None = None,
    verify_crc: bool = True,
    decode_plies: bool = True,
    verify_replay: bool = False,
    require_terminal: bool = True,
    verify_wyrand: bool = False,
) -> Iterator[VrsGame]:
    """Stream VrsGame records one-by-one from disk in O(1 game) RAM."""
    p = Path(path)
    fsize = p.stat().st_size
    if fsize < VRS1_FILE_STRUCT.size:
        raise CodecError(f"{p}: VRS1 truncated header: {fsize} < {VRS1_FILE_STRUCT.size}")
    with p.open("rb") as f:
        magic, version, num_games, p4_numer, p4_denom, index_offset = VRS1_FILE_STRUCT.unpack(
            f.read(VRS1_FILE_STRUCT.size)
        )
        hdr = _validate_vrs1_file_header_fields(
            magic, version, num_games, p4_numer, p4_denom, index_offset, fsize
        )
        offsets = _read_and_validate_vrs1_index(f, hdr)
        selected = _select_vrs1_indices(hdr.num_games, indices, limit)
        need_records = verify_crc or decode_plies or verify_replay or verify_wyrand
        need_plies = decode_plies or verify_replay or verify_wyrand

        for gi in selected:
            off = offsets[gi]
            next_off = offsets[gi + 1] if gi + 1 < hdr.num_games else hdr.index_offset
            f.seek(off)
            raw_hdr = f.read(VRS1_GAME_STRUCT.size)
            if len(raw_hdr) != VRS1_GAME_STRUCT.size:
                raise CodecError(f"{p}: short read on game {gi} header at {off}")
            seed, init_b0, final_score, max_tile, num_plies, crc32 = VRS1_GAME_STRUCT.unpack(
                raw_hdr
            )
            rec_end = off + VRS1_GAME_STRUCT.size + 2 * num_plies
            if rec_end != next_off:
                raise CodecError(
                    f"{p}: game {gi} end {rec_end} != next offset {next_off} (num_plies={num_plies})"
                )

            rec_bytes = b""
            if need_records:
                rec_bytes = f.read(2 * num_plies)
                if len(rec_bytes) != 2 * num_plies:
                    raise CodecError(f"{p}: game {gi} truncated ply records")

            if verify_crc:
                hdr_wo_crc = raw_hdr[: VRS1_GAME_WO_CRC_STRUCT.size]
                crc_rec = zlib.crc32(rec_bytes) & 0xFFFFFFFF
                crc_both = zlib.crc32(hdr_wo_crc + rec_bytes) & 0xFFFFFFFF
                if crc32 not in (crc_rec, crc_both):
                    raise CodecError(
                        f"VRS1 game {gi} CRC32 mismatch: stored=0x{crc32:08X}, "
                        f"rec=0x{crc_rec:08X}, hdr+rec=0x{crc_both:08X}"
                    )

            plies: tuple[VrsPly, ...] = ()
            if need_plies:
                words = struct.unpack(f"<{num_plies}H", rec_bytes) if num_plies else ()
                plies = tuple(VrsPly.from_u16(w) for w in words)
                for pi, ply in enumerate(plies):
                    if ply.reserved != 0:
                        raise CodecError(
                            f"VRS1 game {gi} ply {pi} has non-zero reserved bits {ply.reserved}"
                        )

            game_obj = VrsGame(
                seed=seed,
                init_b0=init_b0,
                final_score=final_score,
                max_tile=max_tile,
                plies=plies,
                crc32=crc32,
            )
            if verify_replay or verify_wyrand:
                _verify_single_vrs_game(
                    gi,
                    game_obj,
                    hdr.p4_numer,
                    hdr.p4_denom,
                    require_terminal=require_terminal,
                    verify_wyrand=verify_wyrand,
                )

            yield VrsGame(
                seed=seed,
                init_b0=init_b0,
                final_score=final_score,
                max_tile=max_tile,
                plies=plies if decode_plies else (),
                crc32=crc32,
            )


def verify_vrs_archive(
    source: VrsArchive | bytes | str | Path,
    *,
    require_terminal: bool = True,
    verify_wyrand: bool = False,
) -> VrsVerificationReport:
    """Independently replay and verify every game in a VRS1 archive against oracle_2048."""
    reached_32k = 0
    reached_65k = 0
    total_score_all = 0
    total_plies = 0
    n = 0

    if isinstance(source, (str, Path)):
        fhdr = read_vrs1_header(source)
        for gi, g in enumerate(
            iter_vrs1_games(
                source,
                verify_crc=True,
                decode_plies=True,
                verify_replay=True,
                require_terminal=require_terminal,
                verify_wyrand=verify_wyrand,
            )
        ):
            n += 1
            if g.max_tile >= 32768:
                reached_32k += 1
            if g.max_tile >= 65536:
                reached_65k += 1
            total_score_all += g.final_score
            total_plies += len(g.plies)
        mean_score = (total_score_all / n) if n > 0 else 0.0
        return VrsVerificationReport(
            num_games=n,
            reached_32768=reached_32k,
            reached_65536=reached_65k,
            mean_score=mean_score,
            total_plies=total_plies,
        )

    if isinstance(source, (bytes, bytearray)):
        archive = unpack_vrs1(bytes(source))
    else:
        archive = source

    if archive.p4_denom <= 0 or archive.p4_numer < 0 or archive.p4_numer > archive.p4_denom:
        raise CodecError(f"Invalid VRS1 p4={archive.p4_numer}/{archive.p4_denom}")

    for gi, g in enumerate(archive.games):
        actual_max_tile = _verify_single_vrs_game(
            gi,
            g,
            archive.p4_numer,
            archive.p4_denom,
            require_terminal=require_terminal,
            verify_wyrand=verify_wyrand,
        )
        if actual_max_tile >= 32768:
            reached_32k += 1
        if actual_max_tile >= 65536:
            reached_65k += 1
        total_score_all += g.final_score
        total_plies += len(g.plies)

    n = len(archive.games)
    mean_score = (total_score_all / n) if n > 0 else 0.0
    return VrsVerificationReport(
        num_games=n,
        reached_32768=reached_32k,
        reached_65536=reached_65k,
        mean_score=mean_score,
        total_plies=total_plies,
    )
