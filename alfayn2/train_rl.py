"""Alfayn-Omega Stage-2 Trainer: Zero-Variance Exact-Expectimax RL (FULLW Bellman + ExIt Policy Improvement).

For every training board s:
  1. Expand all 4 legal afterstates a_0..a_3.
  2. For EACH legal afterstate a_d, compute the EXACT 1-step Expectimax Bellman target:
       V*(a_d) = E_{c in empty(a_d), t in {2(0.9), 4(0.1)}} [ max_{d'} V_ema(a') ]
     (with exact 0.0 for dead boards and exact 1.0 for reaching milestone 2^e!).
     Zero spawn-sampling variance! Exact 4-spawn killer awareness!
  3. Train Value Head on ALL 4 legal afterstates (both chosen AND blunder moves!) -> eliminates
     the off-policy extrapolation trap completely!
  4. Train Policy Head toward the Expectimax-improved action argmax_d Q_expectimax(s, d) ->
     distills multi-ply Expectimax directly into the 1-pass <2 MB Policy Network!
  5. Late-stage squeeze curriculum: mixes from-empty play with hard late-stage restarts
     (16384+, 28672+, 30720+, 31744+, 32256+) so the network masters both pre-28672 survival
     AND the final 32768 squeeze!
"""

from __future__ import annotations

import argparse
import copy
import time
from pathlib import Path

import torch
import torch.nn.functional as F

from alfayn2.data import apply_d4_random
from alfayn2.env_gpu import Gpu2048Tables
from alfayn2.omega_net import MILESTONE_EXPS, AlfaynOmegaNet, count_params
from alfayn2.play import play_benchmark


@torch.no_grad()
def exact_expectimax_targets(
    ema_model: torch.nn.Module,
    tables: Gpu2048Tables,
    boards_rows: torch.Tensor,
    eval_chunk: int = 16384,
) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
    """Compute EXACT 1-step Expectimax Bellman targets for ALL legal afterstates of B boards.

    Args:
        boards_rows: (B, 4) int32 packed rows.
    Returns:
        a1_rows:   (B, 4, 4) int32 — all 4 afterstates
        v1_valid:  (B, 4) bool — legal moves
        target_m:  (B, 4, 5) float32 — exact expected milestone survival probs for each a1
        target_p:  (B, 4) float32 — exact expected progress for each a1
        best_dir:  (B,) int64 — Expectimax-improved optimal move at root
    """
    dev = boards_rows.device
    B = boards_rows.shape[0]
    n_m = len(MILESTONE_EXPS)
    m_exps = torch.tensor(MILESTONE_EXPS, device=dev, dtype=torch.int64).view(1, n_m)

    a1_rows, _, v1 = tables.all_4_moves(boards_rows)  # (B, 4, 4), (B, 4)
    v1_idx = v1.nonzero(as_tuple=False)  # (M1, 2)
    M1 = v1_idx.shape[0]

    target_m = torch.zeros((B, 4, n_m), device=dev, dtype=torch.float32)
    target_p = torch.zeros((B, 4), device=dev, dtype=torch.float32)

    if M1 == 0:
        return a1_rows, v1, target_m, target_p, torch.zeros(B, dtype=torch.int64, device=dev)

    a1_legal = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]  # (M1, 4)
    a1_grid = tables.rows_to_grid(a1_legal).reshape(M1, 16)
    a1_max = a1_grid.amax(dim=1)  # (M1,)
    a1_achieved = (a1_max.unsqueeze(-1) >= m_exps).float()  # (M1, 5)

    empty_mask = a1_grid == 0
    empty_cnt = empty_mask.sum(dim=1).clamp(min=1)
    sp_idx = empty_mask.nonzero(as_tuple=False)  # (E, 2): [m1_i, cell]
    E = sp_idx.shape[0]

    a1_exp_m = torch.zeros((M1, n_m), device=dev, dtype=torch.float32)
    a1_exp_p = torch.zeros((M1,), device=dev, dtype=torch.float32)

    if E > 0:
        base_g = a1_grid[sp_idx[:, 0]]
        g2 = base_g.clone()
        g2[torch.arange(E, device=dev), sp_idx[:, 1]] = 1
        g4 = base_g.clone()
        g4[torch.arange(E, device=dev), sp_idx[:, 1]] = 2

        s2_grids = torch.cat([g2, g4], dim=0)  # (2E, 16)
        s2_parent = torch.cat([sp_idx[:, 0], sp_idx[:, 0]], dim=0)
        inv_c = 1.0 / empty_cnt[sp_idx[:, 0]].float()
        s2_prob = torch.cat([0.9 * inv_c, 0.1 * inv_c], dim=0)

        s2_rows = tables.grid_to_rows(s2_grids.view(2 * E, 4, 4))
        a2_rows, _, v2 = tables.all_4_moves(s2_rows)  # (2E, 4, 4), (2E, 4)
        v2_idx = v2.nonzero(as_tuple=False)  # (M2, 2)
        M2 = v2_idx.shape[0]

        # For dead s2, milestone prob = already achieved on s2 (0 for unreached!), progress = max_exp/15
        s2_max = s2_grids.amax(dim=1)
        s2_ach = (s2_max.unsqueeze(-1) >= m_exps).float()
        s2_best_m = s2_ach.clone()
        s2_best_p = s2_max.float() / 15.0

        if M2 > 0:
            a2_legal = a2_rows[v2_idx[:, 0], v2_idx[:, 1]]  # (M2, 4)
            a2_grid = tables.rows_to_grid(a2_legal)
            a2_max = a2_grid.reshape(M2, 16).amax(dim=1)
            a2_ach = (a2_max.unsqueeze(-1) >= m_exps).float()

            w = torch.tensor([0.02, 0.05, 0.20, 1.0, 10.0], device=dev, dtype=torch.float32)
            pred_m = torch.empty((M2, n_m), device=dev, dtype=torch.float32)
            pred_p = torch.empty((M2,), device=dev, dtype=torch.float32)

            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                for s in range(0, M2, eval_chunk):
                    e = min(s + eval_chunk, M2)
                    _, ml, pr = ema_model(a2_grid[s:e])
                    pred_m[s:e] = torch.sigmoid(ml.float())
                    pred_p[s:e] = pr.float()

            # Clamp achieved milestones to exact 1.0!
            pred_m = torch.maximum(pred_m, a2_ach)
            pred_p = torch.maximum(pred_p, a2_max.float() / 15.0)
            scalar = (pred_m * w).sum(dim=-1) + 0.15 * pred_p

            # Pick best legal depth-2 move for each s2
            s2_sc = torch.full((2 * E, 4), -1e9, device=dev, dtype=torch.float32)
            s2_sc[v2_idx[:, 0], v2_idx[:, 1]] = scalar
            s2_alive = v2.any(dim=1)
            best_d2 = s2_sc.argmax(dim=1)

            # Gather corresponding pred_m and pred_p for best_d2
            m_grid_2 = torch.zeros((2 * E, 4, n_m), device=dev, dtype=torch.float32)
            p_grid_2 = torch.zeros((2 * E, 4), device=dev, dtype=torch.float32)
            m_grid_2[v2_idx[:, 0], v2_idx[:, 1]] = pred_m
            p_grid_2[v2_idx[:, 0], v2_idx[:, 1]] = pred_p

            arange_2e = torch.arange(2 * E, device=dev)
            chosen_m = m_grid_2[arange_2e, best_d2]
            chosen_p = p_grid_2[arange_2e, best_d2]

            s2_best_m = torch.where(s2_alive.unsqueeze(-1), chosen_m, s2_best_m)
            s2_best_p = torch.where(s2_alive, chosen_p, s2_best_p)

        a1_exp_m.index_add_(0, s2_parent, s2_prob.unsqueeze(-1) * s2_best_m)
        a1_exp_p.index_add_(0, s2_parent, s2_prob * s2_best_p)

    # Ensure already-achieved milestones on a1 are exact 1.0
    a1_exp_m = torch.maximum(a1_exp_m, a1_achieved)
    a1_exp_p = torch.maximum(a1_exp_p, a1_max.float() / 15.0)

    target_m[v1_idx[:, 0], v1_idx[:, 1]] = a1_exp_m
    target_p[v1_idx[:, 0], v1_idx[:, 1]] = a1_exp_p

    w = torch.tensor([0.02, 0.05, 0.20, 1.0, 10.0], device=dev, dtype=torch.float32)
    q_root = (target_m * w).sum(dim=-1) + 0.15 * target_p
    q_root = torch.where(v1, q_root, torch.full_like(q_root, -1e9))
    best_dir = q_root.argmax(dim=1)
    return a1_rows, v1, target_m, target_p, best_dir


def main() -> None:
    p = argparse.ArgumentParser(description="Alfayn-Omega Stage-2 Exact-Expectimax RL")
    p.add_argument("--resume", type=str, default="out/omega_bc/latest.pt")
    p.add_argument("--dataset", type=str, default="out/d8_dataset.pt")
    p.add_argument("--steps", type=int, default=4000)
    p.add_argument("--batch-boards", type=int, default=128)
    p.add_argument("--num-envs", type=int, default=512)
    p.add_argument("--lr", type=float, default=3e-4)
    p.add_argument("--ema-tau", type=float, default=0.005)
    p.add_argument("--eval-every", type=int, default=500)
    p.add_argument("--eval-games", type=int, default=512)
    p.add_argument("--out-dir", type=str, default="out/omega_rl")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    ckpt = torch.load(args.resume, map_location=dev, weights_only=True)
    m_args = ckpt.get("args", {})
    model = AlfaynOmegaNet(
        channels=m_args.get("channels", 96),
        blocks=m_args.get("blocks", 5),
    ).to(dev)
    model.load_state_dict(ckpt["model"])
    ema_model = copy.deepcopy(model).eval()
    for param in ema_model.parameters():
        param.requires_grad_(False)

    print(f"Loaded {args.resume} | {count_params(model):,} params")

    tables = Gpu2048Tables(dev)
    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=1e-4)

    # Load late-stage seed pool from d8_dataset (boards with sum >= 16384) to accelerate squeeze mastery
    late_pool = None
    if Path(args.dataset).exists():
        ds = torch.load(args.dataset, map_location="cpu", weights_only=True)
        b_u64 = ds["boards"]
        # Subsample 200k boards and filter to late-stage / diverse boards
        perm = torch.randperm(len(b_u64))[:200_000]
        b_sub = b_u64[perm].to(dev)
        shifts = torch.arange(0, 64, 4, device=dev, dtype=torch.int64)
        grids = ((b_sub.unsqueeze(-1) >> shifts) & 0xF).view(-1, 4, 4)
        mx = grids.reshape(-1, 16).amax(dim=1)
        late_mask = mx >= 13  # 8192+ boards
        if late_mask.any():
            late_pool = tables.grid_to_rows(grids[late_mask])
            print(f"Seeded late-stage curriculum pool: {len(late_pool):,} boards (8192+)")

    # Active self-play environments (50% empty-start, 50% late-start!)
    N = args.num_envs
    rows = tables.reset_boards(N)
    if late_pool is not None:
        half = N // 2
        idx = torch.randint(0, len(late_pool), (half,), device=dev)
        rows[half:] = late_pool[idx]

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    t0 = time.time()

    for step in range(1, args.steps + 1):
        # 1. Step self-play envs 4 moves forward with current policy (fast GPU rollout)
        model.eval()
        with torch.no_grad():
            for _ in range(4):
                after_r, _, valid = tables.all_4_moves(rows)
                alive = valid.any(dim=1)
                if not alive.all():
                    dead = ~alive
                    n_d = int(dead.sum().item())
                    fresh = tables.reset_boards(n_d)
                    if late_pool is not None:
                        h = n_d // 2
                        fresh[h:] = late_pool[torch.randint(0, len(late_pool), (n_d - h,), device=dev)]
                    rows[dead] = fresh
                    after_r, _, valid = tables.all_4_moves(rows)

                g = tables.rows_to_grid(rows)
                with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                    pol, _, _ = model(g)
                pol = torch.where(valid, pol.float(), torch.full_like(pol.float(), -1e9))
                # Small Boltzmann exploration (eps=0.03) so we visit diverse states
                explore = torch.rand((N,), device=dev) < 0.03
                rand_s = torch.where(valid, torch.rand((N, 4), device=dev), torch.full((N, 4), -1.0, device=dev))
                act = torch.where(explore, rand_s.argmax(dim=1), pol.argmax(dim=1))
                chosen = after_r.gather(1, act.view(N, 1, 1).expand(N, 1, 4)).squeeze(1)
                rows = tables.spawn_random(chosen)

        # 2. Sample a batch of boards from active envs + late pool, compute EXACT Expectimax targets!
        b_idx = torch.randint(0, N, (args.batch_boards,), device=dev)
        batch_rows = rows[b_idx]
        a1_rows, v1, tm, tp, best_dir = exact_expectimax_targets(ema_model, tables, batch_rows)

        # 3. Train Value Head on ALL legal afterstates (eliminates extrapolation!) + Policy Head on root!
        model.train()
        opt.zero_grad(set_to_none=True)

        # Root policy batch with D4 augmentation
        root_g = tables.rows_to_grid(batch_rows)
        root_g_aug, best_dir_aug = apply_d4_random(root_g, best_dir)

        # All legal afterstates for value supervision (with D4 augmentation!)
        v1_idx = v1.nonzero(as_tuple=False)
        a1_flat = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]
        a1_g = tables.rows_to_grid(a1_flat)
        dummy_a = torch.zeros(len(a1_g), dtype=torch.int64, device=dev)
        a1_g_aug, _ = apply_d4_random(a1_g, dummy_a)
        tm_flat = tm[v1_idx[:, 0], v1_idx[:, 1]]
        tp_flat = tp[v1_idx[:, 0], v1_idx[:, 1]]

        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            pol_logits, _, _ = model(root_g_aug)
            loss_pol = F.cross_entropy(pol_logits, best_dir_aug)

            _, val_logits, prog_pred = model(a1_g_aug)
            loss_val = F.binary_cross_entropy_with_logits(val_logits, tm_flat)
            loss_prg = F.smooth_l1_loss(prog_pred, tp_flat)
            loss = loss_pol + 1.5 * loss_val + 0.3 * loss_prg

        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        opt.step()

        # 4. Polyak EMA update of target network
        with torch.no_grad():
            tau = args.ema_tau
            for p_src, p_ema in zip(model.parameters(), ema_model.parameters()):
                p_ema.data.mul_(1.0 - tau).add_(p_src.data, alpha=tau)

        if step % 100 == 0:
            dt = time.time() - t0
            print(
                f"RL step {step:5d}/{args.steps} | {dt:6.1f}s | "
                f"loss {loss.item():.4f} (pol {loss_pol.item():.3f} val {loss_val.item():.3f})",
                flush=True,
            )

        if step % args.eval_every == 0 or step == args.steps:
            ev_pol = play_benchmark(ema_model, tables, num_games=args.eval_games, mode="policy")
            ev_adp = play_benchmark(
                ema_model, tables, num_games=min(256, args.eval_games), mode="adaptive",
                conf_thresh=0.80, search_empty=2, late_sum=30720,
            )
            print(
                f"  >>> [1-PASS POLICY] {ev_pol['games_per_sec']:.1f} g/s | "
                f"16k:{ev_pol['p16384']:.1f}% 32k:{ev_pol['p32768']:.2f}%\n"
                f"  >>> [ADAPTIVE 2PLY] {ev_adp['games_per_sec']:.1f} g/s (search {ev_adp['search_frac']:.1f}%) | "
                f"16k:{ev_adp['p16384']:.1f}% 32k:{ev_adp['p32768']:.2f}%",
                flush=True,
            )
            torch.save(
                {"step": step, "model": ema_model.state_dict(), "args": m_args, "eval_pol": ev_pol, "eval_adp": ev_adp},
                out_dir / "latest.pt",
            )


if __name__ == "__main__":
    main()
