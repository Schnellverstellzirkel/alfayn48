#!/usr/bin/env python3
"""Plot publication light-theme training convergence from sequential train_gpu CSV logs (TD1 + TD2 Anneal + optional PLY3)."""
import argparse
import csv
from pathlib import Path
import numpy as np
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt


def load_td_segments(paths: list[str], labels: list[str] | None = None, warmup_secs: float = 130.0):
    """Return list of (label, moves_B_arr, rate32_arr, steady_mean) per phase, skipping cold-start game-length ramp."""
    segments = []
    stage_breaks = []
    m_offset = 0.0
    for pi, path in enumerate(paths):
        runs = []
        cur = []
        prev_t = -1.0
        with open(path, "r") as f:
            for row in csv.reader(f):
                if not row or not row[0].strip().isdigit():
                    continue
                t = float(row[0])
                mv = float(row[1])
                if prev_t >= 0 and t < prev_t:
                    if cur:
                        runs.append(cur)
                    cur = []
                prev_t = t
                tot = float(row[10]) if len(row) > 10 else 0.0
                win = float(row[11]) if len(row) > 11 else 0.0
                cur.append((t, mv, tot, win))
        if cur:
            runs.append(cur)
        valid_runs = [r for r in runs if r[-1][1] >= 1e7]
        for ri, run in enumerate(valid_runs):
            lbl = labels[pi] if (labels and pi < len(labels)) else f"Stage {pi+1}"
            if (pi > 0 or ri > 0) and m_offset > 0:
                stage_breaks.append((m_offset / 1e9, lbl))
            seg_m, seg_r = [], []
            for t, mv, tot, win in run:
                if t >= warmup_secs and tot >= 2000 and win > 0:
                    seg_m.append((m_offset + mv) / 1e9)
                    seg_r.append(100.0 * win / tot)
            if seg_m:
                # Steady-state mean over final 40% of windows in this phase
                k_tail = max(5, int(0.4 * len(seg_r)))
                steady = float(np.mean(seg_r[-k_tail:]))
                segments.append((lbl, np.array(seg_m), np.array(seg_r), steady))
            m_offset += run[-1][1]
    return segments, stage_breaks, m_offset / 1e9


def load_ply3_csv(path: str):
    ts, mv, corr_pct, deaths_per_m = [], [], [], []
    prev_mv = None
    with open(path, "r") as f:
        for row in csv.reader(f):
            if not row or not row[0].strip().isdigit():
                continue
            cur_mv = float(row[1])
            if len(row) >= 15 and float(row[14]) > 0 and prev_mv is not None and cur_mv > prev_mv:
                dm = cur_mv - prev_mv
                ts.append(float(row[0]))
                mv.append(cur_mv / 1e6)
                corr_pct.append(100.0 * float(row[14]) / dm)
                deaths_per_m.append(float(row[13]) / (dm / 1e6))
            prev_mv = cur_mv
    return np.array(ts), np.array(mv), np.array(corr_pct), np.array(deaths_per_m)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("csvs", nargs="+", help="Sequential Plain-TD train_gpu CSV logs (e.g. td1.csv td2.csv)")
    ap.add_argument("--ply3", default=None, help="Optional PLY3 train_gpu CSV for Panel B alignment plot")
    ap.add_argument("--labels", nargs="*", default=None, help="Optional phase labels for Plain-TD CSVs")
    ap.add_argument("--title", default="Alfayn-48 16×6+4×8r Stepped-LR TD Convergence (Zero-Copy Exact Row-B VHT2 Boundary)")
    ap.add_argument("--out", default="/home/amipo/workspace/alfayn48/docs/figures_light/fig_stepped_lr_td_convergence.png")
    args = ap.parse_args()

    segments, breaks, total_b = load_td_segments(args.csvs, args.labels)
    if not segments:
        raise SystemExit("No valid Plain-TD POOLCROSS rows found in CSV(s)")

    has_p3 = args.ply3 is not None and Path(args.ply3).is_file()
    if has_p3:
        p3_t, p3_mv, p3_err, p3_deaths = load_ply3_csv(args.ply3)
        has_p3 = len(p3_t) >= 3

    if has_p3:
        fig, (ax, ax2) = plt.subplots(1, 2, figsize=(13.2, 4.6), dpi=220, facecolor="#FFFFFF",
                                      gridspec_kw={"width_ratios": [1.55, 1.0]})
    else:
        fig, ax = plt.subplots(figsize=(10.5, 4.6), dpi=220, facecolor="#FFFFFF")

    ax.set_facecolor("#FAFBFC")
    pal_raw = ["#93C5FD", "#6EE7B7", "#FCD34D"]
    pal_sm = ["#1D4ED8", "#047857", "#B45309"]
    all_r = np.concatenate([s[2] for s in segments])
    ymin = max(35.0, float(np.percentile(all_r, 1)) - 3.0)
    ymax = min(70.0, float(all_r.max()) + 4.0)

    for si, (lbl, smv, sr, steady) in enumerate(segments):
        c_raw = pal_raw[si % len(pal_raw)]
        c_sm = pal_sm[si % len(pal_sm)]
        ax.plot(smv, sr, color=c_raw, lw=1.15, alpha=0.80)
        if len(sr) >= 7:
            k = np.ones(7) / 7.0
            sm = np.convolve(sr, k, mode="valid")
            ax.plot(smv[3:-3], sm, color=c_sm, lw=2.4, label=f"{lbl} (steady {steady:.2f}%)")
        else:
            ax.plot(smv, sr, color=c_sm, lw=2.4, label=f"{lbl} (steady {steady:.2f}%)")
        # Draw steady-state plateau dashed segment over final 40% of this phase
        k_tail = max(5, int(0.4 * len(sr)))
        ax.hlines(steady, smv[-k_tail], smv[-1], colors=c_sm, linestyles=":", lw=1.6, alpha=0.9)
        ax.text(smv[-1] - 0.02 * total_b, steady + 0.65, f"{steady:.1f}%", ha="right", va="bottom",
                fontsize=8.6, fontweight="bold", color=c_sm)

    ax.set_ylim(ymin, ymax)
    for bx, blbl in breaks:
        ax.axvline(bx, color="#D97706", linestyle="--", lw=1.5, alpha=0.9)
        ax.text(bx + 0.015 * total_b, ymax - 0.7, f"LR Step → {blbl}", fontsize=8.4, color="#B45309", fontweight="bold", va="top")

    ax.set_xlabel("Cumulative 16K+ Training Moves (Billions)", fontsize=9.8, fontweight="bold", color="#0F172A")
    ax.set_ylabel("Raw 1-Ply (Zero-Search) 16K→32K Rate (%)", fontsize=9.8, fontweight="bold", color="#0F172A")
    ax.set_title("A. Stepped-LR Plain-TD Convergence (Zero-Copy Row-B VHT2)" if has_p3 else args.title,
                 fontsize=10.6, fontweight="bold", color="#0F172A", pad=10)
    ax.grid(True, linestyle="--", color="#E2E8F0", lw=0.8)
    ax.spines["top"].set_visible(False)
    ax.spines["right"].set_visible(False)
    ax.legend(loc="lower right", frameon=True, facecolor="#FFFFFF", edgecolor="#CBD5E1", fontsize=8.8)

    if has_p3:
        ax2.set_facecolor("#FAFBFC")
        mask = p3_t >= 25.0
        t_m, d_m, c_m = p3_t[mask], p3_deaths[mask], p3_err[mask]
        ax2.plot(t_m, d_m, color="#DC2626", lw=2.3, label="Deaths per 1M Moves (Left)")
        ax2.fill_between(t_m, 0, d_m, color="#FCA5A5", alpha=0.22)
        ax2.set_xlabel("One-Sided PLY3C Wall Time (seconds)", fontsize=9.8, fontweight="bold", color="#0F172A")
        ax2.set_ylabel("Pre-32K Deaths per 1M Moves", fontsize=9.8, fontweight="bold", color="#B91C1C")
        ax2.tick_params(axis="y", labelcolor="#B91C1C")
        ax2.set_title("B. Negative Result: One-Sided PLY3C Instability", fontsize=10.4, fontweight="bold", color="#0F172A", pad=10)
        ax2.grid(True, linestyle="--", color="#E2E8F0", lw=0.8)
        ax2.spines["top"].set_visible(False)
        ax2r = ax2.twinx()
        ax2r.plot(t_m, c_m, color="#0D9488", lw=1.7, linestyle="--", label="Downward Correction Rate (%)")
        ax2r.set_ylabel("3-Ply Downward Corrections (% of moves)", fontsize=9.2, fontweight="bold", color="#0F766E")
        ax2r.tick_params(axis="y", labelcolor="#0F766E")
        ax2r.set_ylim(18.0, 34.0)
        ax2r.spines["top"].set_visible(False)
        ax2.annotate(f"78× collapse\n({d_m[0]:.0f} → {d_m.max():.0f}/M)",
                     xy=(t_m[np.argmax(d_m)], d_m.max()),
                     xytext=(t_m[0] + 45, d_m.max() * 0.24),
                     arrowprops=dict(arrowstyle="->", color="#991B1B", lw=1.4, connectionstyle="arc3,rad=-0.16"),
                     fontsize=8.6, fontweight="bold", color="#991B1B",
                     bbox=dict(boxstyle="round,pad=0.32", facecolor="#FEF2F2", edgecolor="#FECACA"))
        l1, lb1 = ax2.get_legend_handles_labels()
        l2, lb2 = ax2r.get_legend_handles_labels()
        ax2.legend(l1 + l2, lb1 + lb2, loc="upper left", frameon=True, facecolor="#FFFFFF", edgecolor="#CBD5E1", fontsize=8.0)
        fig.suptitle(args.title, fontsize=11.8, fontweight="bold", color="#0F172A", y=0.98)

    fig.tight_layout(rect=(0, 0, 1, 0.94) if has_p3 else (0, 0, 1, 1))
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(args.out, dpi=220, facecolor="#FFFFFF")
    plt.close(fig)
    print(f"Saved {args.out} ({len(segments)} phases, total={total_b:.2f}B moves, peak={all_r.max():.2f}%)")


if __name__ == "__main__":
    main()
