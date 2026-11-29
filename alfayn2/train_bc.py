"""AlfaynOmegaNet Stage-1 Trainer: Supervised Policy + Value Distillation from macroxue d8
+ Instant GPU From-Empty Evaluation (measuring both P(32768) and games/sec!).
"""

from __future__ import annotations

import argparse
import math
import time
from pathlib import Path

import torch
import torch.nn.functional as F

from alfayn2.data import apply_d4_random, build_d8_dataset
from alfayn2.env_gpu import Gpu2048Tables
from alfayn2.omega_net import MILESTONE_EXPS, AlfaynOmegaNet, count_params


@torch.no_grad()
def eval_policy_from_empty(
    model: torch.nn.Module,
    tables: Gpu2048Tables,
    num_games: int = 512,
    use_value_tiebreak: bool = False,
) -> dict[str, float]:
    """Play num_games in parallel from empty boards using 1-pass Policy Head on GPU!"""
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

        grid = tables.rows_to_grid(cur_rows)
        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            pol_logits, _, _ = model(grid)
        pol_logits = torch.where(valid, pol_logits.float(), torch.full_like(pol_logits.float(), -1e9))
        chosen_dir = pol_logits.argmax(dim=1)

        idx_r = chosen_dir.view(-1, 1, 1).expand(-1, 1, 4)
        next_after = after_rows.gather(1, idx_r).squeeze(1)
        next_rows = tables.spawn_random(next_after)
        rows[act_idx] = next_rows
        total_moves += len(act_idx)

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


def unpack_u64_to_grid(u64_int64: torch.Tensor) -> torch.Tensor:
    """Fast GPU unpack of (B,) int64 packed 2048 boards -> (B, 4, 4) int64 exponents 0..15."""
    shifts = torch.arange(0, 64, 4, device=u64_int64.device, dtype=torch.int64)
    return ((u64_int64.unsqueeze(-1) >> shifts) & 0xF).view(-1, 4, 4)


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--dataset", type=str, default="out/d8_dataset.pt")
    p.add_argument("--max-moves", type=int, default=12_000_000)
    p.add_argument("--channels", type=int, default=96)
    p.add_argument("--blocks", type=int, default=5)
    p.add_argument("--batch-size", type=int, default=2048)
    p.add_argument("--steps", type=int, default=12000)
    p.add_argument("--lr", type=float, default=1.5e-3)
    p.add_argument("--eval-every", type=int, default=2000)
    p.add_argument("--eval-games", type=int, default=512)
    p.add_argument("--out-dir", type=str, default="out/omega_bc")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    ds_path = Path(args.dataset)
    if not ds_path.exists():
        build_d8_dataset(out_path=str(ds_path), max_moves=args.max_moves)

    print(f"Loading dataset {ds_path}...")
    data = torch.load(ds_path, map_location="cpu", weights_only=True)
    # Keep dataset in GPU VRAM (12M * 18 bytes ~ 216 MB — tiny on 8 GB RTX 4060!)
    boards_gpu = data["boards"].to(dev)
    actions_gpu = data["actions"].to(dev, dtype=torch.int64)
    final_max_gpu = data["final_max"].to(dev, dtype=torch.int64)
    N = boards_gpu.shape[0]
    print(f"Loaded {N:,} transitions onto GPU ({boards_gpu.nbytes/1e6:.1f} MB boards)")

    model = AlfaynOmegaNet(channels=args.channels, blocks=args.blocks).to(dev)
    n_p = count_params(model)
    print(f"AlfaynOmegaNet(c={args.channels}, b={args.blocks}): {n_p:,} params ({n_p*2/1e6:.2f} MB BF16)")

    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=1e-4)
    tables = Gpu2048Tables(dev)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    milestone_t = torch.tensor(MILESTONE_EXPS, device=dev, dtype=torch.int64).view(1, -1)

    t0 = time.time()
    loss_acc = 0.0
    acc_acc = 0.0
    n_acc = 0

    for step in range(1, args.steps + 1):
        # Cosine LR schedule with 200-step warmup
        if step < 200:
            lr = args.lr * step / 200.0
        else:
            prog = (step - 200) / max(1, args.steps - 200)
            lr = args.lr * (0.05 + 0.95 * 0.5 * (1.0 + math.cos(math.pi * prog)))
        for pg in opt.param_groups:
            pg["lr"] = lr

        model.train()
        idx = torch.randint(0, N, (args.batch_size,), device=dev)
        g = unpack_u64_to_grid(boards_gpu[idx])
        act = actions_gpu[idx]
        fmax = final_max_gpu[idx]

        # 8-way exact D4 symmetry augmentation!
        g, act = apply_d4_random(g, act)
        tm = (fmax.unsqueeze(-1) >= milestone_t).float()
        tp = fmax.float() / 15.0

        opt.zero_grad(set_to_none=True)
        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            pol_logits, val_logits, prog_pred = model(g)
            loss_pol = F.cross_entropy(pol_logits, act)
            loss_val = F.binary_cross_entropy_with_logits(val_logits, tm)
            loss_prg = F.smooth_l1_loss(prog_pred, tp)
            loss = loss_pol + 0.5 * loss_val + 0.2 * loss_prg

        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        opt.step()

        with torch.no_grad():
            loss_acc += float(loss.item())
            acc_acc += float((pol_logits.argmax(dim=1) == act).float().mean().item())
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
            ev = eval_policy_from_empty(model, tables, num_games=args.eval_games)
            print(
                f"  >>> EVAL 1-PASS POLICY ({ev['games']} games from empty): "
                f"{ev['games_per_sec']:.1f} games/s ({ev['moves_per_sec']:,.0f} mv/s) | "
                f"2k:{ev['p2048']:.1f}% 4k:{ev['p4096']:.1f}% 8k:{ev['p8192']:.1f}% "
                f"16k:{ev['p16384']:.1f}% 32k:{ev['p32768']:.1f}%",
                flush=True,
            )
            torch.save(
                {"step": step, "model": model.state_dict(), "args": vars(args), "eval": ev},
                out_dir / "latest.pt",
            )


if __name__ == "__main__":
    main()
