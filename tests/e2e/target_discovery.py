"""Target and artifact discovery for Alfayn-Omega E2E tests (Python 3.12 stdlib only)."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from dataclasses import asdict, dataclass
from pathlib import Path

DEFAULT_TORCH_PYTHON = Path("/home/amipo/workspace/t2i/.venv/bin/python")
DEFAULT_DISK2_ROOT = Path("/mnt/steamlibrary/alfayn_rg")

REQUIRED_ANON_TABLES = (
    "free7-64",
    "free8-64",
    "free7-128",
    "free8-128",
    "free9-256",
)

REQUIRED_RUST_BINS = (
    "blk_gpu",
    "fibre_rg",
    "pack_syndrome",
    "play_omega",
)

REQUIRED_PYTHON_MODULES = (
    "alfayn2/sym_ngp_v2.py",
    "alfayn2/train_colehopf_fvi.py",
    "alfayn2/mivat_eval.py",
)

REQUIRED_WEIGHTS = (
    "weights/rg32k_syndrome.sro",
    "weights/rg32k_frontiers.vht2",
    "weights/carry16_24.sro",
    "weights/rg65k_k9_waveguide.sro",
    "weights/symngp_v2_colehopf.bf16",
)

EXPECTED_U64_FIXTURES = (
    "out/d8_late_30720.u64",
    "out/d8_late_31744.u64",
    "out/d8_late_32256.u64",
    "out/d8_late_32512.u64",
    "out/f94_late_32256.u64",
)


@dataclass(frozen=True)
class TargetStatus:
    name: str
    path: str
    exists: bool
    executable: bool = False
    detail: str = ""


@dataclass(frozen=True)
class TargetReport:
    repo_root: str
    disk2_root: str
    python_sys: str
    python_torch: str | None
    torch_available: bool
    rust_binaries: dict[str, TargetStatus]
    python_modules: dict[str, TargetStatus]
    weights: dict[str, TargetStatus]
    disk2_dirs: dict[str, TargetStatus]
    anon_tables: dict[str, TargetStatus]
    u64_fixtures: dict[str, TargetStatus]

    def to_dict(self) -> dict:
        return asdict(self)


def get_repo_root() -> Path:
    env_root = os.environ.get("ALFAYN_REPO_ROOT")
    if env_root:
        return Path(env_root).resolve()
    return Path(__file__).resolve().parents[2]


def get_disk2_root() -> Path:
    env_disk2 = os.environ.get("ALFAYN_DISK2_ROOT")
    if env_disk2:
        return Path(env_disk2)
    return DEFAULT_DISK2_ROOT


def find_torch_python() -> tuple[str | None, bool]:
    candidates: list[Path] = []
    env_py = os.environ.get("ALFAYN_TORCH_PYTHON")
    if env_py:
        candidates.append(Path(env_py))
    candidates.append(DEFAULT_TORCH_PYTHON)
    candidates.append(Path(sys.executable))

    for cand in candidates:
        if cand.is_file() and os.access(cand, os.X_OK):
            try:
                proc = subprocess.run(
                    [str(cand), "-c", "import torch; print(torch.__version__)"],
                    capture_output=True,
                    text=True,
                    timeout=10,
                    check=False,
                )
                if proc.returncode == 0:
                    return str(cand), True
            except (OSError, subprocess.SubprocessError):
                continue
    return (str(DEFAULT_TORCH_PYTHON) if DEFAULT_TORCH_PYTHON.is_file() else None), False


def discover_targets(*, probe_torch: bool = False) -> TargetReport:
    """Discover workspace targets, binaries, weights, disk2 paths, and fixtures."""
    repo_root = get_repo_root()
    disk2_root = get_disk2_root()

    sys_py = shutil.which("python3") or sys.executable
    if probe_torch:
        torch_py, torch_ok = find_torch_python()
    else:
        env_py = os.environ.get("ALFAYN_TORCH_PYTHON")
        if env_py:
            cand = Path(env_py)
            torch_py = str(cand)
            torch_ok = cand.is_file() and os.access(cand, os.X_OK)
        else:
            torch_py = (
                str(DEFAULT_TORCH_PYTHON)
                if DEFAULT_TORCH_PYTHON.is_file() and os.access(DEFAULT_TORCH_PYTHON, os.X_OK)
                else None
            )
            torch_ok = torch_py is not None

    rust_bins: dict[str, TargetStatus] = {}
    for name in REQUIRED_RUST_BINS:
        p = repo_root / "target" / "release" / name
        rust_bins[name] = TargetStatus(
            name=name,
            path=str(p),
            exists=p.is_file(),
            executable=p.is_file() and os.access(p, os.X_OK),
        )

    py_mods: dict[str, TargetStatus] = {}
    for rel in REQUIRED_PYTHON_MODULES:
        p = repo_root / rel
        py_mods[rel] = TargetStatus(name=rel, path=str(p), exists=p.is_file())

    weights: dict[str, TargetStatus] = {}
    for rel in REQUIRED_WEIGHTS:
        p = repo_root / rel
        size = p.stat().st_size if p.is_file() else 0
        weights[rel] = TargetStatus(
            name=rel,
            path=str(p),
            exists=p.is_file() and size > 0,
            detail=f"{size} bytes" if p.is_file() else "missing",
        )

    disk2_dirs: dict[str, TargetStatus] = {}
    for sub in ("anon", "rungs", "checkpoints", "replays"):
        p = disk2_root / sub
        disk2_dirs[sub] = TargetStatus(name=sub, path=str(p), exists=p.is_dir())

    anon_tables: dict[str, TargetStatus] = {}
    for tbl in REQUIRED_ANON_TABLES:
        d = disk2_root / "anon" / tbl
        meta = d / "meta.txt"
        has_u = d.is_dir() and any(d.glob("U*.bin"))
        anon_tables[tbl] = TargetStatus(
            name=tbl,
            path=str(d),
            exists=meta.is_file() and has_u,
            detail="ready" if (meta.is_file() and has_u) else "missing meta.txt or U*.bin",
        )

    u64_fixtures: dict[str, TargetStatus] = {}
    for rel in EXPECTED_U64_FIXTURES:
        p = repo_root / rel
        size = p.stat().st_size if p.is_file() else 0
        u64_fixtures[rel] = TargetStatus(
            name=rel,
            path=str(p),
            exists=p.is_file() and size > 0 and size % 8 == 0,
            detail=f"{size // 8} boards" if p.is_file() and size % 8 == 0 else "missing/invalid",
        )

    return TargetReport(
        repo_root=str(repo_root),
        disk2_root=str(disk2_root),
        python_sys=sys_py,
        python_torch=torch_py,
        torch_available=torch_ok,
        rust_binaries=rust_bins,
        python_modules=py_mods,
        weights=weights,
        disk2_dirs=disk2_dirs,
        anon_tables=anon_tables,
        u64_fixtures=u64_fixtures,
    )


def missing_full_targets(
    report: TargetReport | None = None,
    *,
    tier: str = "all",
    probe_torch: bool = True,
) -> list[str]:
    """Return list of missing targets/artifacts required for `--mode full`."""
    rep = report or discover_targets(probe_torch=probe_torch)
    missing: list[str] = []

    for name, st in rep.rust_binaries.items():
        if not (st.exists and st.executable):
            missing.append(f"rust_bin:{name} ({st.path})")

    for rel, st in rep.python_modules.items():
        if not st.exists:
            missing.append(f"python_module:{rel} ({st.path})")

    if not rep.torch_available:
        missing.append(f"python_torch:{rep.python_torch or DEFAULT_TORCH_PYTHON}")

    for rel, st in rep.weights.items():
        if not st.exists:
            missing.append(f"weight:{rel} ({st.path})")

    for sub, st in rep.disk2_dirs.items():
        if not st.exists:
            missing.append(f"disk2_dir:{sub} ({st.path})")

    for tbl, st in rep.anon_tables.items():
        if not st.exists:
            missing.append(f"anon_table:{tbl} ({st.path})")

    # Tier 4 additionally depends on existing u64 board fixtures
    if tier in ("4", "all"):
        for rel, st in rep.u64_fixtures.items():
            if not st.exists:
                missing.append(f"u64_fixture:{rel} ({st.path})")

    return missing
