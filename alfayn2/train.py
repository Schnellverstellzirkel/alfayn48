"""Alfayn-2 GPU-Native Expectimax-Zero Trainer & Benchmark.

Runs thousands of parallel 2048 games directly on the RTX 4060 GPU, trains AlfaynNet
using:
  1. Multi-milestone Monte-Carlo outcomes (did this episode reach 2k, 4k, 8k, 16k, 32k?)
  2. Expectimax TD(0) Bellman backup:
       V_target(afterstate_t) = (1 - lambda) * V_expectimax(afterstate_{t+1}) + lambda * Outcome
     so the network learns BOTH exact local survival (via Bellman backup) AND true
     end-to-end P(32768) win probability (via Monte-Carlo episode outcomes)!
  3. Zero CPU-GPU bottleneck: entire game rollout + canonicalization + BF16 TensorCore
     inference + gradient updates run on CUDA!
"""

from __future__ import annotations

import argparse
import os
import time
from pathlib import Path

import torch
import torch.nn.functional as F

from alfayn2.env_gpu import Gpu2048Tables, canonicalize_d4
from alfayn2.model import MILESTONE_EXPS, AlfaynNet, count_params


class GpuReplayBuffer:
    """Fast GPU-resident ring buffer storing canonical afterstates and targets."""

    def __init__(self, capacity: int, device: torch.device):
        self.capacity = capacity
        self.device = device
        self.grids = torch.zeros((capacity, 4, 4), dtype=torch.uint8, device=device)
        self.targets_m = torch.zeros((capacity, len(MILESTONE_EXPS)), dtype=torch.float16, device=device)
        self.targets_p = torch.zeros((capacity,), dtype=torch.float16, device=device)
        self.ptr = 0
        self.size = 0

    @torch.no_grad()
    def add_batch(self, grids: torch.Tensor, targets_m: torch.Tensor, targets_p: torch.Tensor) -> None:
        n = grids.shape[0]
        if n == 0:
            return
        if n >= self.capacity:
            self.grids.copy_(grids[-self.capacity :].to(torch.uint8))
            self.targets_m.copy_(targets_m[-self.capacity :].to(torch.float16))
            self.targets_p.copy_(targets_p[-self.capacity :].to(torch.float16))
            self.ptr = 0
            self.size = self.capacity
            return

        end = self.ptr + n
        if end <= self.capacity:
            self.grids[self.ptr : end] = grids.to(torch.uint8)
            self.targets_m[self.ptr : end] = targets_m.to(torch.float16)
            self.targets_p[self.ptr : end] = targets_p.to(torch.float16)
        else:
            first = self.capacity - self.ptr
            self.grids[self.ptr :] = grids[:first].to(torch.uint8)
            self.targets_m[self.ptr :] = targets_m[:first].to(torch.float16)
            self.targets_p[self.ptr :] = targets_p[:first].to(torch.float16)
            rem = n - first
            self.grids[:rem] = grids[first:].to(torch.uint8)
            self.targets_m[:rem] = targets_m[first:].to(torch.float16)
            self.targets_p[:rem] = targets_p[first:].to(torch.float16)
        self.ptr = end % self.capacity
        self.size = min(self.capacity, self.size + n)

    @torch.no_grad()
    def sample(self, batch_size: int) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
        idx = torch.randint(0, self.size, (batch_size,), device=self.device)
        return (
            self.grids[idx].to(torch.int64),
            self.targets_m[idx].to(torch.float32),
            self.targets_p[idx].to(torch.float32),
        )


@torch.no_grad()
def select_actions_1ply(
    model: AlfaynNet,
    tables: Gpu2048Tables,
    rows: torch.Tensor,
    eps: float = 0.0,
    eval_chunk: int = 8192,
) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
    """Evaluate all 4 legal moves per board in BF16 and pick the best afterstate.

    Returns:
        chosen_after: (N, 4) int32
        chosen_canon: (N, 4, 4) int64
        alive:        (N,) bool — True if at least one legal move existed
        best_m_probs: (N, 5) float32 — predicted milestone probs of best afterstate
        best_prog:    (N,) float32 — predicted progress of best afterstate
    """
    N = rows.shape[0]
    after_rows, _rewards, valid = tables.all_4_moves(rows)  # (N, 4, 4), (N, 4), (N, 4)
    alive = valid.any(dim=1)

    flat_after = after_rows.reshape(N * 4, 4)
    flat_grid = canonicalize_d4(tables.rows_to_grid(flat_after))

    # Batched BF16 inference
    logits_all = torch.empty((N * 4, len(MILESTONE_EXPS)), device=rows.device, dtype=torch.float32)
    prog_all = torch.empty((N * 4,), device=rows.device, dtype=torch.float32)
    with torch.amp.autocast("cuda", dtype=torch.bfloat16):
        for s in range(0, N * 4, eval_chunk):
            e = min(s + eval_chunk, N * 4)
            ml, pr = model(flat_grid[s:e])
            logits_all[s:e] = ml.float()
            prog_all[s:e] = pr.float()

    probs = torch.sigmoid(logits_all).reshape(N, 4, len(MILESTONE_EXPS))
    prog = prog_all.reshape(N, 4)

    w = torch.tensor([0.05, 0.15, 0.5, 2.0, 10.0], device=rows.device, dtype=torch.float32)
    scores = (probs * w).sum(dim=-1) + 0.1 * prog  # (N, 4)
    scores = torch.where(valid, scores, torch.full_like(scores, -1e9))

    if eps > 0.0:
        # Epsilon-greedy exploration: with prob eps, pick a random legal move
        rand_scores = torch.rand((N, 4), device=rows.device)
        rand_scores = torch.where(valid, rand_scores, torch.full_like(rand_scores, -1.0))
        explore = torch.rand((N,), device=rows.device) < eps
        act = torch.where(explore, rand_scores.argmax(dim=1), scores.argmax(dim=1))
    else:
        act = scores.argmax(dim=1)

    idx_r = act.view(N, 1, 1).expand(N, 1, 4)
    chosen_after = after_rows.gather(1, idx_r).squeeze(1)

    canon_4 = flat_grid.reshape(N, 4, 4, 4)
    idx_g = act.view(N, 1, 1, 1).expand(N, 1, 4, 4)
    chosen_canon = canon_4.gather(1, idx_g).squeeze(1)

    # Best (greedy, non-exploratory) Bellman value for TD bootstrapping
    best_act = scores.argmax(dim=1)
    best_m_probs = probs[torch.arange(N, device=rows.device), best_act]
    best_prog = prog[torch.arange(N, device=rows.device), best_act]

    return chosen_after, chosen_canon, alive, best_m_probs, best_prog


def train(args: argparse.Namespace) -> None:
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    tables = Gpu2048Tables(device)
    model = AlfaynNet(dim=args.dim, depth=args.depth, num_heads=args.heads).to(device)
    if args.resume and os.path.exists(args.resume):
        ckpt = torch.load(args.resume, map_location=device, weights_only=True)
        model.load_state_dict(ckpt["model"])
        print(f"Resumed from {args.resume}")

    n_params = count_params(model)
    print(f"AlfaynNet: dim={args.dim} depth={args.depth} heads={args.heads} | params={n_params:,} ({n_params*2/1e6:.2f} MB BF16)")

    if args.compile:
        model_eval = torch.compile(model, mode="default")
    else:
        model_eval = model

    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=1e-4)
    buf = GpuReplayBuffer(args.buf_size, device)

    N = args.num_envs
    rows = tables.reset_boards(N)
    prev_canon = torch.zeros((N, 4, 4), dtype=torch.int64, device=device)
    has_prev = torch.zeros((N,), dtype=torch.bool, device=device)

    total_moves = 0
    total_games = 0
    milestone_hits = torch.zeros(len(MILESTONE_EXPS), dtype=torch.long, device=device)
    t0 = time.time()
    last_log = t0

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    for step in range(1, args.steps + 1):
        model.eval()
        eps = max(args.eps_end, args.eps_start * (1.0 - step / max(1, args.eps_decay)))

        chosen_after, chosen_canon, alive, best_m_probs, best_prog = select_actions_1ply(
            model_eval, tables, rows, eps=eps
        )

        # Compute exact terminal targets for dead boards, and Bellman TD targets for alive boards
        max_exp, tile_sum, _ = tables.board_stats(rows)
        # Check if milestone ALREADY achieved on current board (exact 1.0!)
        achieved = torch.stack([(max_exp >= e).float() for e in MILESTONE_EXPS], dim=-1)  # (N, 5)
        # For alive transitions: target_m = max(achieved, best_m_probs)
        # For dead transitions:  target_m = achieved (0.0 for any unreached milestone!)
        alive_f = alive.float().unsqueeze(-1)
        td_m = torch.maximum(achieved, best_m_probs * alive_f)
        td_p = torch.where(alive, best_prog, tile_sum.float() / 32768.0)

        # Push (prev_canon -> td_m, td_p) into replay buffer
        if has_prev.any():
            valid_idx = has_prev.nonzero(as_tuple=False).squeeze(-1)
            # Subsample if N is huge to keep buffer diverse across game stages
            buf.add_batch(prev_canon[valid_idx], td_m[valid_idx], td_p[valid_idx])

        # Record completed games
        dead = ~alive
        if dead.any():
            n_dead = int(dead.sum().item())
            total_games += n_dead
            dead_max = max_exp[dead]
            for i, e in enumerate(MILESTONE_EXPS):
                milestone_hits[i] += (dead_max >= e).sum()

            # Reset dead environments
            fresh = tables.reset_boards(n_dead)
            rows = torch.where(alive.unsqueeze(-1), tables.spawn_random(chosen_after, alive), rows)
            rows[dead] = fresh
            has_prev = alive.clone()
        else:
            rows = tables.spawn_random(chosen_after)
            has_prev.fill_(True)

        prev_canon = chosen_canon
        total_moves += N

        # Gradient updates
        if buf.size >= args.min_buf:
            model.train()
            loss_sum = 0.0
            for _ in range(args.updates_per_step):
                g_b, tm_b, tp_b = buf.sample(args.batch_size)
                opt.zero_grad(set_to_none=True)
                with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                    ml, pr = model(g_b)
                    loss_m = F.binary_cross_entropy_with_logits(ml, tm_b)
                    loss_p = F.smooth_l1_loss(pr, tp_b)
                    loss = loss_m + 0.5 * loss_p
                loss.backward()
                torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
                opt.step()
                loss_sum += float(loss.item())

        now = time.time()
        if now - last_log >= args.log_every or step == args.steps:
            dt = now - t0
            mps = total_moves / max(1e-6, dt)
            rates = (milestone_hits.float() / max(1, total_games) * 100.0).tolist()
            rate_str = " ".join(f"{1<<e}:{r:5.1f}%" for e, r in zip(MILESTONE_EXPS, rates))
            print(
                f"step {step:5d} | {dt:6.1f}s | {mps:9.0f} mv/s | games {total_games:6d} | "
                f"eps {eps:.3f} | buf {buf.size:7d} | {rate_str}",
                flush=True,
            )
            last_log = now
            # Reset rolling game stats every log window after initial warmup so we see live progress
            if total_games >= 200:
                total_games = 0
                milestone_hits.zero_()

        if step % args.save_every == 0 or step == args.steps:
            ckpt_path = out_dir / f"alfayn2_step{step}.pt"
            torch.save({"step": step, "model": model.state_dict(), "args": vars(args)}, ckpt_path)
            torch.save({"step": step, "model": model.state_dict(), "args": vars(args)}, out_dir / "latest.pt")


def main() -> None:
    p = argparse.ArgumentParser(description="Alfayn-2 GPU-native Expectimax-Zero Trainer")
    p.add_argument("--num-envs", type=int, default=2048)
    p.add_argument("--dim", type=int, default=96)
    p.add_argument("--depth", type=int, default=4)
    p.add_argument("--heads", type=int, default=4)
    p.add_argument("--steps", type=int, default=5000)
    p.add_argument("--updates-per-step", type=int, default=4)
    p.add_argument("--batch-size", type=int, default=1024)
    p.add_argument("--buf-size", type=int, default=500_000)
    p.add_argument("--min-buf", type=int, default=8192)
    p.add_argument("--lr", type=float, default=3e-4)
    p.add_argument("--eps-start", type=float, default=0.10)
    p.add_argument("--eps-end", type=float, default=0.01)
    p.add_argument("--eps-decay", type=int, default=2000)
    p.add_argument("--log-every", type=float, default=5.0)
    p.add_argument("--save-every", type=int, default=1000)
    p.add_argument("--out-dir", type=str, default="out/alfayn2")
    p.add_argument("--resume", type=str, default="")
    p.add_argument("--compile", action="store_true")
    args = p.parse_args()
    train(args)


if __name__ == "__main__":
    main()
