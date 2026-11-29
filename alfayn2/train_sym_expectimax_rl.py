"""Alfayn-SymNGP Stage-3: Joint Zero-Variance Exact-Expectimax RL + Exact Endgame Tablebase Distillation.

Unifies:
  1. Exact Backward-DP Endgame Truth (out/d8_exact_32512.bin from blkud -> 149k exact P(32768) boards)
  2. Zero-Variance Exact 1-Step Expectimax Bellman Backup (FULLW over ALL 2*|empty| spawns) on ALL 4
     legal afterstates of live self-play boards -> propagates exact endgame truth backward to move 1!
  3. Stratified Late-Stage Curriculum (50% empty-start, 50% 30720+ endgame-start) so the 21.88 MB
     AlfaynSymNGPNet masters BOTH pre-30720 survival AND the 32768 squeeze!
"""

from __future__ import annotations

import argparse
import copy
import math
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn.functional as F

from alfayn2.distill_exact import load_blkud_probe
from alfayn2.env_gpu import Gpu2048Tables
from alfayn2.eval_suite import run_adaptive_player
from alfayn2.ngp_sym_net import MILESTONE_EXPS, AlfaynSymNGPNet, count_params
from alfayn2.train_afterstate import unpack_u64_to_rows


@torch.no_grad()
def exact_fullw_targets_sym(
    ema_model: torch.nn.Module,
    tables: Gpu2048Tables,
    boards_rows: torch.Tensor,
    eval_chunk: int = 32768,
) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
    """Compute EXACT 1-step Expectimax Bellman targets for ALL legal afterstates of B boards."""
    dev = boards_rows.device
    B = boards_rows.shape[0]
    n_m = len(MILESTONE_EXPS)
    m_exps = torch.tensor(MILESTONE_EXPS, device=dev, dtype=torch.int64).view(1, n_m)
    w = torch.tensor([0.005, 0.015, 0.05, 0.25, 10.0], device=dev, dtype=torch.float32)

    a1_rows, _, v1 = tables.all_4_moves(boards_rows)
    v1_idx = v1.nonzero(as_tuple=False)
    M1 = v1_idx.shape[0]
    target_m = torch.zeros((B, 4, n_m), device=dev, dtype=torch.float32)

    if M1 == 0:
        return a1_rows, v1, target_m, torch.zeros(B, dtype=torch.int64, device=dev)

    a1_leg = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]
    a1_g = tables.rows_to_grid(a1_leg).reshape(M1, 16)
    a1_max = a1_g.amax(dim=1)
    a1_ach = (a1_max.unsqueeze(-1) >= m_exps).float()

    empty_m = (a1_g == 0) & (a1_max.unsqueeze(-1) < 15)
    empty_c = empty_m.sum(dim=1).clamp(min=1)
    sp_idx = empty_m.nonzero(as_tuple=False)
    E = sp_idx.shape[0]

    a1_exp_m = torch.zeros((M1, n_m), device=dev, dtype=torch.float32)
    if E > 0:
        bg = a1_g[sp_idx[:, 0]]
        g2 = bg.clone(); g2[torch.arange(E, device=dev), sp_idx[:, 1]] = 1
        g4 = bg.clone(); g4[torch.arange(E, device=dev), sp_idx[:, 1]] = 2

        s2_g = torch.cat([g2, g4], dim=0)
        s2_par = torch.cat([sp_idx[:, 0], sp_idx[:, 0]], dim=0)
        invc = 1.0 / empty_c[sp_idx[:, 0]].float()
        s2_prob = torch.cat([0.9 * invc, 0.1 * invc], dim=0)

        s2_rows = tables.grid_to_rows(s2_g.view(2 * E, 4, 4))
        a2_rows, _, v2 = tables.all_4_moves(s2_rows)
        v2_idx = v2.nonzero(as_tuple=False)
        M2 = v2_idx.shape[0]

        s2_max = s2_g.amax(dim=1)
        s2_best_m = (s2_max.unsqueeze(-1) >= m_exps).float()

        if M2 > 0:
            a2_leg = a2_rows[v2_idx[:, 0], v2_idx[:, 1]]
            a2_grid = tables.rows_to_grid(a2_leg)
            a2_max = a2_grid.reshape(M2, 16).amax(dim=1)
            a2_ach = (a2_max.unsqueeze(-1) >= m_exps).float()

            pred_m = torch.empty((M2, n_m), device=dev, dtype=torch.float32)
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                for s in range(0, M2, eval_chunk):
                    e = min(s + eval_chunk, M2)
                    _, ml = ema_model(a2_grid[s:e])
                    pred_m[s:e] = torch.sigmoid(ml.float())

            pred_m = torch.maximum(pred_m, a2_ach)
            sc = (pred_m * w).sum(dim=-1)

            s2_sc = torch.full((2 * E, 4), -1e9, device=dev, dtype=torch.float32)
            s2_sc[v2_idx[:, 0], v2_idx[:, 1]] = sc
            s2_alive = v2.any(dim=1)
            best_d2 = s2_sc.argmax(dim=1)

            m_grid_2 = torch.zeros((2 * E, 4, n_m), device=dev, dtype=torch.float32)
            m_grid_2[v2_idx[:, 0], v2_idx[:, 1]] = pred_m
            chosen_m = m_grid_2[torch.arange(2 * E, device=dev), best_d2]
            s2_best_m = torch.where(s2_alive.unsqueeze(-1), chosen_m, s2_best_m)

        a1_exp_m.index_add_(0, s2_par, s2_prob.unsqueeze(-1) * s2_best_m)

    a1_exp_m = torch.maximum(a1_exp_m, a1_ach)
    target_m[v1_idx[:, 0], v1_idx[:, 1]] = a1_exp_m

    q_root = (target_m * w).sum(dim=-1)
    q_root = torch.where(v1, q_root, torch.full_like(q_root, -1e9))
    best_dir = q_root.argmax(dim=1)
    return a1_rows, v1, target_m, best_dir


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--resume", type=str, default="out/sym_ngp_f94/latest.pt")
    p.add_argument("--probe", type=str, default="out/d8_exact_32512.bin")
    p.add_argument("--late-pool", type=str, default="out/d8_late_30720.u64")
    p.add_argument("--steps", type=int, default=6000)
    p.add_argument("--num-envs", type=int, default=512)
    p.add_argument("--batch-boards", type=int, default=128)
    p.add_argument("--lr", type=float, default=5e-4)
    p.add_argument("--ema-tau", type=float, default=0.01)
    p.add_argument("--eval-every", type=int, default=1500)
    p.add_argument("--eval-games", type=int, default=256)
    p.add_argument("--out-dir", type=str, default="out/sym_ngp_omega")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    ckpt = torch.load(args.resume, map_location=dev, weights_only=True)
    m_args = ckpt.get("args", {})
    model = AlfaynSymNGPNet(
        lin_bits=m_args.get("lin_bits", 20),
        emb_bits=m_args.get("hash_bits", 16),
        d_emb=4,
        mlp_dim=m_args.get("mlp_dim", 192),
        mlp_layers=m_args.get("mlp_layers", 3),
    ).to(dev)
    model.load_state_dict(ckpt["model"])
    ema_model = copy.deepcopy(model).eval()
    for pm in ema_model.parameters():
        pm.requires_grad_(False)

    print(f"Loaded {args.resume} | {count_params(model):,} params ({count_params(model)*2/1e6:.2f} MB BF16)")
    tables = Gpu2048Tables(dev)

    # Load exact endgame tablebase targets (if available)
    exact_g = exact_p32 = None
    if args.probe and Path(args.probe).exists():
        b_i64, p32 = load_blkud_probe(args.probe, dev)
        exact_g = tables.rows_to_grid(unpack_u64_to_rows(b_i64)).to(torch.uint8)
        exact_p32 = p32
        print(f"Anchored to {len(exact_g):,} EXACT endgame targets ({args.probe}, mean P32k={p32.mean().item():.4f})")

    # Load late-stage curriculum start pool
    late_rows = None
    if args.late_pool and Path(args.late_pool).exists():
        arr = np.fromfile(args.late_pool, dtype=np.uint64)
        late_rows = unpack_u64_to_rows(torch.from_numpy(arr.view(np.int64).copy()).to(dev))
        print(f"Loaded {len(late_rows):,} late-stage curriculum boards ({args.late_pool})")

    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=1e-5)
    N = args.num_envs
    rows = tables.reset_boards(N)
    if late_rows is not None:
        rows[N // 2 :] = late_rows[torch.randint(0, len(late_rows), (N - N // 2,), device=dev)]

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    w_m = torch.tensor([0.005, 0.015, 0.05, 0.25, 10.0], device=dev, dtype=torch.float32)
    t0 = time.time()

    for step in range(1, args.steps + 1):
        prog = step / max(1, args.steps)
        lr = args.lr * (0.05 + 0.95 * 0.5 * (1.0 + math.cos(math.pi * prog)))
        for pg in opt.param_groups:
            pg["lr"] = lr

        # 1. Step self-play envs 4 moves using current P(32k) value head
        model.eval()
        with torch.no_grad():
            for _ in range(4):
                after_r, _, valid = tables.all_4_moves(rows)
                alive = valid.any(dim=1)
                if not alive.all():
                    dead = ~alive
                    nd = int(dead.sum().item())
                    fresh = tables.reset_boards(nd)
                    if late_rows is not None:
                        h = nd // 2
                        fresh[h:] = late_rows[torch.randint(0, len(late_rows), (nd - h,), device=dev)]
                    rows[dead] = fresh
                    after_r, _, valid = tables.all_4_moves(rows)
                v_idx = valid.nonzero(as_tuple=False)
                a_leg = after_r[v_idx[:, 0], v_idx[:, 1]]
                a_g = tables.rows_to_grid(a_leg)
                with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                    sc_l, ml_l = model(a_g)
                # Blend score + P(32k) smoothly over training (transitions to pure P(32k)!)
                alpha_p = min(1.0, step / 1000.0)
                val_p = (torch.sigmoid(ml_l.float()) * w_m).sum(dim=-1)
                val_s = sc_l.float() * 0.002
                v_comb = (1.0 - alpha_p) * val_s + alpha_p * val_p
                sc_m = torch.full((N, 4), -1e9, device=dev)
                sc_m[v_idx[:, 0], v_idx[:, 1]] = v_comb
                act = sc_m.argmax(dim=1)
                rows = tables.spawn_random(after_r[torch.arange(N, device=dev), act])

        # 2. Exact FULLW Expectimax Bellman targets on sampled boards
        b_rows = rows[torch.randint(0, N, (args.batch_boards,), device=dev)]
        a1_rows, v1, tm, _ = exact_fullw_targets_sym(ema_model, tables, b_rows)

        # 3. Joint update: Exact FULLW Bellman + Exact Endgame Tablebase Anchor!
        model.train()
        opt.zero_grad(set_to_none=True)
        v1_idx = v1.nonzero(as_tuple=False)
        a1_g = tables.rows_to_grid(a1_rows[v1_idx[:, 0], v1_idx[:, 1]])
        tm_leg = tm[v1_idx[:, 0], v1_idx[:, 1]]

        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            _, ml_leg = model(a1_g)
            loss_rl = F.binary_cross_entropy_with_logits(ml_leg.float(), tm_leg)
            loss_ex = torch.tensor(0.0, device=dev)
            if exact_g is not None:
                ei = torch.randint(0, len(exact_g), (1024,), device=dev)
                _, ml_e = model(exact_g[ei].to(torch.int64))
                loss_ex = F.binary_cross_entropy_with_logits(ml_e[:, 4].float(), exact_p32[ei]) + \
                          0.1 * F.binary_cross_entropy_with_logits(ml_e[:, :4].float(), torch.ones_like(ml_e[:, :4].float()))
            loss = loss_rl + 1.5 * loss_ex

        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 2.0)
        opt.step()

        with torch.no_grad():
            for ps, pe in zip(model.parameters(), ema_model.parameters()):
                pe.data.mul_(1.0 - args.ema_tau).add_(ps.data, alpha=args.ema_tau)

        if step % 150 == 0:
            print(
                f"OMEGA RL step {step:4d}/{args.steps} | {time.time()-t0:6.1f}s | "
                f"loss_rl {loss_rl.item():.4f} | loss_exact {loss_ex.item():.4f}",
                flush=True,
            )

        if step % args.eval_every == 0 or step == args.steps:
            ev1 = run_adaptive_player(
                ema_model, tables, num_games=args.eval_games, d2_empty=-1, d3_empty=-1,
                d2_sum=999999, d3_sum=999999, use_probs=True
            )
            ev_ad = run_adaptive_player(
                ema_model, tables, num_games=min(128, args.eval_games), d2_empty=2, d3_empty=1,
                d2_sum=30720, d3_sum=32256, use_probs=True
            )
            print(
                f"  >>> [1-PLY PROB] {ev1['games_per_sec']:.1f} g/s | 16k:{ev1['p16384']:.1f}% 32k:{ev1['p32768']:.2f}%\n"
                f"  >>> [ADAPT 3PLY] {ev_ad['games_per_sec']:.1f} g/s (d2:{ev_ad['d2_pct']:.1f}% d3:{ev_ad['d3_pct']:.1f}%) | "
                f"16k:{ev_ad['p16384']:.1f}% 32k:{ev_ad['p32768']:.2f}%",
                flush=True,
            )
            torch.save(
                {"step": step, "model": ema_model.state_dict(), "args": m_args, "eval1": ev1, "eval_ad": ev_ad},
                out_dir / "latest.pt",
            )


if __name__ == "__main__":
    main()
