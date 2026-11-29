"""Alfayn-2 Neural Value Network: Compact, D4-Canonical, TensorCore-Native 4x4 Architecture.

Design goals:
  1. Ultra-compact (<1.5 MB in FP16/BF16 -> 100% resident in RTX 4060 24 MB L2 cache!).
  2. Global board reasoning: combines 2D local convolutions (adjacent merges & corner blocks)
     with Axial Row/Column Mixing + Full 16-Token Self-Attention (sees chains, snakes, 2442
     formations, and distant merge paths across the entire 4x4 grid!).
  3. Multi-milestone Win-Probability Heads:
       Outputs logits for reaching [2048, 4096, 8192, 16384, 32768] (exp 11..15)
       PLUS a continuous expected-progress value head for smooth tie-breaking and fast bootstrapping.
  4. Zero formation lock-in: generalizes smoothly to ANY unseen afterstate during deep expectimax!
"""

from __future__ import annotations

import torch
import torch.nn as nn
import torch.nn.functional as F


MILESTONE_EXPS = (11, 12, 13, 14, 15)  # 2048, 4096, 8192, 16384, 32768


class ConvAxialBlock(nn.Module):
    """Hybrid 2D Conv + 16-token Multi-Head Self-Attention block for 4x4 grids."""

    def __init__(self, dim: int, num_heads: int = 4, mlp_ratio: int = 2):
        super().__init__()
        self.dim = dim
        self.num_heads = num_heads
        self.head_dim = dim // num_heads

        # Local 3x3 depthwise-separable / grouped conv for immediate neighbor merge structure
        self.conv_norm = nn.LayerNorm(dim)
        self.conv = nn.Conv2d(dim, dim, kernel_size=3, padding=1, groups=4)
        self.conv_proj = nn.Linear(dim, dim)

        # Global 16-token self-attention (16x16 attention matrix is tiny & blazing fast on Tensor Cores!)
        self.attn_norm = nn.LayerNorm(dim)
        self.qkv = nn.Linear(dim, dim * 3, bias=False)
        self.attn_proj = nn.Linear(dim, dim)

        # SwiGLU / GELU FFN
        self.mlp_norm = nn.LayerNorm(dim)
        hidden = dim * mlp_ratio
        self.fc1 = nn.Linear(dim, hidden)
        self.fc2 = nn.Linear(hidden, dim)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        # x: (B, 16, D)
        B, N, D = x.shape

        # 1. Local 2D conv residual
        h = self.conv_norm(x).transpose(1, 2).reshape(B, D, 4, 4)
        h = F.gelu(self.conv(h)).reshape(B, D, 16).transpose(1, 2)
        x = x + self.conv_proj(h)

        # 2. Global 4x4 self-attention residual
        h = self.attn_norm(x)
        qkv = self.qkv(h).reshape(B, N, 3, self.num_heads, self.head_dim).permute(2, 0, 3, 1, 4)
        q, k, v = qkv[0], qkv[1], qkv[2]
        attn = F.scaled_dot_product_attention(q, k, v)
        attn = attn.transpose(1, 2).reshape(B, N, D)
        x = x + self.attn_proj(attn)

        # 3. FFN residual
        x = x + self.fc2(F.gelu(self.fc1(self.mlp_norm(x))))
        return x


class AlfaynNet(nn.Module):
    """D4-canonical 4x4 afterstate value network predicting multi-milestone win probabilities."""

    def __init__(self, dim: int = 96, depth: int = 4, num_heads: int = 4):
        super().__init__()
        self.dim = dim
        self.tile_emb = nn.Embedding(16, dim)
        self.pos_emb = nn.Parameter(torch.randn(1, 16, dim) * 0.02)

        # Explicit board-level scalar feature projection (empty_cnt, tile_sum_norm, mergeable_pairs, max_exp_norm)
        self.global_proj = nn.Sequential(
            nn.Linear(6, dim),
            nn.GELU(),
            nn.Linear(dim, dim),
        )

        self.blocks = nn.ModuleList([ConvAxialBlock(dim, num_heads=num_heads) for _ in range(depth)])
        self.norm = nn.LayerNorm(dim)

        # Pool: concatenate mean-pool, max-pool, and top-left corner token -> 3*dim
        head_in = dim * 3
        self.head_mlp = nn.Sequential(
            nn.Linear(head_in, dim * 2),
            nn.GELU(),
        )
        # 5 milestone logits: P(reach 2048, 4096, 8192, 16384, 32768)
        self.milestone_head = nn.Linear(dim * 2, len(MILESTONE_EXPS))
        # Continuous normalized expected remaining tile-sum / progress head (for dense early gradient)
        self.progress_head = nn.Linear(dim * 2, 1)

        self.register_buffer(
            "_tile_vals",
            torch.tensor([0.0] + [float(1 << i) for i in range(1, 16)], dtype=torch.float32),
            persistent=False,
        )

    def _board_features(self, grid: torch.Tensor) -> torch.Tensor:
        """Compute 6 fast, high-signal global board features from (B, 4, 4) int64 grid."""
        flat = grid.reshape(-1, 16)
        empty = (flat == 0).float().sum(dim=-1) / 16.0
        tsum = self._tile_vals[flat].sum(dim=-1) / 32768.0
        max_e = flat.max(dim=-1).values.float() / 15.0

        # Adjacent equal non-zero pairs (horizontal + vertical) -> direct merge capacity!
        h_pairs = ((grid[:, :, :3] == grid[:, :, 1:]) & (grid[:, :, :3] > 0)).float().sum(dim=(1, 2)) / 12.0
        v_pairs = ((grid[:, :3, :] == grid[:, 1:, :]) & (grid[:, :3, :] > 0)).float().sum(dim=(1, 2)) / 12.0

        # Distinct non-zero tile ranks (measures chain clutter / register pressure)
        # Fast approximation via sum of (count > 0) using one_hot
        distinct = (F.one_hot(flat, 16)[:, :, 1:].any(dim=1)).float().sum(dim=-1) / 15.0

        return torch.stack([empty, tsum, max_e, h_pairs, v_pairs, distinct], dim=-1)

    def forward(self, grid: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor]:
        """Forward pass on (B, 4, 4) canonicalized int64 grid.

        Returns:
            milestone_logits: (B, 5) logits for reaching [2048, 4096, 8192, 16384, 32768]
            progress_val:     (B,) expected normalized final tile sum (tile_sum / 32768.0)
        """
        B = grid.shape[0]
        flat = grid.reshape(B, 16)
        x = self.tile_emb(flat) + self.pos_emb
        g = self.global_proj(self._board_features(grid)).unsqueeze(1)
        x = x + g

        for blk in self.blocks:
            x = blk(x)
        x = self.norm(x)

        pooled = torch.cat([x.mean(dim=1), x.amax(dim=1), x[:, 0]], dim=-1)
        h = self.head_mlp(pooled)
        milestone_logits = self.milestone_head(h)
        progress_val = self.progress_head(h).squeeze(-1)
        return milestone_logits, progress_val

    @torch.no_grad()
    def scalar_value(
        self,
        grid: torch.Tensor,
        weights: torch.Tensor | None = None,
    ) -> torch.Tensor:
        """Compute scalar planning value for Expectimax search.

        Combines weighted milestone win probabilities (heavily prioritizing P(32768))
        with a tiny progress tie-breaker so the player always makes smooth progress.
        """
        logits, prog = self.forward(grid)
        probs = torch.sigmoid(logits)
        if weights is None:
            # Dominant priority on 32768, smooth curriculum from 2048..16384
            # P(32768) has weight 10.0, P(16384) 2.0, P(8192) 0.5, P(4096) 0.15, P(2048) 0.05
            w = torch.tensor([0.05, 0.15, 0.5, 2.0, 10.0], device=grid.device, dtype=probs.dtype)
        else:
            w = weights.to(device=grid.device, dtype=probs.dtype)
        return (probs * w).sum(dim=-1) + 0.1 * prog


def count_params(model: nn.Module) -> int:
    return sum(p.numel() for p in model.parameters())
