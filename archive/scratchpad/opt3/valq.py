# data agent 2026-11-24: value lost when the stored win probabilities are quantised (u8, u16, 8-bit log-odds).
# Exact data: a blku probe file (board, value, 4 move values = exact afterstate values, -1 illegal, turn).
# Proxy: each move value is quantised and the move is chosen on the codes (ties: first in the order L, R, U, D).
# A 2-ply reader averages several quantised child values, whose errors partly cancel, so quantising the move value itself
# is the larger error (an upper bound for the same code).
import sys, numpy as np
rows = [l.split() for l in open(sys.argv[1])]; v = np.array([[float(x) for x in r[2:6]] for r in rows]); legal = v >= 0
keep = legal.sum(1) >= 2; v = v[keep]; legal = legal[keep]; n = len(v)
best = np.where(legal, v, -9).max(1)
def q_lin(x, bits): m = (1 << bits) - 1; return np.round(np.clip(x, 0, 1) * m) / m
def q_logit(x, L):
    e = 1e-12; z = np.log(np.clip(x, e, 1 - e) / (1 - np.clip(x, e, 1 - e))); c = np.round((np.clip(z, -L, L) + L) / (2 * L) * 255); z2 = c / 255 * 2 * L - L; return 1 / (1 + np.exp(-z2))
arms = [('f32 (exact)', v), ('u16 linear', q_lin(v, 16)), ('u12 linear', q_lin(v, 12)), ('u10 linear', q_lin(v, 10)), ('u8 linear', q_lin(v, 8))] + [(f'8-bit log-odds, |z| <= {L}', q_logit(v, L)) for L in (6.0, 9.2, 12.0)]
print(f"{n} boards with two legal moves or more; mean best move value {best.mean():.5f}")
for name, qv in arms:
    qq = np.where(legal, qv, -9); ch = qq.argmax(1); loss = best - v[np.arange(n), ch]; err = np.abs(np.where(legal, qv - v, 0)).max(1)
    print(f"  {name:28s}: mean value lost {loss.mean():.2e} a decision, {100*(loss > 1e-9).mean():.3f}% of decisions lose, largest loss {loss.max():.4f}; "
          f"x124 decisions a game: {124*loss.mean():.2e}; mean |code - value| {err.mean():.2e}")
