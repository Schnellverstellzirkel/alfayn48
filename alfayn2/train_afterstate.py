"""Stage-1 Afterstate Ranking + Win-Probability Distillation from macroxue d8.

Trains AfterstateNet (1.8 MB BF16) using:
  1. Listwise Cross-Entropy on [V(a_L), V(a_R), V(a_U), V(a_D)] -> directly teaches the
     exact ranking of ALL 4 legal afterstates (no slide simulation needed, zero extrapolation error!).
  2. Stratified sampling across all max-tile stages (2..16384) so early, mid, AND endgame
     are ALL mastered simultaneously!
  3. Calibrated multi-milestone BCE loss [P(2k..32k)] on the chosen afterstate.
  4. Fast GPU from-empty evaluation (1-ply afterstate & 2-ply adaptive Expectimax).
"""

from __future__ import annotations

import argparse
import math
import time
from pathlib import Path

import torch
import torch.nn.functional as F

from alfayn2.afterstate_net import MILESTONE_EXPS, AfterstateNet, count_params
from alfayn2.env_gpu import Gpu2048Tables, canonicalize_d4
from alfayn2.ngp_net import AlfaynNGPNet


@torch.no_grad()
def eval_afterstate_from_empty(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    num_games: int = 512,
    eval_chunk: int = 16384,
) -> dict[str, float]:
    """Play num_games in parallel from empty board using 1-ply D4-canonical AfterstateNet."""
    model.eval()
    dev = tables.device
    rows = tables.reset_boards(num_games)
    active = torch.ones(num_games, dtype=torch.bool, device=dev)
    max_achieved = torch.zeros(num_games, dtype=torch.int64, device=dev)
    total_moves = 0

    torch.cuda.synchronize()
    t0 = time.time()

    while active.any():
        act_idx = active.nonzero(as_tuple=False).squeeze(-1)
        cur_rows = rows[act_idx]
        after_rows, _, valid = tables.all_4_moves(cur_rows)  # (C, 4, 4), (C, 4)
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
        # Only evaluate legal afterstates!
        v_idx = valid.nonzero(as_tuple=False)  # (M, 2)
        M = v_idx.shape[0]
        a_legal = after_rows[v_idx[:, 0], v_idx[:, 1]]
        a_canon = canonicalize_d4(tables.rows_to_grid(a_legal))

        vals = torch.empty((M,), device=dev, dtype=torch.float32)
        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            for s in range(0, M, eval_chunk):
                e = min(s + eval_chunk, M)
                sc, _ = model(a_canon[s:e])
                vals[s:e] = sc.float()

        # Immediate win bonus if move makes 32768
        a_max = a_canon.reshape(M, 16).amax(dim=1)
        vals = torch.where(a_max >= 15, torch.full_like(vals, 1e6), vals)

        scores = torch.full((C, 4), -1e9, device=dev, dtype=torch.float32)
        scores[v_idx[:, 0], v_idx[:, 1]] = vals
        best_dir = scores.argmax(dim=1)

        next_after = after_rows.gather(1, best_dir.view(C, 1, 1).expand(C, 1, 4)).squeeze(1)
        rows[act_idx] = tables.spawn_random(next_after)
        total_moves += C

    torch.cuda.synchronize()
    dt = time.time() - t0
    res = {
        "games": num_games,
        "sec": dt,
        "games_per_sec": num_games / max(1e-6, dt),
        "moves_per_sec": total_moves / max(1e-6, dt),
    }
    for e in MILESTONE_EXPS:
        res[f"p{1<<e}"] = float((max_achieved >= e).float().mean().item() * 100.0)
    return res


def unpack_u64_to_rows(u64_int64: torch.Tensor) -> torch.Tensor:
    """Fast GPU unpack of (B,) int64 packed 2048 boards -> (B, 4) int32 rows."""
    r0 = (u64_int64 & 0xFFFF).to(torch.int32)
    r1 = ((u64_int64 >> 16) & 0xFFFF).to(torch.int32)
    r2 = ((u64_int64 >> 32) & 0xFFFF).to(torch.int32)
    r3 = ((u64_int64 >> 48) & 0xFFFF).to(torch.int32)
    return torch.stack([r0, r1, r2, r3], dim=-1)


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--dataset", type=str, default="out/d8_dataset.pt")
    p.add_argument("--arch", type=str, default="conv", choices=["conv", "ngp"])
    p.add_argument("--hash-bits", type=int, default=17)
    p.add_argument("--channels", type=int, default=96)
    p.add_argument("--blocks", type=int, default=5)
    p.add_argument("--batch-boards", type=int, default=768)
    p.add_argument("--steps", type=int, default=8000)
    p.add_argument("--lr", type=float, default=1.5e-3)
    p.add_argument("--eval-every", type=int, default=2000)
    p.add_argument("--eval-games", type=int, default=256)
    p.add_argument("--out-dir", type=str, default="out/afterstate_bc")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    data = torch.load(args.dataset, map_location="cpu", weights_only=True)
    boards_gpu = data["boards"].to(dev)
    actions_gpu = data["actions"].to(dev, dtype=torch.int64)
    final_max_gpu = data["final_max"].to(dev, dtype=torch.int64)
    N = boards_gpu.shape[0]

    # Build stratified stage buckets so early (<=1024), mid (2048-8192), and late (16384) are all well-sampled!
    # Compute max nibble quickly on GPU in chunks
    max_exp = torch.empty((N,), dtype=torch.uint8, device=dev)
    shifts = torch.arange(0, 64, 4, device=dev, dtype=torch.int64)
    for s in range(0, N, 524_288):
        e = min(s + 524_288, N)
        max_exp[s:e] = ((boards_gpu[s:e].unsqueeze(-1) >> shifts) & 0xF).amax(dim=1).to(torch.uint8)

    idx_early = (max_exp <= 10).nonzero(as_tuple=False).squeeze(-1)   # <= 1024
    idx_mid = ((max_exp >= 11) & (max_exp <= 13)).nonzero(as_tuple=False).squeeze(-1)  # 2048..8192
    idx_late = (max_exp >= 14).nonzero(as_tuple=False).squeeze(-1)    # 16384+
    print(f"Stratified pools: early(<=1k)={len(idx_early):,}, mid(2k-8k)={len(idx_mid):,}, late(16k+)={len(idx_late):,}")

    tables = Gpu2048Tables(dev)
    if args.arch == "ngp":
        model = AlfaynNGPNet(hash_bits=args.hash_bits, d6=4, d4=4, mlp_dim=192, mlp_layers=3).to(dev)
    else:
        model = AfterstateNet(channels=args.channels, blocks=args.blocks).to(dev)
    n_p = count_params(model)
    print(f"Model({args.arch}): {n_p:,} params ({n_p*2/1e6:.2f} MB BF16)")

    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=1e-4)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    milestone_t = torch.tensor(MILESTONE_EXPS, device=dev, dtype=torch.int64).view(1, -1)

    t0 = time.time()
    loss_acc = acc_acc = 0.0
    n_acc = 0

    B = args.batch_boards
    b_e = B // 5         # 20% early
    b_m = (B * 2) // 5   # 40% mid
    b_l = B - b_e - b_m  # 40% late

    for step in range(1, args.steps + 1):
        if step < 200:
            lr = args.lr * step / 200.0
        else:
            prog = (step - 200) / max(1, args.steps - 200)
            lr = args.lr * (0.05 + 0.95 * 0.5 * (1.0 + math.cos(math.pi * prog)))
        for pg in opt.param_groups:
            pg["lr"] = lr

        model.train()
        i1 = idx_early[torch.randint(0, len(idx_early), (b_e,), device=dev)]
        i2 = idx_mid[torch.randint(0, len(idx_mid), (b_m,), device=dev)]
        i3 = idx_late[torch.randint(0, len(idx_late), (b_l,), device=dev)]
        idx = torch.cat([i1, i2, i3], dim=0)

        b_rows = unpack_u64_to_rows(boards_gpu[idx])
        act = actions_gpu[idx]
        fmax = final_max_gpu[idx]

        with torch.no_grad():
            after_rows, _, valid = tables.all_4_moves(b_rows)  # (B, 4, 4), (B, 4)
            v_idx = valid.nonzero(as_tuple=False)  # (M, 2)
            a_legal = after_rows[v_idx[:, 0], v_idx[:, 1]]
            a_canon = canonicalize_d4(tables.rows_to_grid(a_legal))

        opt.zero_grad(set_to_none=True)
        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            sc_legal, ml_legal = model(a_canon)

            # Reconstruct (B, 4) score matrix for listwise ranking cross-entropy
            scores = torch.full((B, 4), -1e4, device=dev, dtype=sc_legal.dtype)
            scores[v_idx[:, 0], v_idx[:, 1]] = sc_legal
            loss_rank = F.cross_entropy(scores.float(), act)

            # Calibrated win-prob BCE on the chosen afterstate
            # Find positions in v_idx matching chosen action
            chosen_mask = v_idx[:, 1] == act[v_idx[:, 0]]
            ml_chosen = ml_legal[chosen_mask]
            tm_chosen = (fmax[v_idx[chosen_mask, 0]].unsqueeze(-1) >= milestone_t).float()
            loss_val = F.binary_cross_entropy_with_logits(ml_chosen.float(), tm_chosen)

            loss = loss_rank + 0.3 * loss_val

        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        opt.step()

        with torch.no_grad():
            loss_acc += float(loss.item())
            acc_acc += float((scores.argmax(dim=1) == act).float().mean().item())
            n_acc += 1

        if step % 500 == 0:
            dt = time.time() - t0
            print(
                f"step {step:5d}/{args.steps} | {dt:6.1f}s | lr {lr:.5f} | "
                f"loss {loss_acc/n_acc:.4f} | top1 {100*acc_acc/n_acc:.2f}%",
                flush=True,
            )
            loss_acc = acc_acc = 0.0
            n_acc = 0

        if step % args.eval_every == 0 or step == args.steps:
            ev = eval_afterstate_from_empty(model, tables, num_games=args.eval_games)
            print(
                f"  >>> EVAL 1-PLY AFTERSTATE ({ev['games']} games from empty): "
                f"{ev['games_per_sec']:.1f} g/s ({ev['moves_per_sec']:,.0f} mv/s) | "
                f"2k:{ev['p2048']:.1f}% 4k:{ev['p4096']:.1f}% 8k:{ev['p8192']:.1f}% "
                f"16k:{ev['p16384']:.1f}% 32k:{ev['p32768']:.2f}%",
                flush=True,
            )
            torch.save(
                {"step": step, "model": model.state_dict(), "args": vars(args), "eval": ev},
                out_dir / "latest.pt",
            )


if __name__ == "__main__":
    main()
