"""Train Alfayn-AnonSqueeze: Exact-Expectimax Free-Tile Endgame Specialist (free10-512 / free11-512).

Trains an ultra-compact (~15 MB BF16) AlfaynNGPNet on the anonymous free-tile 512 endgame
(5 or 6 anonymous walls = rank 15, build a 512 = rank 9 in the remaining 10-11 cells)
using EXACT 1-step Expectimax Bellman targets (FULLW over all 2*|empty| spawns!).
Because the horizon is only ~250 moves, exact P(make 512) converges rapidly and covers
EVERY squeeze in the entire 2048 game (16k, 24k, 28k, 30.7k, 31.7k, 32.2k)!
"""

from __future__ import annotations

import argparse
import copy
import time
from pathlib import Path

import torch
import torch.nn.functional as F

from alfayn2.anon_squeeze import mask_large_tiles
from alfayn2.env_gpu import Gpu2048Tables, canonicalize_d4
from alfayn2.ngp_net import AlfaynNGPNet, count_params
from alfayn2.train_afterstate import unpack_u64_to_rows


@torch.no_grad()
def exact_squeeze_targets(
    ema_model: torch.nn.Module,
    tables: Gpu2048Tables,
    rows: torch.Tensor,
    target_exp: int = 9,
    eval_chunk: int = 32768,
) -> tuple[torch.Tensor, torch.Tensor, torch.Tensor, torch.Tensor]:
    """Exact 1-step Expectimax Bellman target for P(make 2^target_exp) on anonymous-wall boards."""
    dev = rows.device
    B = rows.shape[0]
    a1_rows, _, v1 = tables.all_4_moves(rows)
    v1_idx = v1.nonzero(as_tuple=False)
    M1 = v1_idx.shape[0]
    target_p = torch.zeros((B, 4), device=dev, dtype=torch.float32)

    if M1 == 0:
        return a1_rows, v1, target_p, torch.zeros(B, dtype=torch.int64, device=dev)

    a1_leg = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]
    a1_g = tables.rows_to_grid(a1_leg).reshape(M1, 16)
    # Win = any cell equals target_exp (walls are rank 15, active tiles are 0..target_exp)
    won1 = (a1_g == target_exp).any(dim=1)

    empty_m = (a1_g == 0) & (~won1.unsqueeze(-1))
    empty_c = empty_m.sum(dim=1).clamp(min=1)
    sp_idx = empty_m.nonzero(as_tuple=False)
    E = sp_idx.shape[0]

    a1_val = torch.zeros((M1,), device=dev, dtype=torch.float32)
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
        s2_val = torch.zeros((2 * E,), device=dev, dtype=torch.float32)

        if M2 > 0:
            a2_leg = a2_rows[v2_idx[:, 0], v2_idx[:, 1]]
            a2_can = canonicalize_d4(tables.rows_to_grid(a2_leg))
            won2 = (a2_can.reshape(M2, 16) == target_exp).any(dim=1)
            pred = torch.empty((M2,), device=dev, dtype=torch.float32)
            with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                for s in range(0, M2, eval_chunk):
                    e = min(s + eval_chunk, M2)
                    _, ml = ema_model(a2_can[s:e])
                    pred[s:e] = torch.sigmoid(ml[:, 4].float())
            pred = torch.where(won2, torch.ones_like(pred), pred)

            s2_sc = torch.full((2 * E, 4), -1e9, device=dev, dtype=torch.float32)
            s2_sc[v2_idx[:, 0], v2_idx[:, 1]] = pred
            s2_val = torch.where(v2.any(dim=1), s2_sc.amax(dim=1), torch.zeros_like(s2_val))

        a1_val.index_add_(0, s2_par, s2_prob * s2_val)

    a1_val = torch.where(won1, torch.ones_like(a1_val), a1_val)
    target_p[v1_idx[:, 0], v1_idx[:, 1]] = a1_val
    q_r = torch.where(v1, target_p, torch.full_like(target_p, -1e9))
    best_d = q_r.argmax(dim=1)
    return a1_rows, v1, target_p, best_d


def main() -> None:
    p = argparse.ArgumentParser()
    p.add_argument("--seed-pool", type=str, default="out/d8_late_32256.u64")
    p.add_argument("--target-exp", type=int, default=9)
    p.add_argument("--steps", type=int, default=4000)
    p.add_argument("--num-envs", type=int, default=512)
    p.add_argument("--batch-boards", type=int, default=128)
    p.add_argument("--lr", type=float, default=1e-3)
    p.add_argument("--out-dir", type=str, default="out/anon_squeeze_512")
    args = p.parse_args()

    dev = torch.device("cuda")
    torch.backends.cuda.matmul.allow_tf32 = True
    torch.backends.cudnn.allow_tf32 = True

    import numpy as np
    arr = np.fromfile(args.seed_pool, dtype=np.uint64)
    b_i64 = torch.from_numpy(arr.view(np.int64).copy()).to(dev)
    tables = Gpu2048Tables(dev)
    # Mask all tiles >= target_exp into anonymous wall 15!
    g_pool = mask_large_tiles(tables.rows_to_grid(unpack_u64_to_rows(b_i64)), target_exp=args.target_exp)
    # Keep boards with 5 or 6 walls and no target_exp yet
    flat_p = g_pool.reshape(-1, 16)
    nw = (flat_p == 15).sum(dim=1)
    keep = (nw == 5) | (nw == 6)
    seed_rows = tables.grid_to_rows(g_pool[keep])
    print(f"Loaded {len(seed_rows):,} anonymous-wall squeeze start boards (5-6 walls, build 2^{args.target_exp})")

    model = AlfaynNGPNet(hash_bits=16, d6=4, d4=4, mlp_dim=160, mlp_layers=3).to(dev)
    ema_model = copy.deepcopy(model).eval()
    for prm in ema_model.parameters():
        prm.requires_grad_(False)
    print(f"AnonSqueezeNet: {count_params(model):,} params ({count_params(model)*2/1e6:.2f} MB BF16)")

    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=1e-5)
    N = args.num_envs
    rows = seed_rows[torch.randint(0, len(seed_rows), (N,), device=dev)]

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    t0 = time.time()
    wins = losses = 0

    for step in range(1, args.steps + 1):
        model.eval()
        with torch.no_grad():
            for _ in range(2):
                after_r, _, valid = tables.all_4_moves(rows)
                g_cur = tables.rows_to_grid(rows).reshape(N, 16)
                won = (g_cur == args.target_exp).any(dim=1)
                dead = (~valid.any(dim=1)) & (~won)
                done = won | dead
                if done.any():
                    wins += int(won.sum().item())
                    losses += int(dead.sum().item())
                    nd = int(done.sum().item())
                    rows[done] = seed_rows[torch.randint(0, len(seed_rows), (nd,), device=dev)]
                    after_r, _, valid = tables.all_4_moves(rows)
                v_idx = valid.nonzero(as_tuple=False)
                a_leg = after_r[v_idx[:, 0], v_idx[:, 1]]
                a_can = canonicalize_d4(tables.rows_to_grid(a_leg))
                with torch.amp.autocast("cuda", dtype=torch.bfloat16):
                    _, ml = model(a_can)
                    p_leg = torch.sigmoid(ml[:, 4].float())
                sc = torch.full((N, 4), -1e9, device=dev)
                sc[v_idx[:, 0], v_idx[:, 1]] = p_leg
                act = sc.argmax(dim=1)
                rows = tables.spawn_random(after_r[torch.arange(N, device=dev), act])

        b_rows = rows[torch.randint(0, N, (args.batch_boards,), device=dev)]
        a1_rows, v1, tp, best_d = exact_squeeze_targets(ema_model, tables, b_rows, target_exp=args.target_exp)

        model.train()
        opt.zero_grad(set_to_none=True)
        v1_idx = v1.nonzero(as_tuple=False)
        a1_leg = a1_rows[v1_idx[:, 0], v1_idx[:, 1]]
        a1_can = canonicalize_d4(tables.rows_to_grid(a1_leg))
        tp_leg = tp[v1_idx[:, 0], v1_idx[:, 1]]

        with torch.amp.autocast("cuda", dtype=torch.bfloat16):
            sc_leg, ml_leg = model(a1_can)
            loss_v = F.binary_cross_entropy_with_logits(ml_leg[:, 4].float(), tp_leg)
            sc_mat = torch.full((args.batch_boards, 4), -1e4, device=dev, dtype=sc_leg.dtype)
            sc_mat[v1_idx[:, 0], v1_idx[:, 1]] = sc_leg
            loss_r = F.cross_entropy(sc_mat.float(), best_d)
            loss = loss_v + 0.3 * loss_r
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 2.0)
        opt.step()

        with torch.no_grad():
            for ps, pe in zip(model.parameters(), ema_model.parameters()):
                pe.data.mul_(0.99).add_(ps.data, alpha=0.01)

        if step % 200 == 0:
            tot = max(1, wins + losses)
            print(
                f"squeeze step {step:4d}/{args.steps} | {time.time()-t0:5.1f}s | "
                f"loss {loss.item():.4f} | win(512): {100*wins/tot:.2f}% ({wins}/{tot})",
                flush=True,
            )
            wins = losses = 0

    torch.save({"step": args.steps, "model": ema_model.state_dict(), "args": vars(args)}, out_dir / "latest.pt")
    print(f"Saved AnonSqueezeNet to {out_dir / 'latest.pt'}")


if __name__ == "__main__":
    main()
