"""Alfayn-2 Stage-2: Zero-Variance Exact-Expectimax Value Iteration (FULLW) on AfterstateNet.

Key scientific design:
  1. Trains calibrated P(2k, 4k, 8k, 16k, 32k) directly on D4-canonical afterstates!
  2. EXACT 1-step Expectimax Bellman backup over ALL 2*|empty| spawns (0.9 for 2, 0.1 for 4):
       y(a) = E_{c in empty(a), t in {2,4}} [ max_{d'} V_ema(a') ]
     Zero spawn-sampling variance! Exact 4-spawn death awareness!
  3. Trains on ALL 4 legal afterstates of every visited board (eliminating the off-policy
     extrapolation trap completely!) AND trains `rank_score` via listwise distillation toward
     the Expectimax Q-values (so even 1-ply play inherits 2-ply -> N-ply Expectimax strength!).
  4. Curriculum: mixes from-empty play with real late-stage boards (8192+, 16384+, 28672+, 30720+,
     31744+, 32256+) so the network masters both pre-28672 survival AND the 32768 squeeze!
"""

from __future__ import annotations

import argparse
import copy
import time
from pathlib import Path

import torch
import torch.nn.functional as F

from alfayn2.afterstate_net import MILESTONE_EXPS, AfterstateNet, count_params
from alfayn2.env_gpu import Gpu2048Tables, canonicalize_d4
from alfayn2.ngp_net import AlfaynNGPNet
from alfayn2.train_afterstate import eval_afterstate_from_empty, unpack_u64_to_rows


@torch.no_grad()
def expectimax_2ply_afterstate(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    rows: torch.Tensor,
    eval_chunk: int = 16384,
) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
    """Exact 2-ply Expectimax on D4-canonical AfterstateNet (using calibrated P(2k..32k)).

    Returns:
        a1_rows:  (N, 4, 4) int32
        v1:       (N, 4) bool
        target_m: (N, 4, 5) float32 — exact expected milestone probs for every legal a1
        best_dir: (N,) int64
    """
    dev = rows.device
    N = rows.shape[0]
    n_m = len(MILESTONE_EXPS)
    m_exps = torch.tensor(MILESTONE_EXPS, device=dev, dtype=torch.int64).view(1, n_m)
    w = torch.tensor([0.005, 0.015, 0.05, 0.25, 10.0], device=dev, dtype=torch.float32)

    a1_rows, _, v1 = tables.all_4_moves(rows)
    v1_idx = v1.nonzero(as_tuple=False)  # (M1, 2)
    M1 = v1_idx.shape[0]
    target_m = torch.zeros((N, 4, n_m), device=dev, dtype=torch.float32)

    if M1 == 0:
        return a1_rows, v1, target_m, torch.zeros(N, dtype=torch.int64, device=dev)

    a1_legal = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]
    a1_grid = tables.rows_to_grid(a1_legal).reshape(M1, 16)
    a1_max = a1_grid.amax(dim=1)
    a1_ach = (a1_max.unsqueeze(-1) >= m_exps).float()

    empty_mask = a1_grid == 0
    empty_cnt = empty_mask.sum(dim=1).clamp(min=1)
    sp_idx = empty_mask.nonzero(as_tuple=False)
    E = sp_idx.shape[0]

    a1_exp_m = torch.zeros((M1, n_m), device=dev, dtype=torch.float32)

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
        a2_rows, _, v2 = tables.all_4_moves(s2_rows)
        v2_idx = v2.nonzero(as_tuple=False)
        M2 = v2_idx.shape[0]

        s2_max = s2_grids.amax(dim=1)
        s2_best_m = (s2_max.unsqueeze(-1) >= m_exps).float()

        if M2 > 0:
            a2_legal = a2_rows[v2_idx[:, 0], v2_idx[:, 1]]
            a2_canon = canonicalize_d4(tables.rows_to_grid(a2_legal))
            a2_max = a2_canon.reshape(M2, 16).amax(dim=1)
            a2_ach = (a2_max.unsqueeze(-1) >= m_exps).float()

            pred_m = torch.empty((M2, n_m), device=dev, dtype=torch.float32)
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                for s in range(0, M2, eval_chunk):
                    e = min(s + eval_chunk, M2)
                    _, ml = model(a2_canon[s:e])
                    pred_m[s:e] = torch.sigmoid(ml.float())

            pred_m = torch.maximum(pred_m, a2_ach)
            scalar = (pred_m * w).sum(dim=-1)

            s2_sc = torch.full((2 * E, 4), -1e9, device=dev, dtype=torch.float32)
            s2_sc[v2_idx[:, 0], v2_idx[:, 1]] = scalar
            s2_alive = v2.any(dim=1)
            best_d2 = s2_sc.argmax(dim=1)

            m_grid_2 = torch.zeros((2 * E, 4, n_m), device=dev, dtype=torch.float32)
            m_grid_2[v2_idx[:, 0], v2_idx[:, 1]] = pred_m
            chosen_m = m_grid_2[torch.arange(2 * E, device=dev), best_d2]
            s2_best_m = torch.where(s2_alive.unsqueeze(-1), chosen_m, s2_best_m)

        a1_exp_m.index_add_(0, s2_parent, s2_prob.unsqueeze(-1) * s2_best_m)

    a1_exp_m = torch.maximum(a1_exp_m, a1_ach)
    target_m[v1_idx[:, 0], v1_idx[:, 1]] = a1_exp_m

    q_root = (target_m * w).sum(dim=-1)
    q_root = torch.where(v1, q_root, torch.full_like(q_root, -1e9))
    best_dir = q_root.argmax(dim=1)
    return a1_rows, v1, target_m, best_dir


@torch.no_grad()
def eval_adaptive_afterstate(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    num_games: int = 256,
    search_empty: int = 2,
    late_sum: int = 30720,
    eval_chunk: int = 16384,
) -> dict[str, float]:
    """Adaptive 1-ply fast-path + 2-ply exact Expectimax on tight/late boards."""
    model.eval()
    dev = tables.device
    rows = tables.reset_boards(num_games)
    active = torch.ones(num_games, dtype=torch.bool, device=dev)
    max_achieved = torch.zeros(num_games, dtype=torch.int64, device=dev)
    total_moves = 0
    search_moves = 0

    torch.cuda.synchronize()
    t0 = time.time()

    while active.any():
        act_idx = active.nonzero(as_tuple=False).squeeze(-1)
        cur_rows = rows[act_idx]
        after_rows, _, valid = tables.all_4_moves(cur_rows)
        has_move = valid.any(dim=1)

        if not has_move.all():
            dead_local = ~has_move
            dead_global = act_idx[dead_local]
            mx, _, _ = tables.board_stats(cur_rows[dead_local])
            max_achieved[dead_global] = mx
            active[dead_global] = False
            if not has_move.any():
                break
            act_idx = act_idx[has_move]
            cur_rows = cur_rows[has_move]
            after_rows = after_rows[has_move]
            valid = valid[has_move]

        C = len(act_idx)
        _, tsum, empty_cnt = tables.board_stats(cur_rows)
        need_search = (valid.sum(dim=1) > 1) & ((empty_cnt <= search_empty) | (tsum >= late_sum))

        next_after = torch.empty((C, 4), dtype=torch.int32, device=dev)
        fast_mask = ~need_search
        if fast_mask.any():
            f_idx = fast_mask.nonzero(as_tuple=False).squeeze(-1)
            f_after = after_rows[f_idx]
            f_valid = valid[f_idx]
            v_idx = f_valid.nonzero(as_tuple=False)
            a_leg = f_after[v_idx[:, 0], v_idx[:, 1]]
            a_can = canonicalize_d4(tables.rows_to_grid(a_leg))
            vals = torch.empty((len(a_leg),), device=dev, dtype=torch.float32)
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                for s in range(0, len(a_leg), eval_chunk):
                    e = min(s + eval_chunk, len(a_leg))
                    sc, _ = model(a_can[s:e])
                    vals[s:e] = sc.float()
            a_max = a_can.reshape(-1, 16).amax(dim=1)
            vals = torch.where(a_max >= 15, torch.full_like(vals, 1e6), vals)
            sc_mat = torch.full((len(f_idx), 4), -1e9, device=dev, dtype=torch.float32)
            sc_mat[v_idx[:, 0], v_idx[:, 1]] = vals
            bdir = sc_mat.argmax(dim=1)
            next_after[f_idx] = f_after.gather(1, bdir.view(-1, 1, 1).expand(-1, 1, 4)).squeeze(1)

        if need_search.any():
            s_idx = need_search.nonzero(as_tuple=False).squeeze(-1)
            search_moves += len(s_idx)
            a1_r, _, _, bdir = expectimax_2ply_afterstate(model, tables, cur_rows[s_idx], eval_chunk=eval_chunk)
            next_after[s_idx] = a1_r.gather(1, bdir.view(-1, 1, 1).expand(-1, 1, 4)).squeeze(1)

        rows[act_idx] = tables.spawn_random(next_after)
        total_moves += C

    torch.cuda.synchronize()
    dt = time.time() - t0
    res = {
        "games": num_games,
        "sec": dt,
        "games_per_sec": num_games / max(1e-6, dt),
        "moves_per_sec": total_moves / max(1e-6, dt),
        "search_frac": 100.0 * search_moves / max(1, total_moves),
    }
    for e in MILESTONE_EXPS:
        res[f"p{1<<e}"] = float((max_achieved >= e).float().mean().item() * 100.0)
    return res


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--resume", type=str, default="out/afterstate_bc/latest.pt")
    p.add_argument("--dataset", type=str, default="out/d8_dataset.pt")
    p.add_argument("--steps", type=int, default=5000)
    p.add_argument("--batch-boards", type=int, default=128)
    p.add_argument("--num-envs", type=int, default=512)
    p.add_argument("--lr", type=float, default=3e-4)
    p.add_argument("--ema-tau", type=float, default=0.005)
    p.add_argument("--eval-every", type=int, default=1000)
    p.add_argument("--eval-games", type=int, default=256)
    p.add_argument("--out-dir", type=str, default="out/afterstate_rl")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    ckpt = torch.load(args.resume, map_location=dev, weights_only=True)
    m_args = ckpt.get("args", {})
    if m_args.get("arch", "conv") == "ngp":
        model = AlfaynNGPNet(hash_bits=m_args.get("hash_bits", 17), d6=4, d4=4, mlp_dim=192, mlp_layers=3).to(dev)
    else:
        model = AfterstateNet(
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

    late_pool = None
    if Path(args.dataset).exists():
        ds = torch.load(args.dataset, map_location="cpu", weights_only=True)
        b_u64 = ds["boards"]
        perm = torch.randperm(len(b_u64))[:300_000]
        b_rows = unpack_u64_to_rows(b_u64[perm].to(dev))
        mx, _, _ = tables.board_stats(b_rows)
        late_pool = b_rows[mx >= 13]
        print(f"Seeded late-stage curriculum pool: {len(late_pool):,} boards (8192+)")

    N = args.num_envs
    rows = tables.reset_boards(N)
    if late_pool is not None:
        rows[N // 2 :] = late_pool[torch.randint(0, len(late_pool), (N - N // 2,), device=dev)]

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    t0 = time.time()

    for step in range(1, args.steps + 1):
        # 1. Fast self-play rollouts (4 moves per step)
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

                v_idx = valid.nonzero(as_tuple=False)
                a_leg = after_r[v_idx[:, 0], v_idx[:, 1]]
                a_can = canonicalize_d4(tables.rows_to_grid(a_leg))
                with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                    sc, _ = model(a_can)
                sc_mat = torch.full((N, 4), -1e9, device=dev, dtype=torch.float32)
                sc_mat[v_idx[:, 0], v_idx[:, 1]] = sc.float()
                explore = torch.rand((N,), device=dev) < 0.03
                rand_s = torch.where(valid, torch.rand((N, 4), device=dev), torch.full((N, 4), -1.0, device=dev))
                act = torch.where(explore, rand_s.argmax(dim=1), sc_mat.argmax(dim=1))
                chosen = after_r.gather(1, act.view(N, 1, 1).expand(N, 1, 4)).squeeze(1)
                rows = tables.spawn_random(chosen)

        # 2. Exact 1-step Expectimax Bellman targets on sampled boards (ALL 4 legal afterstates!)
        b_rows = rows[torch.randint(0, N, (args.batch_boards,), device=dev)]
        a1_rows, v1, tm, best_dir = expectimax_2ply_afterstate(ema_model, tables, b_rows)

        # 3. Update AfterstateNet: Value Head (exact BCE on all 4 moves) + Rank Head (listwise CE toward Expectimax best!)
        model.train()
        opt.zero_grad(set_to_none=True)
        v1_idx = v1.nonzero(as_tuple=False)
        a1_leg = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]
        a1_can = canonicalize_d4(tables.rows_to_grid(a1_leg))
        tm_leg = tm[v1_idx[:, 0], v1_idx[:, 1]]

        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            sc_leg, ml_leg = model(a1_can)
            loss_val = F.binary_cross_entropy_with_logits(ml_leg.float(), tm_leg)
            sc_mat = torch.full((args.batch_boards, 4), -1e4, device=dev, dtype=sc_leg.dtype)
            sc_mat[v1_idx[:, 0], v1_idx[:, 1]] = sc_leg
            loss_rank = F.cross_entropy(sc_mat.float(), best_dir)
            loss = loss_val + 0.5 * loss_rank

        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        opt.step()

        with torch.no_grad():
            tau = args.ema_tau
            for p_src, p_ema in zip(model.parameters(), ema_model.parameters()):
                p_ema.data.mul_(1.0 - tau).add_(p_src.data, alpha=tau)

        if step % 100 == 0:
            print(
                f"RL step {step:5d}/{args.steps} | {time.time()-t0:6.1f}s | "
                f"loss {loss.item():.4f} (val {loss_val.item():.3f} rank {loss_rank.item():.3f})",
                flush=True,
            )

        if step % args.eval_every == 0 or step == args.steps:
            ev1 = eval_afterstate_from_empty(ema_model, tables, num_games=args.eval_games)
            ev2 = eval_adaptive_afterstate(ema_model, tables, num_games=args.eval_games)
            print(
                f"  >>> [1-PLY] {ev1['games_per_sec']:.1f} g/s | 8k:{ev1['p8192']:.1f}% 16k:{ev1['p16384']:.1f}% 32k:{ev1['p32768']:.2f}%\n"
                f"  >>> [ADAPT] {ev2['games_per_sec']:.1f} g/s (srch {ev2['search_frac']:.1f}%) | 8k:{ev2['p8192']:.1f}% 16k:{ev2['p16384']:.1f}% 32k:{ev2['p32768']:.2f}%",
                flush=True,
            )
            torch.save(
                {"step": step, "model": ema_model.state_dict(), "args": m_args, "eval1": ev1, "eval2": ev2},
                out_dir / "latest.pt",
            )


if __name__ == "__main__":
    main()
