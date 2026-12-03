#!/usr/bin/env python3
"""Unified World-Record Certification & Deep Forensic Suite for Alfayn-48 VRS1 Archives.

Runs in one pass (<60 MB RAM):
  1. Independent Rust `play_omega --verify-vrs` legality & score check.
  2. Exact headline metrics + 95% Wilson CIs + margins vs. all 3 standing WRs (87.67%, 8.93%, 785,398).
  3. Exact P(reach 32,512) x P(32K | 32,512) factorization, wall-shatter detector, and Row-A vs Row-B adoption.
  4. Full conditional milestone ladder (Start -> 16K -> 32K -> 48K -> 56K -> 60K -> 62K -> 63K -> 64K -> 65536 -> 81K -> 98K).
  5. Optional JSON summary output & strict ALL-3-WR-BEATEN certification flag.
"""
from __future__ import annotations

import argparse
import json
import math
import statistics
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO))
from tests.e2e import binary_codecs as codecs, oracle_2048 as o2048
from alfayn2.inspect_rowb_adoption import classify_row_ab, is_wall_shatter

WR_P32 = 87.67
WR_P65 = 8.93
WR_SCORE = 785398.0


def wilson_ci(k: int, n: int, z: float = 1.96) -> tuple[float, float]:
    if n == 0:
        return (0.0, 0.0)
    p = k / n
    den = 1.0 + z * z / n
    ctr = (p + z * z / (2 * n)) / den
    rad = z * math.sqrt((p * (1 - p) + z * z / (4 * n)) / n) / den
    return (100.0 * max(0.0, ctr - rad), 100.0 * min(1.0, ctr + rad))


def run_bundle(vrs_path: Path, verify_rust: bool = True, json_out: Path | None = None) -> dict:
    rust_ok = None
    if verify_rust:
        bin_p = REPO / "target" / "release" / "play_omega"
        if bin_p.is_file():
            r = subprocess.run([str(bin_p), "--verify-vrs", str(vrs_path)], capture_output=True, text=True)
            rust_ok = (r.returncode == 0)
            if not rust_ok:
                print(f"[FAIL] play_omega --verify-vrs failed:\n{r.stdout}\n{r.stderr}", file=sys.stderr)
                sys.exit(2)

    rungs = [
        ("16K", 16384), ("24K", 24576), ("28K", 28672), ("30.7K", 30720),
        ("31.7K", 31744), ("32.2K", 32256), ("32.5K", 32512), ("32K", 32768),
        ("48K", 49152), ("56K", 57344), ("60K", 61440), ("62K", 63488),
        ("63K", 64512), ("64K", 65024), ("K9", 65408), ("65536", 65536), ("81K", 81920), ("98K", 98304),
    ]
    rung_cnt = {name: 0 for name, _ in rungs}
    n = 0
    scores: list[int] = []
    p4_cnt = 0
    ply_cnt = 0
    reach_32512 = 0
    win_32k = 0
    win_65k = 0
    death_ge325 = 0
    shatter_ge325 = 0
    ab_counts: dict[str, list[int]] = {}
    ab7_counts: dict[str, list[int]] = {}
    winners_65k: list[dict] = []

    for gi, g in enumerate(codecs.iter_vrs1_games(vrs_path)):
        n += 1
        b = list(o2048.u64_to_board16(g.init_b0))
        max_s = sum((1 << e) for e in b if e)
        max_e = max(b)
        reached_32512_pre = False
        first_ab = None
        first_ab7 = None

        for ply in g.plies:
            ply_cnt += 1
            if ply.spawn_val_is4:
                p4_cnt += 1
            nb, _, _ = o2048.move(b, ply.direction)
            b = list(nb)
            b[ply.spawn_cell] = 2 if ply.spawn_val_is4 else 1
            s = sum((1 << e) for e in b if e)
            me = max(b)
            if s > max_s:
                max_s = s
            if me > max_e:
                max_e = me
            if max_e == 14 and s >= 32512:
                reached_32512_pre = True
                if first_ab7 is None:
                    lbl7 = classify_row_ab(b)
                    if lbl7 in ("DPDF-7-RowA", "DPDF-7-RowB", "Snake-7-RowA", "Snake-7-RowB"):
                        first_ab7 = lbl7
            if first_ab is None and max_e == 14 and s >= 32640:
                lbl = classify_row_ab(b)
                if lbl in ("DPDF-RowA", "DPDF-RowB", "Snake-RowA", "Snake-RowB"):
                    first_ab = lbl

        scores.append(g.final_score)
        w32 = max_e >= 15
        w65 = max_e >= 16
        if reached_32512_pre or w32:
            reach_32512 += 1
        if w32:
            win_32k += 1
        elif reached_32512_pre:
            death_ge325 += 1
            if is_wall_shatter(b):
                shatter_ge325 += 1
        if w65:
            win_65k += 1
            winners_65k.append({"game": gi, "seed": g.seed, "score": g.final_score, "max_sum": max_s, "plies": len(g.plies)})
        if reached_32512_pre:
            k = first_ab or "Other/Dynamic"
            ab_counts.setdefault(k, [0, 0])
            ab_counts[k][0] += 1
            if w32:
                ab_counts[k][1] += 1
            k7 = first_ab7 or "Other/6-tile"
            ab7_counts.setdefault(k7, [0, 0])
            ab7_counts[k7][0] += 1
            if w32:
                ab7_counts[k7][1] += 1

        for name, thr in rungs:
            if name == "32K":
                hit = w32
            elif name == "65536":
                hit = w65
            elif name == "16K":
                hit = max_e >= 14
            elif name in ("81K", "98K"):
                hit = w65 and max_s >= thr
            elif thr >= 49152:
                hit = w32 and (max_s >= thr or w65)
            else:
                hit = max_s >= thr or w32
            if hit:
                rung_cnt[name] += 1

    p32 = 100.0 * win_32k / max(1, n)
    p65 = 100.0 * win_65k / max(1, n)
    ci32 = wilson_ci(win_32k, n)
    ci65 = wilson_ci(win_65k, n)
    mean_s = statistics.fmean(scores) if scores else 0.0
    med_s = statistics.median(scores) if scores else 0.0
    max_sc = max(scores) if scores else 0
    se_s = (statistics.stdev(scores) / math.sqrt(n)) if n > 1 else 0.0
    p_reach = 100.0 * reach_32512 / max(1, n)
    p_cond = 100.0 * win_32k / max(1, reach_32512)
    emp_p4 = p4_cnt / max(1, ply_cnt)
    all3 = (p32 > WR_P32) and (p65 > WR_P65) and (mean_s > WR_SCORE)

    print(f"================ WR CERTIFICATION BUNDLE: {vrs_path.name} (N={n}) ================")
    print(f"  Rust --verify-vrs : {'PASS' if rust_ok else ('SKIPPED' if rust_ok is None else 'FAIL')} | empirical p4 = {emp_p4:.5f} ({p4_cnt:,}/{ply_cnt:,} plies)")
    print(f"  P(32,768)         : {p32:6.2f}% ({win_32k:3d}/{n})  95% CI [{ci32[0]:.2f}%, {ci32[1]:.2f}%]  (vs WR {WR_P32:.2f}%: {p32-WR_P32:+.2f} pp)")
    print(f"  P(65,536)         : {p65:6.2f}% ({win_65k:3d}/{n})  95% CI [{ci65[0]:.2f}%, {ci65[1]:.2f}%]  (vs WR {WR_P65:.2f}%: {p65-WR_P65:+.2f} pp)")
    print(f"  Mean Score        : {mean_s:10,.1f} +/- {1.96*se_s:,.1f} (med {med_s:,.0f}, max {max_sc:,})  (vs WR {WR_SCORE:,.0f}: {mean_s-WR_SCORE:+,.1f})")
    print(f"  Factorization     : P(reach 32.5K)={p_reach:.2f}% ({reach_32512}/{n}) x P(32K|32.5K)={p_cond:.2f}% ({win_32k}/{reach_32512}) | shatter={shatter_ge325}/{death_ge325}")
    print("  Row-A vs Row-B Pre-32K Adoption (7-tile S>=32,512):")
    for k in sorted(ab7_counts.keys()):
        tot, w = ab7_counts[k]
        print(f"    {k:14s}: {tot:3d} ({100.0*tot/max(1,reach_32512):5.1f}%) -> P(32K) = {100.0*w/max(1,tot):5.1f}% ({w}/{tot})")
    print("  Row-A vs Row-B Pre-32K Adoption (8-tile S>=32,640):")
    for k in sorted(ab_counts.keys()):
        tot, w = ab_counts[k]
        print(f"    {k:14s}: {tot:3d} ({100.0*tot/max(1,reach_32512):5.1f}%) -> P(32K) = {100.0*w/max(1,tot):5.1f}% ({w}/{tot})")
    print("  Conditional Survival Ladder:")
    prev = n
    for name, _ in rungs:
        c = rung_cnt[name]
        step = 100.0 * c / prev if prev > 0 else 0.0
        print(f"    {name:6s}: {c:4d}/{n} ({100.0*c/max(1,n):6.2f}%)  [step={step:6.2f}%]")
        prev = c
    print(f"  ALL 3 WORLD RECORDS BEATEN: {'YES!!!' if all3 else 'NOT YET'}")

    res = {
        "file": str(vrs_path), "n": n, "rust_verify": rust_ok,
        "p32": p32, "ci32": ci32, "win_32k": win_32k,
        "p65": p65, "ci65": ci65, "win_65k": win_65k,
        "mean_score": mean_s, "se_score": se_s, "median_score": med_s, "max_score": max_sc,
        "p_reach_32512": p_reach, "p_32k_given_32512": p_cond,
        "shatter_ge325": shatter_ge325, "death_ge325": death_ge325,
        "ab_counts": ab_counts, "rungs": rung_cnt, "winners_65k": winners_65k,
        "all_3_wr_beaten": all3,
    }
    if json_out:
        json_out.write_text(json.dumps(res, indent=2))
    return res


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("vrs", type=Path)
    ap.add_argument("--no-rust", action="store_true")
    ap.add_argument("--json-out", type=Path, default=None)
    args = ap.parse_args()
    run_bundle(args.vrs, verify_rust=not args.no_rust, json_out=args.json_out)
