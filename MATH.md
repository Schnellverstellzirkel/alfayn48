# Provable facts about 4x4 2048

Formal proofs in Lean 4 (core library, no Mathlib) are in /mnt/steamlibrary/g2048math:
- Popcount.lean: popcount is subadditive, and `tiles_ge_pc` (lemma 1). Standard axioms only.
- Minimal.lean: `min_nodup` (lemma 7). Standard axioms only.
- Ceiling.lean: `reach_le` (no tile above 2^(c+1) on c cells, for every c >= 2) and `avoid_lt` (without a 4 spawn at half-sum 2^c - 2, the half-sum stays below 2^c, for every c >= 3), with `board16` as the 4x4 case. Standard axioms only.
- Split.lean: the merge pass keeps the row sum and removes one tile per merge (`mergeRow_sum`, `mergeRow_len`, `move_sum`), and the facts about table splits of Lemma 104.
- Move.lean: the move rule (drop empties, merge equal neighbours from the moving side once each, pad with empties) keeps the row sum and the row length, for rows of any length, and moving every row of a board keeps the board sum (`slide_sum`, `slide_length`, `slideRight_sum`, `board_sum`). Standard axioms only. An eval checks the rule against the game on sample rows.
The step from the real game to the walk model is now proved for moves (they keep h). The other half, that a spawn needs an empty cell, is the game's definition.

Notation: S is the sum of all tiles on the board, and h = S/2. A move never changes S. A spawn adds 2 (probability 0.9) or 4 (probability 0.1), so h goes up by 1 or 2 each turn, and the steps are independent of how the player plays. Kaneko and Yamashita (arXiv 2510.04580) call S the age.

## Lemma 1 (minimum tile count)

A board with sum S holds at least popcount(h) tiles. So at most 16 - popcount(h) cells are empty.

Proof. Each tile is a power of two of at least 2, so tile/2 is a power of two of at least 1, and these halves sum to h. Any multiset of powers of two with sum h has at least popcount(h) elements, because merging two equal elements lowers the count by one and keeps the sum, and the process ends at the binary expansion of h, which has popcount(h) elements. QED.

Checked on 3,000 simulated games (math/check.py): no board broke the bound.

## Theorem 2 (largest tile, and the 131072 ceiling)

1. If h = 2^16 - 1, the game is over. By lemma 1 the board then holds 16 tiles, all different (2, 4, ..., 65536), so nothing can merge and nothing can spawn.
2. So h passes 2^16 - 1 only by jumping from h = 2^16 - 2 with a 4 spawn. That spawn is possible, because popcount(2^16 - 2) = 15 leaves one empty cell.
3. A 131072 tile needs S >= 2^17, so h >= 2^16, so it needs that exact jump. No tile above 131072 can exist: h = 2^17 - 3 and h = 2^17 - 2 both have popcount 16, so the board is full and the walk stops there, and h = 2^17 - 1 is reachable only from those two. So h <= 2^17 - 2 forever. (An earlier version of this note gave a wrong reason here. It said every number between 2^17 - 2^15 and 2^17 has popcount at least 16, which is false: 2^17 - 2^15 has popcount 2. The Lean proof caught it.)
4. For every strategy, P(131072 ever appears) <= P(h visits 2^16 - 2) x 0.1 = (10/11) x 0.1 = 1/11, about 9.09%.

The visit probability of a far point for steps 1 or 2 is a renewal probability, u_n = 0.9 u_(n-1) + 0.1 u_(n-2), and it converges to 1/E[step] = 1/1.1 with error (-0.1)^n. Computed exactly in math/walk.py: 0.909090...

This is the first upper bound on the 4x4 game that does not depend on play. It is loose, because it ignores the board geometry completely.

## Corollary 3 (forced bottlenecks)

With probability 10/11 the game lands exactly on h = 2^m - 1 before the first 2^(m+1) tile can exist. At that moment the board holds at least m tiles. For 65536 (m = 15) that means at least 15 tiles, and at most 1 empty cell. With exactly 15 tiles, the board is the perfect chain 2, 4, 8, ..., 32768 plus one hole. The next spawn fills that hole, and the game survives only if the new tile sits next to its equal.

Away from the exact point, the squeeze lasts a long time. Over the last 1,024 ages before 65536 can exist (about 930 moves), the board holds at least 10 tiles on average. Over the last 64 ages it holds at least 12 on average.

Use: the hard positions are exactly predictable from S alone. They are the boards with h just below a power of two. A training bank or an exact endgame search should target them. On a nearly full board the branching is small (at most 2 empty cells, so at most 4 spawn outcomes per turn), so deep exact search is cheap there.

## Lemma 4 (score is a function of the final board)

score = sum over tiles of (k - 1) 2^k - 4 x (number of 4 spawns), where 2^k runs over the tiles on the board.

Proof. A tile 2^k built only from 2s has collected (k - 1) 2^k points: g(2) = 0 and g(2^k) = 2^k + 2 g(2^(k-1)). A spawned 4 has collected 0 points instead of g(4) = 4. QED. Checked: 0 failures in 3,000 simulated games.

Use: the value the network learns is E[final score] - current score, and this is a function of how far the age S will go before death. So the network is really predicting the death age. Its scale roughly doubles with each new big tile, which matches the measured stage values. Our metric is P(reach 32768), not expected score, and the two objectives can disagree. A bounded survival target, such as P(h reaches the next 2^m) learned per stage, optimizes the metric directly.

## Lemma 5 (the game is a DAG in age)

Every transition raises S by 2 or 4, so the optimal value of a board at age n depends only on boards at ages n + 2 and n + 4. Kaneko and Yamashita use this to solve 4x3. For learning, it means value errors flow only from late ages to early ages. Accuracy on late boards bounds accuracy everywhere, which supports training on banks of late boards and multi-stage weights.

## Theorem 6 (restricted play gives exact lower bounds)

Lock the bottom row: 4 tiles with no two neighbours equal, and allow only left, right and down. Left and right cannot change a full row with no equal neighbours, so the top 12 cells evolve as a 4-wide, 3-tall game with 3 moves. The bottom row changes only when "down" merges a tile into it. The best restricted strategy is a strategy of the full game, so its exact success probability is a lower bound on the optimum. If no restricted move is legal, count it as a loss, and the bound still holds.

That restricted game has 12 cells, the same size as the 4x3 game Kaneko and Yamashita solved in a few days, and fewer moves. With tiles capped below the target it is smaller still. Chaining "build the next tile in the free region, then merge it into the row" gives a provable lower bound on P(65536). The same tables give an exact endgame oracle for search. macroxue's program does this with 8-cell (2x4) tables and reaches 65536 in 3.5% of games, the best measured. 12-cell tables would be a strict superset of what fits in 2x4.

Storage is the limit. The 4x3 solve has 7.4e11 afterstates, and this disk has 15 GB free. A capped, 3-move version has to be counted before it is attempted.

## Exact solver and measured compressions (2026-11-08)

Solver: /mnt/steamlibrary/g2048math/solver (Rust, forward pass by age, then backward expectimax). It reproduces the published 3x3 count exactly: 48,713,519 states up to symmetry (Yamashita et al. 2022, quoted in Kaneko and Yamashita 2025), with optimal expected score 5468.49. Without symmetry 3x3 has 388,921,077 states.

Kaneko and Yamashita already use symmetry, a succinct (Elias-Fano style) set encoding, and a policy-only table at about 1.9 bits per state. The compressions below come on top of those.

| board | states (sym) | terminal | frozen-tile merge saves | reachable under optimal play |
|---|---|---|---|---|
| 2x3 | 21,752 | 20.6% | 9.4% | 56.5% |
| 2x4 | 4,980,767 | 17.9% | 9.6% | 42.0% |
| 3x3 | 48,713,519 | 15.2% | 9.8% | 37.9% |

- Frozen-tile merge (Lean: Frozen.lean `move_map` for one line; the "never mergeable" condition from the walk bound): tiles at or above 2^k that are all distinct, where the small tiles provably cannot build 2^k, are replaced by walls. Exact: the largest value spread inside a merged class is 1.1e-13 (float rounding). It saves about 10% at every size measured.
- Weak solution: to play optimally you only need the states optimal play can reach. That is 38% of 3x3 states, and the share falls with board size (56%, 42%, 38%).
- Terminal states (value 0) need no entry: 15% of 3x3.
- Forced or indifferent states (one legal move, or all legal moves exactly equal): 4.3% of 3x3.

## Lemma 7 (a minimal board has all tiles different)

If a board with half-sum h holds exactly popcount(h) tiles, then no two tiles are equal. Lean: Minimal.lean `min_nodup`.

Proof. If two tiles 2^a were equal, replace them by one 2^(a+1). The sum stays h and the count drops below popcount(h), which contradicts lemma 1. QED.

Use: this makes corollary 3 exact. At h = 2^m - 1 with m tiles, the tiles are 2, 4, ..., 2^m, each once. At the 131072 bottleneck h = 2^16 - 2, a board with a free cell holds exactly 15 tiles, and they are 4, 8, ..., 65536, each once.

## How tight are the walk bounds? Exact answers on small boards (2026-11-08)

Program: /mnt/steamlibrary/g2048math/solver `reach W H T sym`. It computes the exact optimal probability of ever making the tile 2^T, with boards that hold 2^T counted as won. The walk bound is the best any strategy could do if only lemma 1 limited the game: the half-sum walk dies when popcount(h) + 1 exceeds the number of cells c. For the top tile 2^(c+1) this is the 1/11 of theorem 2.

| board | cells c | tile | optimal P | walk bound | optimal / bound |
|---|---|---|---|---|---|
| 2x2 | 4 | 16 = 2^c | 0.9625 | 1 | 0.96 |
| 2x2 | 4 | 32 = 2^(c+1) | 0.0829 | 0.0909 | 0.91 |
| 2x3 | 6 | 64 = 2^c | 0.9393 | 1 | 0.94 |
| 2x3 | 6 | 128 = 2^(c+1) | 0.0570 | 0.0909 | 0.63 |
| 2x4 | 8 | 128 = 2^(c-1) | 0.9973 | 1 | 1.00 |
| 2x4 | 8 | 256 = 2^c | 0.8698 | 1 | 0.87 |
| 2x4 | 8 | 512 = 2^(c+1) | 0.0246 | 0.0909 | 0.27 |
| 3x3 | 9 | 256 = 2^(c-1) | 0.9957 | 1 | 1.00 |
| 3x3 | 9 | 512 = 2^c | 0.7368 | 1 | 0.74 |
| 3x3 | 9 | 1024 = 2^(c+1) | 0.01134 | 0.0909 | 0.12 |

Single rows (1 x c) collapse much faster: the top tile 2^(c+1) has probability 4.8e-2, 1.7e-2, 3.9e-3, 1.7e-4, 4.9e-7, 1.0e-11 for c = 3 to 8. So geometry matters, and a line is the worst shape.

Reading for 4x4 (c = 16), where 32768 = 2^(c-1), 65536 = 2^c and 131072 = 2^(c+1):
- The tile 2^(c-1) is almost certain under optimal play on every 2D board solved (99.6% or more). This supports the view that optimal 4x4 play makes 32768 nearly always. The best programs reach 80%.
- The tile 2^c falls slowly with c: 0.96, 0.94, 0.87, 0.74. The walk bound says nothing here (it is 1), so any useful upper bound on P(65536) must come from geometry.
- The top tile 2^(c+1) falls fast below 1/11: the ratio is 0.91, 0.63, 0.27, 0.12. So the true P(131072) on 4x4 is most likely far below 9%. The four points are too few to extrapolate a number.

## Does training on score cost us anything? Exact answer on small boards (2026-11-08)

Our networks learn expected score, but we measure P(reach 32768). Program: solver `objective W H T sym`. It solves the score-optimal policy exactly, then computes that policy's exact P(reach 2^T), and compares it with the best possible P.

| board | tile | P under the score-optimal policy | best possible P | relative loss |
|---|---|---|---|---|
| 2x3 | 64 = 2^c | 0.93869 | 0.93926 | 0.06% |
| 2x3 | 128 = 2^(c+1) | 0.05471 | 0.05699 | 4.0% |
| 2x4 | 128 = 2^(c-1) | 0.99724 | 0.99731 | 0.01% |
| 2x4 | 256 = 2^c | 0.86965 | 0.86976 | 0.01% |
| 2x4 | 512 = 2^(c+1) | 0.01863 | 0.02464 | 24% |
| 3x3 | 512 = 2^c | 0.73665 | 0.73677 | 0.02% |
| 3x3 | 1024 = 2^(c+1) | 0.01112 | 0.01134 | 2.0% |

(2x2: no loss at all. The 3x3 score policy reproduces the published 5468.49.)

Reading for 4x4: our targets 32768 and 65536 are the tiles 2^(c-1) and 2^c. There, maximizing score loses at most 0.06% of the success rate, on every board solved. The score move is wrong for the target in 2 to 3% of decisions, but those decisions barely matter. So the score objective is not why we trail the published 30%, and changing the reward to a survival target would not help. The objective only matters for the very last tile, 2^(c+1) (131072 on 4x4), where it costs up to 24%.

## Where our games die (2026-11-08)

Data: 2000 greedy games of the main8 combo network (23.15% at 32768). Final half-sum estimated as 2.2 + 1.1 x moves (one spawn per move; the error is about 0.3 x sqrt(moves), about 40).

| band of h | deaths by tenth of the band, low to high |
|---|---|
| 2^12 to 2^13 | 6, 9, 8, 12, 15, 10, 10, 32, 39, 102 |
| 2^13 to 2^14 | 54, 28, 46, 43, 100, 58, 71, 128, 169, 459 |

459 of 2000 games (23%) die in the last 10% before h = 2^14, which is where a 32768 tile first becomes possible. 287 die in the last 2% alone, against 38 in an equally wide window 8 to 10% below. This is the squeeze of corollary 3, measured: the board must hold at least 13 or 14 tiles there. Converting half of these deaths would add about 11 points at 32768.

Test running: eval method `1s3` plays 1-ply, but 3-ply inside the window (h in the last 10% below a power of two of at least 2^12).
Result (1000 paired games, combo network): 1-ply 21.9%, 1s3 33.6%, 3-ply everywhere 50.8% at 32768. Deep search only inside the window adds 11.7 points (245 games gained, 128 lost, p < 1e-4), as the death count predicted. The window holds about a tenth of the moves, so it buys 40% of the 3-ply gain for a fraction of the cost. Next: 3-ply everywhere with 5-ply inside the window (`3s5`).

## 3x3 lab: is our gap the network or the training? (2026-11-08)

Program: solver `lab NETS MODE GAMES ALPHA ROUNDS [ALPHA_END]`. Each round, the network's greedy policy is scored exactly by a full backward pass over all 48.7M states (optimal: E[score] 5468.49, P(512) = 0.7367).

| network | training | games | E[score] / optimal | P(512) / optimal |
|---|---|---|---|---|
| 3 small tuples (3, 3, 4 cells), 74k weights | TD(0), rate 0.1 | 4M | 41% | 8.9% |
| two 6-tuples, 33.6M weights (like our 4x4 nets) | TD(0), rate 0.1 | 0.5M | 80% | 77% |
| same | TD(0), rate 0.1 | 4M | 84.3% | 82.1% |
| same | regression on exact values, optimal-play positions | 0.2M | 25% | 4.3% |
| same | regression on exact values, its own play's positions | 1M | 47% | 29% |

Findings:
- Network size matters a lot. With the small tuples TD cannot get past 9% of optimal.
- With 6-tuples, TD(0) gets to 82% of the optimal success rate and is still rising slowly.
- Regressing the same network onto the exact optimal values gives much worse play than TD, even on its own positions. A network that cannot fit V* exactly does better with values that are consistent with its own play (the TD fixed point) than with a least-squares approximation of the true values. For 4x4 this argues against distilling from a stronger teacher's values (search, endgame tables) as plain regression targets.

Running: the same 6-tuple TD with the rate decayed 0.1 to 0.01 and 0.1 to 0.001, to see whether lowering the rate hurts on 3x3 too, as it did for main8.

Rate schedules on 3x3 (6-tuples, zero init, 8 rounds of 500k games, P(512) as % of optimal after each round):
- constant 0.1: 77.0, 77.9, 80.5, 78.6, 80.0, 80.4, 81.3, 82.1
- 0.1 decayed to 0.01: 77.0, 79.8, 81.2, 82.0, 82.0, 82.1, 82.7, 83.6
- 0.1 decayed to 0.001: 77.0, 79.6, 80.1, 82.3, 82.5, 82.7, 83.0, 82.6

Lowering the rate does not hurt on 3x3. It helps a little (83.6% against 82.1%) and smooths the curve. So the main8 drop at the 1/1000 rate is not a property of TD with a small rate. Running: the same with optimistic init (10,000 per position, about 2x the optimal expected score, like main8's 320k).

## Lemma 8 (safety horizon) (2026-11-09)

A move never lowers the number of empty cells. In a row, the move drops the empties, merges equal neighbours, and pads with empties, so the tile count can only fall (Move.lean, `slide_tiles`). A spawn fills exactly one cell. So after k turns a board that started with e empty cells still has at least e - k of them. A board with an empty cell always has a legal move: take an empty cell next to a tile, and the move from the tile toward it changes that line. Consequences:
- Under any play, a board with e empty cells survives at least e more turns.
- A game dies only when a spawn fills the last empty cell of an afterstate and no two neighbours are equal.
- In search, the "no legal move" leaf can appear below a chance node with e empties only at depth e or more. A loss inside a shallow search is only possible on near-full boards.

## Lemma 9 (empty cells in the window) (2026-11-09)

For x < 2^m, pc(2^m - 1 - x) + pc(x) = m (Window.lean, `pc_compl`, by induction on m). So in the last 2^j ages before the exact point h = 2^m - 1, pc(h) >= m - j (`window_pc`), and by lemma 1 the board holds at least m - j tiles, leaving at most 16 - m + j empty cells.

For the 32768 bottleneck (m = 14): the last 2 ages leave at most 3 empty cells, the last 8 leave at most 5, and the last 64 leave at most 8. For 65536 (m = 15): at most 2, 4 and 7. A chance node with e empty cells has at most 2e spawn outcomes and at most 8e children, so search on these boards is provably narrow. Depth that would be unaffordable on an open board is cheap there, so the search should pick its depth from the empty count. The measured cost by empty count is below.

Measured (combo net, 6,826 boards sampled every 25 moves of greedy play after the first 16384, median CPU leaf evaluations per move with the leaf cache):

| empty cells | boards | ply 4 | ply 5 | ply 6 | cost ratio ply 5 / ply 4 |
|---|---|---|---|---|---|
| 0 | 170 | 1,918 | 16,332 | 116,791 | 8.3 |
| 1 | 867 | 3,327 | 27,108 | 207,583 | 8.4 |
| 2 | 1,702 | 5,434 | 47,836 | 387,619 | 8.8 |
| 3 | 2,028 | 7,992 | 74,889 | 624,668 | 9.4 |
| 4 | 1,135 | 10,377 | 106,194 | about 980,000 | 10.3 |
| 6 | 226 | 15,844 | 178,886 | about 1,800,000 | 11.2 |

The cost falls with the empty count, but less than the 8e bound suggests, because merges inside the tree reopen cells. A board with 0 or 1 empty cells searches one ply deeper for the cost of a board with 4 to 6. In this sample 15% of late boards have at most 1 empty cell. So depth by empty count buys about one extra ply on the tightest boards, which are the boards where games die (lemma 8).

## Tools: what search can and cannot fix (2026-11-09)

Search.lean proves, for integer values and natural weights (standard axioms only):
- `lmax_close`: if two lists of child values differ pointwise by at most e, their maxima differ by at most e.
- `wsum_close`: if two chance nodes have the same weights (total W) and their children differ by at most e, the weighted sums differ by at most W e, so the normalised averages differ by at most e.
- `lmax_shift`, `wsum_shift`: adding the same constant c to every child adds exactly c to a max and exactly W c to a weighted sum.

By induction over the tree, an expectimax search of any depth has error at most the worst leaf error, and a uniform bias in the leaves comes out of the search unchanged. Write the network error at a leaf as a bias part shared by nearby positions plus a noise part. A chance node averages its children, so the independent noise shrinks with depth, but the shared bias passes through untouched. So deeper search helps only until the noise part is gone. After that, the remaining error is the bias of the network, and more depth buys nothing. This matches our measurements (3 to 5 ply +9 points, 5 to 6 ply nothing) and Guei et al.'s remark that their search "saturated around 5-ply". The lever after 5 ply is the network's bias on late boards, which is a training problem.

## Lemma 10 (the biggest tile never shrinks) (2026-11-09)

Move.lean, `slide_dom`: every tile of a row is at most some tile of the moved row (a merge makes a + a >= a, and the padding zeros only appear in a row that already had a tile). A spawn only adds a tile. So "the board holds a tile >= 2^k" is permanent once true.

Consequence for multi-stage networks. With stages "max tile < 16384" and "max tile >= 16384", every successor of a late board is a late board. The late network's TD targets involve only late boards, so it can be trained on its own from a bank of 16384 boards (Guei et al. do exactly this, 100M games per stage), and the early network sees the late one only at the boundary. TDL2048's third stage ("a 16384 and an 8192") is not absorbing: two 8192s merge into a second 16384, the 8192 is gone, and the board falls back to stage 1. Its targets then mix two networks in both directions. This is a structural reason our 3-stage network did worse under search than the 2-stage combo (48.6% vs 53.4% at 3-ply on the same 500 games), and why Guei et al. found a third stage added under 2%.

## Lemma 11 (float32 rounding biases TD at low rates) (2026-11-09)

A weight w stored in float32 changes by round(w + d) - w, where round is round-to-nearest. If |d| < ulp(w)/2 the update is lost, and for ulp/2 < |d| < 3 ulp/2 it becomes exactly one ulp. Optimistic init puts our weights near 5,000 (320k/64), where ulp is 2^-11 to 2^-10, so at the per-weight rate 1.5625e-5 any TD error below about 16 to 31 points is lost. The loss is not symmetric in effect because 2048's TD errors are skewed: most transitions have small positive errors and deaths have large negative ones. The small positives vanish, the large negatives survive, and the expected update becomes negative even when the expected TD error is positive.

Measured on main8_e75M (src/bin/fp32check.rs, 30 greedy games, 414k transitions, weights frozen):

| per-weight rate | intended net change | actual net change after float32 rounding | error share |
|---|---|---|---|
| 1.5625e-3 | +9,901 | +9,910 | 0.2% |
| 1.5625e-4 | +990 | +905 | 1.6% |
| 1.5625e-5 | +99 | -237 | 9.4% |

At the final TDL2048 rate, rounding reverses the sign of the net update. This explains the main8 regression in the final stage (19.65% to 14.0% at 1-ply over 25M games, with a steady fall of the training-time 32768 rate) that the Hogwild and untouched-weight tests did not. Fix: double-precision weights during training (G2048_W64), saved as float32 for play. Test running (runs/w64e75.sh): the same stage from main8_e75M with double weights.

## Where the network's error is (2026-11-09)

src/bin/calib.rs: 600 greedy games with the combo net, mean of V(afterstate) minus the realized future score (TD's target for its own policy, so the mean should be 0):

| stage | h below the next power of two | bias |
|---|---|---|
| 1 | 50-80% | +20,239 |
| 1 | 90-95% | +24,638 |
| 1 | last 2% | +23,712 |
| 2 | 50-80% | +30,643 |
| 2 | 90-95% | +38,618 |
| 2 | 95-98% | +47,681 |
| 2 | last 2% | +51,113 |

(Standard errors here treat positions as independent, so they are too small; the trend over 600 games is still clear.)

In the late stage, in the last 10% of the window, the bias is flat in the number of empty cells: +42,622 at 1 empty cell, +43,089 at 3, +43,765 at 6. So the optimism is a function of h and the stage, not of the board's shape. Sibling moves share h (moves keep the sum), and spawn children differ in h by only 1 or 2, so by `lmax_shift` and `wsum_shift` this bias cancels out of every decision at every depth. It is harmless for play.

The likely source is the maximization bias of greedy TD targets (Thrun and Schwartz 1993; van Hasselt 2010, double Q-learning): the target max over moves of (r + V) has expectation above the max of the expectations when V is noisy. It grows where values are least accurate, which is the late window.

Reading: the error that does change decisions is the shape-dependent part. It is correlated between neighbouring positions (they share n-tuple features), so chance-node averaging does not remove it, which is consistent with search saturating at 5 ply. Terauchi, Kubota and Matsuzaki (TAAI 2023, strongly solved Mini 2048) report the same picture from exact values: expectimax with an n-tuple network evaluates late positions poorly, and Monte Carlo search does better late, since rollouts measure outcomes instead of trusting the shared bias.

## What the literature gives us (2026-11-09)

Guei, Chen and Wu, "Optimistic Temporal Difference Learning for 2048" (IEEE ToG 2022, arXiv 2111.11090), 8x6 network, V_init 320k:
- 1-stage OTD (rate 0.1, 0.01 after 50%, 0.001 after 75%, 100M games): 21.75% at 32768 with 1-ply. TC fine-tuning for the last 10%: 22.18%.
- 2-stage (second stage trained 100M games starting from 16384 boards): 30.17% at 1-ply, 57.58% at 3-ply (10,000 games), 66.4% at 5-ply (100 games).
- With tile downgrading: 57.9% at 3-ply (10,000 games), 67.4% at 5-ply and 72.0% at 6-ply, both on 100 games (plus or minus 12 points).
- Their own ablation: removing multistage costs about 12 points at 6-ply, removing TC fine-tuning about 12, removing OI about 8 (100-game estimates).

Our numbers on the same 8x6 patterns: 1-stage 19.65% at 1-ply (theirs 21.75%), 2-stage combo 23.15% (theirs 30.17%), 3-ply 53.4% (theirs 57.58%), 5-ply 62.6% (theirs 66.4%, 100 games). The gap is the network, mostly the late stage (+3.5 points from our late stage against +8 from theirs). Lemma 11 is a candidate cause for both gaps: their rates are ours, and the final rate is exactly where float32 rounding reverses the update.

## Lemma 12: greedy TD targets can only overestimate (proved, MaxBias.lean)

Let each noise scenario s have a weight w_s and a vector v_s of move values (true value plus that scenario's error). Then for every move i, the weighted sum over s of v_s(i) is at most the weighted sum of max over moves of v_s. So the averaged max is at least the max over moves of the averaged values (`max_of_avg_le_avg_of_max`, standard axioms only). If the errors average to zero, the averaged values are the true values and the TD target sits above the true greedy value.

Size (Clark 1961, max of two Gaussians, checked by simulation): two moves with true gap D and independent errors of size sigma have bias s phi(D/s) - D (1 - Phi(D/s)) with s = sigma sqrt 2. That is 0.564 sigma at D = 0, 0.20 sigma at D = sigma, and 0.05 sigma at D = 2 sigma. The bias is largest where moves are close in value.

At the TD fixed point the per-step overestimates add up: the bias of V at an afterstate is the expected sum of the per-step overestimates along the future of greedy play. That matches the calib table. The bias grows into the late window, where errors are largest and decisions are closest.

Consequence for play: the bias is shared by siblings only if their futures have the same number of close decisions. A move into a position with many close decisions ahead (a risky, branchy position) gets more inflated value than a move into a quiet position. Hypothesis, not yet measured: the maximization bias pushes the network toward risk exactly at the bottleneck. The sibling test below (siberr) checks whether the late network picks measurably wrong moves. Double learning (van Hasselt 2010) removes it: one network selects the move in the target and a second network evaluates it, and the errors of the two are independent, so the expectation of the target equals the expectation of the selected move's value.

## Lemma 13: later stages train alone (corollary of Lemma 10)

Split the network into stages by thresholds on the biggest tile (stage k holds afterstates whose biggest tile is at least t_k). By Lemma 10 the biggest tile never shrinks under a move or a spawn, so every successor of a stage-k afterstate is in stage k or later. The TD target of a stage-k afterstate reads only stage k and later stages. So training the last stage never reads the earlier stages, and the last stage can be trained by itself, from pooled boards that already have its threshold tile, and then combined with any early network. The reverse is false: the early stage's targets at the crossing read the late stage, so after the late stage changes the early stage is slightly out of date near the crossing.

This is what Guei et al. do for their second stage (100M episodes from 16384 boards), and it is why our combo net (early from one run, late from another) is a valid network at all. A split that is not monotone (TDL's third stage "16384 and 8192 together") breaks the lemma: the 8192 can merge away, so that stage's targets read the stage before it.

Run: runs/s2w64.sh trains the combo's late network in 64-bit at the final rate, 90% of games from pooled 16384 boards, stage 1 frozen.

## Lemma 14: float32 accumulators of TC stop counting

TC (temporal coherence) gives each weight the rate |E|/A, with E the sum of its TD errors and A the sum of their absolute values. A float32 sum A gains nothing from an added term below ulp(A)/2, which is about A 2^-24. After N hits with mean |error| m, A is about N m, so every error below N m 2^-24 is dropped once N passes about 2^24 = 1.7e7 hits. Errors are skewed (many small positive, few large negative, Lemma 11), so the dropped part is mostly the small positive errors in both E and A, and the rate |E|/A drifts in a direction set by rounding instead of by the data.

Size: 100M games of about 18k moves each with 64 features is 1.2e14 updates over 1.3e8 weights, 8.6e5 hits per weight on average. A weight hit 20 times more often than the average passes 1.7e7. So the effect is limited to the most common weights, which are the ones every position reads.

Fix (kernels/td.cu): under W64 the accumulators E and A are 64-bit too. TC in 64-bit needs three 1.07 GB arrays for the 8x6 net, which does not fit next to the current GPU jobs (alloc failed with 3 GB free). It is built but not yet run.

## Lemma 15: weight noise at a fixed rate (LMS) (2026-11-09, Noise.lean, simulated)

Model: one value v moves by v += alpha (t - v), where the target t is the true value plus noise of variance s2. The variance obeys var' = (1 - alpha)^2 var + alpha^2 s2. Its fixed point is

    var = alpha s2 / (2 - alpha)

(`lms_fixed_point`, with alpha = p/q and denominators cleared; simulation: 0.0518 against 0.0526 at alpha 0.1, 0.00504 against 0.00503 at 0.01, 0.000501 against 0.000500 at 0.001). For the n-tuple network, alpha is the total rate (64 times the per-weight rate) and s2 is the variance of the TD error. A sparse simulation with shared weights (64 of 4096 features per sample) stays under the same formula.

Two sibling afterstates share few weights, so the noise in their difference has sd s(alpha) = sd(TD error) sqrt(2 alpha / (2 - alpha)), about sd(TD error) sqrt(alpha).

Measured (src/bin/tderr.rs, 200 greedy games, combo_w64): sd of the TD error is 1,100 to 1,500 for most of the game and 2,500 to 5,500 in the last 2% before a power of two. The median gap between the best and the second-best move is only 170 to 240 (3,200 in the last 2% of stage 2). So the gaps are small against the noise:

| total rate | noise sd on a sibling difference | decisions with a gap below that |
|---|---|---|
| 0.1 | 370 | 64% |
| 0.01 | 117 | 40% |
| 0.001 | 37 | 17% |

## Lemma 16: the cost of weight noise is proportional to the rate

A decision with true gap D between its two best moves flips with probability Phi(-D/s) when the difference carries Gaussian noise of sd s. The flip costs D. If gaps near zero have density f0, the expected cost per decision is

    integral over D of D Phi(-D/s) f0 = f0 s^2 / 4     (since the integral of u Phi(-u) over u > 0 is 1/4)

With s^2 = alpha sd(d)^2 this is f0 alpha sd(d)^2 / 4. The cost is linear in the rate. Each tenfold drop of the rate removes 90% of what is left.

Numbers: f0 is about 0.17 / 37 = 0.0047 per point, sd(d) about 1,170. At total rate 0.001 the cost is about 1.6 points of expected score per decision, about 16,000 points over the 10,000 decisions of a stage, against a game score of about 360,000. At rate 0.01 the same formula gives ten times more (the flat-density assumption is rough there, since s is close to the median gap). Those absolute numbers are an upper bound. They count every small gap as a real gap of the noiseless network, and they take the noiseless network's values as the truth.

Measured calibration (2000 paired greedy games): the step from total rate 0.01 to 0.001 in 64-bit gave +17,089 points of score (se 4,172) and +3.5 points at 32768 in one hour. By the linear law that step removed 9/10 of the noise cost at 0.01, so the cost left at 0.001 is about 17,000 / 9 = 1,900 points, not 16,000.

Test of the law (runs/avgcheck.sh): the average of 4 snapshots of the 1-stage 64-bit net, one hour apart, should remove 3/4 of the noise of the common weights (Lemma 19). Result: +178 points against the mean of the four (se 3,321), 22.75% at 32768 against 22.45 to 23.95% for the four. That is consistent with the calibrated 1,900 x 3/4 = 1,400 and rules out the 16,000 reading. Conclusion: at total rate 0.001 the noise of the common weights costs under 2,000 points of 365,000. A lower rate or more averaging buys nothing we can measure. What is left is the rare weights (Lemma 17) and the fixed point itself.

## Lemma 17: after a rate drop, a weight keeps its old noise for 1/a hits

After the per-weight rate drops from a1 to a2, the noise variance of a weight after n more hits is

    v2 + (v1 - v2) (1 - a2)^(2n)        with v_i = a_i s2 / (2 - a_i)

(simulation at a1 = 0.01, a2 = 0.001: 0.00421 against 0.00421 at n = 100, 0.00111 against 0.00111 at n = 1000). The old noise decays with a time constant of 1 / (2 a2) hits. At our final per-weight rate 1.5625e-5 that is 32,000 hits. A weight that is hit less often than that during the final stage still carries the noise of the stage before, which is 3.2 times larger in sd. Rare weights are the ones late boards read. So a fixed low rate cleans the common weights and leaves the rare weights noisy.

## Lemma 18: what temporal coherence does (Noise.lean)

TC gives each weight the rate |E| / A, with E the sum of its errors and A the sum of their absolute values.
- `tc_rate_le_one`: |E| <= A, so the rate is at most 1.
- `tc_rate_one_of_nonneg`: if all errors have the same sign, |E| = A and the rate stays at 1. A weight that is still moving in one direction keeps the full rate.
- `tc_rate_lt_one_mixed`: one error of each sign makes the rate strictly smaller.
- For independent zero-mean errors the rate falls like n^(-1/2) (simulation: 0.315 at n = 10, 0.100 at n = 100, 0.0100 at n = 10,000). A stationary target would call for 1/n (the running mean), so TC decays more slowly, which keeps it able to follow a target that still moves.

Against our schedule: TC fine-tuning at total rate 0.1 gives a weight with n hits the rate 0.1 / sqrt(n). That is above our fixed final rate 0.001 for every weight with fewer than 10,000 hits, and below it for the others. So TC is the fix that Lemma 17 asks for: rare weights keep learning fast and common weights get quiet. Guei et al. lose about 12 points at 6-ply without TC fine-tuning, but that is a 100-game estimate.

Correction (2026-11-09, src/bin/rare.rs, eval/rare_combo_w64.txt, 400 greedy games, 2.18 million late afterstates): the rare weights that TC would help are almost never read on the path. Chosen late afterstates take 0.27% of their reads from weights hit once and 0.75% from weights with fewer than 4 hits. Afterstates of rejected moves take 29.5% of their reads from weights never hit on the path. No read at all lands on a weight still at its initial value. So on-path values are well trained, and off-path values are stale, which TC cannot fix because TC only acts on weights that get updates. Guei et al. Table VI gives the same size at 1-ply: 22.18% with TC against 21.75% without. TC fine-tuning is off the list.

## Lemma 19: averaging snapshots (Noise.lean `val_add`)

The network is a sum of weights, so the value of the average of k weight files is the average of their k values. If the k snapshots sit at the same fixed point with independent noise, the average has the same expectation and 1/k of the noise variance (Polyak and Juditsky 1992, averaging of stochastic approximation iterates). Two snapshots m hits apart have noise correlation (1 - a)^m, so averaging helps only the weights with many more than 1/a hits between snapshots. For the others the snapshots are almost the same file and the average changes nothing. Averaging is free: it needs no training.


## The published second stage starts optimistic again (2026-11-09)

Guei et al. train the second stage for 100M episodes that start from 16384 boards, with its own optimistic initial value (V_init 320k) and the full schedule (0.1, then 0.01 at 50%, 0.001 at 75%, TC for the last 10%). Only the first stage is copied from the 1-stage network. Their non-optimistic 2-stage network gets 26.67% at 1-ply and the optimistic one 30.17%. Our late stage was copied and then fine-tuned at low rates, so it never explored again, and it gets 27.1%. The match with their non-optimistic number fits. runs/s2oi.sh reproduces their recipe.

## Squeeze tables (2026-11-09)

Census (src/bin/squeeze.rs, 2000 greedy games): when the tile sum is 97% of the way from 16384 to 32768, the six largest tiles sit in the same six cells in 94% of games: the top row holds 16384, 8192, 4096, 2048 and the second row starts with 1024, 512. Call these six cells the lock and the other ten cells the free cells.

**The squeeze game with parameter G.** Six different tiles, all at least 2^G, fill the lock. The free cells hold tiles below 2^G. A state is the content of the free cells, so there are at most G^10 states (3.49 billion for G = 9, the build of the second 512).

**Order of computation.** A move keeps the sum of the tiles (Move.lean) and a spawn raises it by 2 or 4 (Lemma 5). The lock is constant inside the game, so the same holds for the sum of the free tiles. The value of a state with free sum s depends only on states with free sum s + 2 and s + 4. The table is filled from the largest sum down, one pass, and all states of one sum are independent.

**Probability mode (a lower bound).** Allow only moves that change the board and leave the lock in place. The game is won when a 2^G tile is made in the free cells and lost when no allowed move is left. The table holds the exact win probability of the best allowed play.

- Proposition 20 (lower bound). Every allowed play is a play of the full game, so the table value is at most the best probability in the full game of making a 2^G tile outside the lock. Lean, Lower.lean: `lmax_sub` (fewer moves or lower move values give a lower maximum), `lmax_nonneg` (a stuck state counted as 0 is a lower bound), `wsum_mono` (lower children give a lower chance node). Induction over the sum layers gives the bound at every state.
- Proposition 21 (one table for every level). In probability mode the table does not depend on which tiles are in the lock. Free tiles are below 2^G and the locked tiles are different from each other, so no merge ever involves a locked tile (Frozen.lean `move_map` for one line). The same table serves the build of the second 512 under 16384, of the second 256 under 8192, and so on.
- Check (src/bin/sqtable.rs `check`): the table policy played 400,000 times from an empty free region wins 0.60538 (se 0.00077) for G = 4, against the table value 0.60526. G = 5: 0.60496 against 0.60485. G = 6: 0.60495 against 0.60485.
- The value from an empty free region is 0.605 for every G from 5 up. The losses are all early. With few tiles on the board only up and left keep the lock, and a lone tile next to the lock cannot move at all. In the real game those positions are easy: the player moves right and comes back. So the strict lock is too harsh on sparse boards, and probability mode alone cannot drive the player.

**Score mode (exact inside, network at the exits).** Allow every move. A move that keeps the lock and makes no 2^G tile stays inside the table. Any other move leaves the table and is worth its reward plus the network value of its afterstate. The table holds the exact expected score of the best play under those exit values.

- Proposition 22 (error bound). If the network is within e of the true value at every exit, the table is within e of the true value at every state. Lean, Search.lean: `lmax_close`, `wsum_close`, by induction over the sum layers. Inside the table there is no search horizon and no function approximation. All the error comes in through the exits.
- The exits are of two kinds. A 512 made in the free cells: the board is then one or two merges from collapsing the chain. A move that shifts the lock: the board is still in the squeeze and the network is used at 1-ply there. The second kind carries the network's late bias into the table. The play test below measures if that matters.

## Lemma 23: where a greedy TD player loses (2026-11-09, Fixed.lean)

Take one decision of the player. Q is the learned value of each move (reward plus afterstate value). Q_pi is the real value of that move followed by the player's own play. Q* is the value of that move under best play.

- Greedy TD has many fixed points. Best-play values (10, 5) and learned values (3, 5): the player picks the second move, its learned value is right, and the first move is never tried, so nothing changes (`fixed_not_opt`). A learned value that is too high gets visited and corrected. A learned value that is too low is never visited again.
- If the learned value of the chosen move a is right for the player's own play, and the learned value of another move b is at most u under Q*(b), then Q*(b) ≤ Q_pi(a) + u (`greedy_regret`). So the whole loss of the player at this decision is at most the underestimate of the best move. Errors do not add up along the game in this bound, because Q_pi(a) already is the real value of the rest of the player's game.
- If no move is valued under its best-play value, the chosen move is as good as every move (`greedy_opt`). This is the reason optimistic initial values work.

What this says about our network. rare.rs measured that the chosen late afterstates are read from well-trained weights, so the first condition holds closely. It also measured that the rejected late afterstates take 29.5% of their reads from weights the path never hits. Those are the only values that can be too low without being corrected. The training loss of the late player sits in those rejected moves. Lower rates, averaging and TC all act on the chosen moves, which fits their null results. A fresh optimistic start of the late stage (Guei et al.) acts on the rejected moves, because it puts them back above their best-play value. An exact table removes the question inside its region, because every move there has its exact value.

## Proposition 24: the table player is at least as good as the network player (2026-11-09, Compare.lean)

Number the states so that every move and every spawn goes to a larger number (Lemma 5: the tile sum grows). A backup computes the value of a state from the values of later states. The best-move backup and the fixed-move backup of a policy are both monotone.

- Comparison principle (`dag_compare`). If W is at most its own backup, V is at least its own backup, and W ≤ V on the final states, then W ≤ V everywhere. `compare_ops` is the form with two backups, one above the other.

Let pi be the network player and V_pi its real expected score. Let R be the table region. Solve the table with V_pi at the exits and call the result U. Let pi' play the table move inside R and the move of pi outside.

- U ≥ V_pi on R. Following pi inside R is one of the plays the table maximizes over. This is `compare_ops` with the best-move backup against the backup of pi.
- V_pi' ≥ U on R and V_pi' ≥ V_pi outside R. Proof. Put W = U on R and W = V_pi outside. On R the backup of pi' applied to W gives U back, by the definition of the table. Outside R the backup of pi' applied to W is the backup of pi with some values raised from V_pi to U, so it is at least V_pi. So W is at most its own backup under pi', and V_pi' equals its own backup. `dag_compare` gives W ≤ V_pi'. QED.

So with exact exit values the table can only raise the expected score, at every state, and the raise inside R is at least U - V_pi. The same argument covers a chain of tables and repeated rounds: solve the table, learn the value of the new player, solve again. Every round is at least as good as the one before, and the game is finite, so the rounds stop at a player that no table round can improve.

What is not exact in practice: the table uses the network's estimate at the exits, not V_pi. Two errors come in. First, Lemma 23: the estimate can be too low on moves the network never plays, and a break of the lock is such a move. Second, Lemma 12: the table takes a maximum over many exits, so it steers toward exits whose estimate is too high. Proposition 22 bounds the sum of both by the worst exit error.

## What the table player does (2026-11-09)

Play test, 2000 games at 1-ply (eval/sqplay_top14_1ply.txt, eval/sqdiag_top14_1ply.txt, eval/sqsearch_top14_1ply.txt):

- Network alone 26.85% at 32768. With the table 33.40% (73 lost, 204 gained, p below 0.0001). 819 games enter the table region. The network converts 64.2% of them and the table player 80.2%.
- The table value is 48,000 above the 1-ply network value on average, out of about 170,000 to 250,000. The table move differs from the network move on 31% of moves.
- The table never leaves through the goal exit. It plays about 219 moves inside, builds the tiles for the second 512 (the free tiles sum to 524 at the median exit), and then leaves once through a move that shifts the lock. The network values that move above every move that stays inside. The reason is the layout. The lock is row-major: 16384, 8192, 4096, 2048 in the top row and 1024, 512 under the first two. The chain can only collapse if the second row merges toward the right, under the 2048. A merge toward the left makes a 2048 under the 16384, which is the wrong end. So the table covers the build and the network plays the collapse.
- 162 entering games are lost. 65 die on a full board inside the table. 97 die after a lock shift, half of them within 3 moves. A quarter of the lock shifts are forced (no move stays inside).

At 3-ply (1000 games, eval/sqplay_top14_3ply.txt): network alone 55.3%, table deciding inside 58.5% (87 lost, 119 gained, p = 0.03). The table player converts 78.6% of entering games without any search inside. 3-ply search alone converts about 75%.

Open question: are the 20% of lost entries forced, or do they come from exit values that are too low? A lone tile next to the lock gives a hint. With one 2 at the start of the third row, every move shifts the lock, and the network values the result at 40,000 against 187,000 for a lone 2 elsewhere. Best play moves right and comes back, so the true value is near 187,000. The network is far too low on that escape.

## Proposition 25: a full row of different tiles is a wall (2026-11-09, Slide.lean)

Three facts about one line of the board under a move (Slide.lean, same definitions as Move.lean, Lean core only):

- `slide_fixed`, `slideRight_fixed`. A full line whose neighbours are all different does not change under a move along it.
- `slide_cons`. If the cell the move goes toward holds a tile that differs from the first tile behind it, that tile stays, and the rest of the line moves as a shorter line of its own.
- `slide_last`, `slide_last_full`. A move that changes a line leaves an empty cell at the far end of the line. So if the far end held a tile, the far end changed.

Take a board whose top row is full, with four different tiles, each one different from the first tile under it. Then:

- left and right do not change the top row (first fact);
- up does not change the top row, and it moves the three lower rows as a 3x4 board of their own (second fact, once per column);
- down changes the top row in every column that it changes (third fact). So a down move that changes the board always moves a top tile.

So while the top row is frozen, the game is exactly the 3x4 game on the lower rows with three moves: up, left, right. Nothing is lost by this description. The only other move is down, and down always breaks the row. The same holds one level in: a tile in the second row that differs from its neighbours acts as a wall for the cells behind it.

A 3-move game can die on a board that is far from full. Example: the second row is full with different tiles and the two lower rows are empty. No tile can go up, left or right. In the real game the player must then move down, the top row drops, and the next spawn can land above it.

Applied to the strict lock of the squeeze tables: up and left act on the free cells as on shorter lines (second fact, the locked tiles are the walls). Right is allowed only when the second row does not change at all, because any change empties its first cell (third fact). Down is never allowed. So the strict squeeze is close to a 2-move game. This is the reason for its start value of 0.605 and for a part of the 20% of entering games that the table player loses.

## Lemma 27: moving away from the frozen row always puts a tile above it (2026-11-09, Slide.lean `slide_far`)

Take the board of Proposition 25 and move down. In each column the top tile T is the last tile of the line in the direction of the move, and it differs from the tile before it. `slide_far`: the column becomes the merged lower tiles, then T, then only empty cells. `slide_far_pos`: there is no empty cell before T. A column that does not change is full. So after a down move every empty cell of the board is above the top tile of its column, and the spawn lands above a top tile with probability 1.

The stray tile can leave only sideways, and every empty cell beside it is again above a top tile. So the row is restored only if the stray tile merges sideways into a tile of a full column. Otherwise the player moves up and the row holds the stray tile in place of one big tile, which now sits in the second row. Proposition 25 then applies to the new row. The stray tile cannot merge (the tile under it is big) and cannot slide (the row is full). One cell is lost for good, and one more big tile stands in the second row.

Measured (src/bin/rowbreak.rs, 2000 games at 1-ply, eval/rowbreak_1ply_minrow.txt). A home row is an edge line that holds the four largest tiles, all different. A break is a move that changes the home row while the four largest tiles stay the same.

- 1093 games hold the row 16384, 8192, 4096, 2048 at some time. 49.1% of them reach 32768.
- No break: 619 games, 64.0% reach 32768. One break: 474 games, 29.7%. A forced break (down is the only legal move): 57 games, 3.5%.
- Not one of the breaks is restored within 8 moves, in any of the three row sizes measured (about 1,500 breaks). This fits the lemma.
- A break is a symptom more than a cause. The rule "never break the row while another move is legal" lowers the conversion of the same 1093 games from 49.1% to 38.3% (eval/rowbreak_rule_1ply.txt). When the network chooses to break, the other moves are worse under its own play. The position was already lost in the 3-move sense some moves before. So the place to gain is the play before the break, inside the 3-move game. That is the game the tables solve.

**How much is the fourth move worth? Exact small boards** (src/bin/reachm.rs, eval/reachm.txt). Probability of making the goal tile from the real start, with all four moves and without the move down. A state with no allowed move is lost.

| board (wide x tall) | goal | spare cells | 4 moves | no down |
|---------------------|------|-------------|---------|---------|
| 4 x 2 | 64 | 3 | 1.00000 | 0.99313 |
| 4 x 2 | 128 | 2 | 0.99731 | 0.79466 |
| 4 x 2 | 256 | 1 | 0.86976 | 0.12493 |
| 2 x 4 | 64 | 3 | 1.00000 | 0.97964 |
| 2 x 4 | 128 | 2 | 0.99731 | 0.93904 |
| 2 x 4 | 256 | 1 | 0.86976 | 0.70188 |
| 3 x 3 | 128 | 3 | 1.00000 | 0.99602 |
| 3 x 3 | 256 | 2 | 0.99571 | 0.91961 |
| 4 x 3 | 32 | 8 | 1.00000 | 0.99993 |

With 2 spare cells the 4-move game loses under 0.5% and the 3-move game loses 6% to 20%. The loss depends on the shape: a wide and low board suffers most. On the 4x4 board the fourth move exists but it costs a cell every time (Lemma 27), so the real conversion of the 32768 build lies between the two columns.

## Lemma 28: the stuck states of the 3-move game (2026-11-09, Slide.lean `stuck_line`)

`stuck_line`: a line that changes under neither move along it is empty, or full with all neighbours different. (A line with a tile and an empty cell can always move toward the empty cell.)

So a state of the game with left, right and up is stuck exactly when its tiles fill the first k rows and nothing else, and no two neighbours are equal, in a row or in a column. Proof. Left and right change nothing, so every row is empty or full with different neighbours. Up changes nothing, so no tile has an empty cell above it and no two vertical neighbours are equal. QED.

Count check. The stuck states with an empty cell are the proper colourings of a k x w grid for k below the height. With 3 tile values: a 1 x 4 grid has 24 and a 2 x 4 grid has 162, sum 186, which is the count reachm finds on the 4 x 3 board with goal 16. On the 2-wide board: 6 + 18 + 54 = 78, also equal.

Use. In the 3-move game on the three lower rows the stuck states have exactly 4, 8 or 12 tiles. The player is in danger when an afterstate has 3, 7 or 11 tiles packed as full rows minus one cell with nothing below, because one spawn can then complete the row. A row that stays partial is a guarantee of a legal move. The 1.4% that the sliding squeeze loses at small G is the passage through 4 tiles (the two walls plus two small tiles fill the second row). The count 8 is two full rows, and the build of the second 512 holds 8 to 10 tiles for most of its length.

## The sliding squeeze (2026-11-09, src/bin/sq3.rs, src/bin/sq3l.rs)

The strict lock asks for more than the game does. The top row must stay. The two tiles in the second row (1024 and 512 in the 32768 build) only need to stay in the second row.

**Definition.** The top row holds four different tiles of at least 2^(G+2). Two more tiles, the walls A = 2^(G+1) and B = 2^G, sit somewhere in the second row. The other ten cells hold tiles below 2^G. Allowed moves: every move that changes the board, leaves the top row as it is and keeps both walls in the second row. Won when a 2^G tile is made (it can merge with B). Lost when no allowed move is left. A state is the placement of the two walls (12 placements) and the content of the ten other cells, so there are 12 G^10 states.

- Up never moves a wall, because a wall is the first tile under a larger top tile (`slide_cons`). Left and right move a wall only inside the second row. So every left, right and up that changes the board is allowed, and down never is. The sliding squeeze is the full 3-move game of Proposition 25 on the boards that hold the two walls in the second row.
- Lower bound (Proposition 20 again): every allowed play is a play of the full game.
- One table for every level (Proposition 21 again): no merge involves the top row or a wall before the goal, so the table depends only on G.
- The strict squeeze is the same game with fewer moves, so its value is at most the sliding value at every common state (`lmax_sub`).

**Lemma 26 (ranking the states of one sum).** Write h(e) for half the value of a tile with exponent e, and h(0) = 0. Let N_k(r) be the number of ways to fill cells k..9 with exponents below G so that the h sum to r, and pre_k(r, e) the number of those fillings whose cell k is below e. For a filling e_0..e_9 with total r put r_k = r - h(e_0) - ... - h(e_(k-1)). Then

  rank = pre_0(r_0, e_0) + pre_1(r_1, e_1) + ... + pre_9(r_9, e_9)

is the position of the filling in the lexicographic order of all fillings with total r, so it is a bijection onto 0 .. N_0(r) - 1. Proof: the fillings that come before agree on cells 0..k-1 and are smaller at cell k, for exactly one k, and pre_k(r_k, e_k) counts them. QED.

Use. A move keeps the sum and a spawn raises the half-sum by 1 or 2 (Lemma 5). So the states split into layers by half-sum, and layer s needs only layers s + 1 and s + 2. With the rank as the index inside a layer, the solver keeps three layers in memory and nothing else. For G = 9 the largest layer has 1.1e7 fillings per placement against 3.5e9 for the full table. A spawn in cell k changes r_j only for j ≤ k, so all the spawn ranks of one afterstate share the terms after k.

Check: the layered solver gives the same start values as the full-table solvers (G = 4: sliding 0.98596, strict 0.60526; G = 5: 0.98596 and 0.60485), and the sliding policy played 400,000 times at G = 4 wins 0.98620 (se 0.00026).

**Spare cells (a heuristic, not a theorem).** To make 2^G from tiles below it the player holds at worst one tile of each size 2, 4, ..., 2^(G-1), which is G - 1 cells. Ten cells leave 11 - G spare cells: 2 for G = 9. Exact small boards with the same count (Lemma 7 style): 2x4 to 128 has 8 cells, 6 chain tiles, 2 spare and wins 0.9973. 3x3 to 256 has 9 cells, 7 chain tiles, 2 spare and wins 0.9957. These are 4-move games. The sliding squeeze has 3 moves and two walls in the way, so it will be lower. The measured conversion of the strict table player is 0.80.

Results (probability mode, from an empty region with walls in the first two cells of the second row, one random spawn):

| G | goal | strict | sliding |
|---|------|--------|---------|
| 4 | 16 | 0.60526 | 0.98596 |
| 5 | 32 | 0.60485 | 0.98596 |
| 6 | 64 | 0.60485 | 0.98596 |
| 7 | 128 | | 0.98541 |
| 8 | 256 | | 0.96629 |
| 9 | 512 | 0.43642 | |

The 1.4% lost by the sliding game at G ≤ 6 is the far-from-full death of Proposition 25 in the opening (for example a lone pair of different tiles next to the walls fills the second row). The goal itself is easy at these sizes. At G = 8 the goal starts to cost: 3.4% lost. The strict lock at G = 9 is worth 0.436 from an empty region. On the 819 boards where real games enter it (eval/sqentry_top14_1ply.hex) the strict value is 0.662 on average (10th, 50th and 90th percentile 0.583, 0.705, 0.719). The network alone converts 63.7% from those boards and the strict score table player 80.2%, so the score table wins its margin through the exits that probability mode forbids.

## Proposition 29: the forced collapse (2026-11-09, Slide.lean `collapse_*`, `sq3play collapsetest`)

The probability goal of the sliding squeeze is "make a 2^G tile". The real goal is the next top tile 2^(T+1), with T = G + 5. The goal tile must still merge with B, the product with A, that product with the smallest top tile, and then the top row must fold. This proposition says where the goal tile can sit so that nothing can stop this.

Cells are numbered row by row, 0..3 the top row, 4..7 the second row, 8..11 the third. The top row is 2^T, 2^(T-1), 2^(T-2), 2^(T-3) from cell 0 to cell 3.

**Statement.** Call a board with the frozen top row a safe goal board if one of these holds (g is the goal tile, a tile equal to B):

1. cells 5, 6, 7 hold A, B, g or A, g, B
2. cells 5, 6, 7 hold g, B, A or B, g, A
3. cells 6, 7 hold A, B and cell 11 holds g
4. cells 6, 7 hold B, A and cell 10 holds g

From a safe goal board, six moves make the 2^(T+1) tile, whatever tiles spawn in between. The moves are: right (cases 1, 2) or up (cases 3, 4), then right, then up, then left three times.

Proof. Cases 1 and 2, first move. The second row seen from the right is g, B, A, x or B, g, A, x or A, B, g, x or A, g, B, x. `collapse_gba` and `collapse_abg`: the move merges g and B into one tile A' = A, leaves A next to it and does not merge the two in the same move. The second row is now x', A, A' or x', A', A in cells 5..7. Cases 3 and 4, first move: the column of B from the top is top tile, B, g, x, and `collapse_below` gives top tile, A', x, 0. A is under a larger top tile and stays (`slide_cons`). So after one move cells 6 and 7 hold two tiles equal to A in every case, and the top row has not changed (Proposition 25).
A spawn lands in an empty cell, so it does not touch cells 6 and 7. Second move, right: the row from the right starts with A, A, and `collapse_head` gives 2A = 2^(T-3) in cell 7. Third move, up: the column of cell 7 from the top is 2^(T-3), 2^(T-3), and `collapse_head` gives 2^(T-2) in cell 3. The other three columns start with a top tile over smaller tiles and keep it (`slide_cons`). The top row is now 2^T, 2^(T-1), 2^(T-2), 2^(T-2), and `collapse_top` says three moves left turn it into 2^(T+1), 0, 0, 0. During these three moves the row is the top row, so a spawn in it can only land behind the tiles, in a cell the move has emptied. It joins the line after the tiles that merge and does not change the head (`collapse_head` again for each step). QED.

Check with the real move tables: `sq3play collapsetest 5000000` fills the ten other cells at random, applies the six moves with real spawns and finds 0 failures in 5,000,000 boards.

**Corollary (a lower bound on the real probability).** Solve the sliding squeeze with the rule "a goal tile wins on a safe goal board and loses anywhere else" (`sq3l G prob safe`). The value of a state is then a lower bound on the probability of the 2^(T+1) tile under best play in the full game from that board. It is level independent like the plain value (Proposition 21).

The first version of the rule left out "A, g, B". With it missing, a tile caught between the walls was worth 0 and the start values with a gap between the walls fell to 0.80 and 0.90. The rule above is not the largest forced set either (three tiles in cells 4, 5, 6 with cell 7 empty also collapse if no spawn lands in cell 7). It is the set that no spawn can break.

## Lemma 30: a wall splits its row (2026-11-09, Slide.lean `wall_splits`)

**Statement (one line).** Let a line be l1, then a tile a, then l2, where a is not 0 and no tile of l1 or l2 equals a. After a move along the line, the tiles of the line in order are: the tiles of l1 after the move, then a, then the tiles of l2 after the move. (`wall_splits`: compress (slide (l1 ++ a :: l2)) = compress (slide l1) ++ a :: compress (slide l2).)

So a wall stays, no tile crosses it and the two sides move as two separate lines.

**On the board.** In the sliding squeeze the walls A and B are different from every other tile of the second row until the goal tile is made. They cut the second row into three segments: left of both walls, between them, right of both.

- Under left and right a tile stays in its segment and merges only inside it (`wall_splits`, twice).
- Under up a tile of the second row does not move. It can double (the tile under it is equal), and an empty cell of the second row can fill from below (`slide_cons` for the top tile, then the head of the rest).
- There is no down.

Consequences:

1. The order of the two walls never changes. The 12 placements split into two closed games of 6 placements each: A left of B, and B left of A.
2. A tile leaves the second row only by merging with a neighbour of its segment. A merge turns two tiles into one. So a segment that holds a tile holds a tile for ever.
3. Walls in neighbouring cells stay in neighbouring cells for ever (the middle segment has no cell, and a move packs both walls to the same side).
4. In the order B, A (the snake: the second row runs back under the top row), a tile to the right of A stays there for ever by 2. Then A never returns to the cell under the smallest top tile. The product of the walls is made to the left of that tile and cannot pass it, so the safe goal value of the state is 0. The ways out are outside the model: a down move, which costs a cell above the row (Lemma 27), or growing the stray tile up to A.

## The safe goal by placement of the walls (2026-11-09, eval/sq3l_safe.txt)

Value of the safe goal game from an empty region with one random spawn, by the columns of A and B in the second row (G = 6, the values for G = 4 and 5 agree to 0.004):

| A left of B | value | B left of A (snake) | value |
|---|---|---|---|
| A, B, ., . | 0.98584 | B, A, ., . | 0.75748 |
| ., A, B, . | 0.99400 | ., B, A, . | 0.85094 |
| ., ., A, B | 0.98578 | ., ., B, A | 0.91613 |
| A, ., B, . | 0.98371 | B, ., A, . | 0.84421 |
| ., A, ., B | 0.98476 | ., B, ., A | 0.94030 |
| A, ., ., B | 0.97556 | B, ., ., A | 0.94253 |

With the plain goal ("any 2^G tile wins") the twelve values are within 0.978 to 0.994. So the two orders are equally good at making the goal tile, and they differ in where the goal tile ends up.

Reading with Lemma 30:
- B, A, ., . at 0.757: the first spawn lands to the right of A with probability 0.2 and the game is lost by consequence 4. In the other snake placements a left move that pulls A off cell 7 opens the same risk.
- With A left of B, the tile that ends up to the right of B is the goal tile itself. It is alone in its segment, in the corner column under the smallest top tile, and it grows by merging with the tile under it. Tiles to the left of A do no harm. No placement is fatal.

In words: for the last step the second row should run in the same direction as the top row. Under 2^T ... 2^(T-3) it reads 2^(T-4), 2^(T-5) from left to right and the build is in the right column. The snake order is worse. This is a statement about the 3-move game. In the full game the snake player can use a down move, at the price of Lemma 27.

Safe goal values from an empty region with A, B in the first two cells: G = 4 0.98481, G = 5 0.98573, G = 6 0.98584, G = 7 0.98479. The safe rule costs under 0.001 against the plain goal at every G solved.

## The squeeze ladder (2026-11-09, src/bin/ladder.rs, eval/ladder_1ply.txt)

**Definition (rung).** A board is on a rung when, in some orientation, one edge row holds four different tiles and the two next largest tiles A > B sit in the second row, and the ten other cells hold tiles below B. G is the exponent of B. The top row does not have to be four consecutive powers and A does not have to be 2B. Proposition 21 and Proposition 31 below say that the game on a rung depends only on G and on the cells of the walls until a tile equal to B is made.

On the way to 32768 the network (combo_w64b, 1-ply, 2000 games) goes through seven rungs:

| top row | walls | G | games that enter | climbed | 32768 later |
|---|---|---|---|---|---|
| 8192 4096 2048 1024 | 512 256 | 8 | 86.1% | 96.7% | 30.4% |
| 16384 4096 2048 1024 | 512 256 | 8 | 74.4% | 96.4% | 35.0% |
| 16384 8192 2048 1024 | 512 256 | 8 | 66.3% | 95.8% | 39.7% |
| 16384 8192 4096 1024 | 512 256 | 8 | 60.2% | 92.9% | 44.6% |
| 16384 8192 4096 2048 | 512 256 | 8 | 52.1% | 92.0% | 51.5% |
| 16384 8192 4096 2048 | 1024 256 | 8 | 47.0% | 90.3% | 57.1% |
| 16384 8192 4096 2048 | 1024 512 | 9 | 42.2% | 63.7% | 63.6% |

One G = 8 table serves six rungs and the G = 9 table serves the last. 43.2% of all games die with a rung open and 29.9% die outside every rung. The last rung alone takes 15.3% of all games.

## The sum clock and the band decomposition (2026-11-09)

The tile sum S grows by 2 or 4 per move and never falls, so it is a clock. On a board where all tiles are different the tiles are the binary digits of S.

**Lemma 32 (waste).** A board with sum S has at least popcount(S / 2) tiles (Lemma 1, Popcount.lean `tiles_ge_pc`), with equality exactly when all tiles are different (Minimal.lean `min_nodup` for one direction). Call w = (number of tiles) - popcount(S / 2) the waste. A merge lowers w by 1. A spawn of 2 raises w by the number of trailing ones of h = S / 2, and a spawn of 4 by the number of trailing ones of h / 2 (the carry; Waste.lean `pc_succ_carry`, `pc_add_two_carry`). A dead board is full, so a game that dies at sum S dies with w = 16 - popcount(S / 2).

Proof. Merging two equal tiles keeps S and removes a tile, and a multiset of powers of two with no repeat is the binary expansion of its sum. The carry rule is binary addition: adding 1 to a number with k trailing ones lowers its popcount by k - 1 and the spawn adds one tile. QED.

So the spawns that complete a tile create the debt and the cascade pays it. The debt is largest at the sums 32768 - 2^e.

**Windows.** W_e is the stretch of S from 32768 - 2^(e+1) to 32768 - 2^e. On a board without waste the chain 16384, ..., 2^(e+1) is frozen during W_e and the game builds 2^e.

**Band decomposition.** Write B(n, c) for "make a 2^n tile while c larger different tiles stay on the board". Then

  B(n, c) = B(n - 1, c) then B(n - 1, c + 1) then one merge.

W_e is B(e, 14 - e). The sub-build (e, j), where S goes from 32768 - 2^e - 2^j to 32768 - 2^e - 2^(j-1), is B(j - 1, 14 - j) for every e ≥ j (j = e is the first half of the window). So n + c = 13 in every sub-build and 14 in every window. A sub-build ends with 12 tiles on the board before its last spawn, a window with 13 and the whole band with 14.

By Proposition 31 below the second half of W_e, which is B(e - 1, 15 - e) with a gap in its chain, is the same game as W_(e-1) until its last merge. The 16384 band contains a copy of W_(e-1) inside W_e for every e.

**Measured (network alone, 1-ply, 2000 games, share of the games alive at the start).**

| window builds | whole window | first half | second half | the next window (same game as the second half) |
|---|---|---|---|---|
| 8192 | 13.6% | 4.4% | 9.5% | 12.4% |
| 4096 | 12.4% | 4.7% | 8.0% | 10.7% |
| 2048 | 10.7% | 4.2% | 6.8% | 14.8% |
| 1024 | 14.8% | 7.9% | 7.5% | 10.7% |
| 512 | 10.7% | 5.7% | 5.3% | 9.1% |
| 256 | 9.1% | 6.7% | 2.6% | 8.8% |

Survival falls by about 13% per halving of the distance d = 32768 - S: alive(d) is about 0.877 (d / 16384)^0.2 for d ≥ 256. The band decomposition is the reason for a power law: each halving of d is one more copy of a game of the same family.

The copy inside a window is lost less often than the window it copies, in six rows out of six. The two are the same game, so the difference has to be in the clock. It is.

**Deaths behind the clock (eval/ladder_clock_1ply.txt).** In W_e the clock says that 16384, ..., 2^(e+1) are made. On the dead board the tile 2^(e+1) is missing in this share of the deaths of the window:

| window builds | 8192 | 4096 | 2048 | 1024 | 512 | 256 | 128 | 64 |
|---|---|---|---|---|---|---|---|---|
| deaths, share of all games | 10.0% | 9.4% | 7.1% | 8.8% | 5.4% | 4.1% | 3.6% | 2.5% |
| 2^(e+1) missing on the dead board | 0% | 21% | 25% | 35% | 47% | 63% | 65% | 84% |

These games did not die building 2^e. They failed to finish the cascade of an earlier window and carried the waste until the board was full. Taking them out of the windows gives 9.8%, 8.1%, 9.6%, 5.7%, 3.3% for the windows of 4096 to 256, against 9.5%, 8.0%, 6.8%, 7.5%, 5.3% for their copies. The copies and the originals agree within the noise of 2000 games (about 1.2 points per cell).

The end of the band is the same event at full size: 4.8% of all games die with a sum of 32768 or more and no 32768 tile, and 89% of those dead boards hold every tile from 16384 down to 2. That is 15% of the games that get there.

Two readings follow.
1. About a third of the deaths with 16384 on the board (about 470 of 1180) are failed cascades: the clock is past a window end and the tile of that window is not made. The window ends are where exact tables can replace the network.
2. Inside the sub-builds the loss per sub-build is 1 to 1.5% for parts of 128 to 2048 and is not concentrated in the last moves (the last 8 of the sum of a window: 0.1%).

## Proposition 31: downgrading is exact (2026-11-09, Downgrade.lean `downgrade_move`)

**Statement.** Let m ≥ 3. Let b be a board with no 2^m tile on which the tiles above 2^m are all different. Let D(b) be b with every tile above 2^m halved. Then for each of the four moves:

- the move changes b exactly when it changes D(b),
- D(move(b)) = move(D(b)), and the two moves give the same points,
- b and D(b) have the same empty cells, so the spawns correspond.

If the move makes no 2^m tile, the new board satisfies the hypothesis again. So from b and from D(b) the game is the same game, with the same legal moves, points and spawn probabilities, until the first 2^m tile is made on b.

Proof. One line first (Lean, `downgrade_move`, core only). Write φ for the map on exponents that keeps v ≤ m and lowers v > m by 1. φ is injective on the values other than m (`dg_inj`) and φ(v) = 0 only for v = 0 (`dg_zero`, this needs m ≥ 1). So φ commutes with dropping the empty cells (`filter_map_on`). Two neighbours that merge are equal, so they are not above 2^m, and they are below 2^m because no tile equals 2^m. Then φ fixes both the merging value and the merged value, which is at most 2^m (`ok_dg`). Two neighbours that do not merge are different values of the line, and φ keeps them different. Induction on the line gives `merge_map_on`: the move commutes with φ and the points are equal. The board statement is the line statement on the four lines of the move. A line changes under the move exactly when its image changes: with a merge both lose a tile, and without a merge φ is injective on the values present. The empty cells are the cells with exponent 0 before and after φ. A spawn is a 2 or a 4, and φ fixes both because m ≥ 3. QED.

`move_map` in Frozen.lean asked for a relabelling that is injective on all values. D is not (2^m and 2^(m+1) have the same image). `merge_map_on` asks for injectivity only on the values of the line.

**Corollaries.**
1. Proposition 21 (one table for every level of a frame) is the case where the tiles above the gap are the top row and the walls.
2. Canonical form. Apply D at every gap of the chain from the top down. A board whose tiles of at least 2^n are all different becomes a board whose big tiles are 2^n, 2^(n+1), ..., in the same cells. B(n, c) with given cells is one game, whatever the chain tiles are.
3. The window W_13 (S from 16384 to 24576, one 16384 on the board, build 8192) is the same game as the band from 8192 to 16384 of the plain game (one 8192 on the board, build a second 8192) until that tile is made. Measured loss of the network: 13.6% in W_13, 12% in the lower band.
4. The probability of making the next tile is invariant under D. The expected score is not, and neither is the probability of 32768. They differ by what happens after the 2^m tile: on D(b) it merges with the image of 2^(m+1), on b it does not.

**What this says about tile downgrading at play time.** Guei et al. evaluate D(b) with the network when b is beyond the trained range. By corollary 4 the value of D(b) ranks the moves of b correctly for the task "make 2^m", and its ranking is wrong exactly by the difference in the continuation. Test with our network at 1-ply (2000 paired games, 26.85% without): one downgrade at the highest gap 6.45%, only at gaps of at least 256, 512 or 1024: 12.00%, 11.80%, 14.45%, three downgrades: 0.00%, only inside rungs with G ≥ 8: 17.40%, G ≥ 7: 16.30%. Inside the rungs the conversion is the same or lower (96.7, 95.6, 95.5, 95.4, 91.4, 87.3, 59.9% against 96.7, 96.4, 95.8, 92.9, 92.0, 90.3, 63.7%). Deaths outside the rungs rise from 29.9% to 43.6% of games. Our network is trained up to 32768, so it has no untrained range to repair, and the downgraded value costs it the continuation.

**Residual hypothesis (not proved).** A player that maximizes the probability of finishing the current build leaves a worse board for the next build than a player that maximizes the final goal. The probability tables have the same defect as downgrading: the G = 7 safe policy played on every frame it covers takes 32768 from 26.85% to 9.00%. Probability mode is exactly right only on the last rung, where finishing the build is the final goal. On the six G = 8 rungs the terminal value has to include the board that is left. Three ways to do that: score mode with network values at the exits (Proposition 24 then applies), tables chained from the last rung backwards, or a gate.

**The gate (built, src/sqpol.rs `value_at`, `after_at`, src/bin/ladder.rs).** The solver writes one byte per state, the probability rounded to 1/255, with 0 kept for exactly 0. In a frame whose table value is below θ the network decides. Above θ the network's move is kept when the table value of its afterstate is within δ of the state value, and the stored move is played otherwise. With δ = 0 this is the table player and with δ = 1 the network player. The table then only vetoes the moves that lose probability, and the network chooses among the rest with the continuation in view.


## Proposition 33: chained tables (2026-11-10, src/bin/sq3c.rs, Compare.lean `dag_compare`, `compare_ops`)

The residual hypothesis is about the board that a build leaves. A table can carry that board in its goal value.

**Definition (chained squeeze).** Take the sliding squeeze with walls A = 2^(G+2) and B = 2^G (rung 6 of the ladder: 1024 and 256). Call "next game" the sliding squeeze with walls A and 2B, parameter G + 1, safe goal (the last rung: 1024 and 512). Let V' be the value table of the next game. In the chained squeeze a move that makes a second 2^G tile ends the game with this value:

  T(y) = average over the spawns s of y of max over the moves d of V'_after(d(y + s)),

where V'_after(z) is the average of V' over the spawns of z when z is a state of the next game (top row in place, A and 2B in the second row), and 0 when it is not. Every other rule is the rule of the sliding squeeze. V_c is the value of the best play.

**Statement.** For every state x of the chained squeeze, a real board with those tiles has P(32768) ≥ V_c(x) under best play of the full game. V_c(x) is the exact probability that the player who follows the chained policy, then the best merging move, then the safe policy of the next game, reaches the forced collapse of Proposition 29.

Proof. The play is a play of the full game (Proposition 20). The merging move makes 2B from B and the goal tile, the only two 2^G tiles on the board, and leaves ten cells with tiles of at most 2^G, so its afterstate is a state of the next game and V' is the win probability from it (Propositions 21 and 29). T is that probability averaged over the spawn, with the best merging move. Backward induction over the layers gives the second sentence. The first sentence is `dag_compare` with W = V_c and V = the value of the full game: W is its own backup, V is at least its backup, and W ≤ V on the goal afterstates. QED.

**Corollary (the exact size of the residual).** Fix any policy π of the same state space, for example the policy of the plain or of the safe table, which only wants its own goal tile. Its value under the chained goal, V_π, is computed by the same pass with the move fixed (`sq3c ... evalpol`). `compare_ops` gives V_π ≤ V_c at every state. V_c - V_π is what the completion-greedy player loses through the board it leaves. No game has to be played to measure it.

Unlike the safe goal, the chained goal does not need the six-move collapse, only one merging move. A goal tile next to B in the second row or under B always merges, whatever the spawn.

Check at G = 4 chained into G = 5 (12.6e6 states): V_c from an empty region with the walls in the first two cells is 0.98585. The two tables played one after the other 400,000 times win 0.98525 (se 0.00019; 0.01417 lost in the first game, 0.00003 with a goal tile that cannot merge, 0.00055 lost in the second). The 0.0006 between the two is the rounding of V' to 1/255 in the values file: values above 0.998 are stored as 1. Evaluating the chained policy with `evalpol` returns the same 12 start values to five digits.

The size of the residual at G = 4: the safe policy is worth 0.98047 under the chained goal against 0.98585 for the chained policy. The plain policy, which makes its goal tile anywhere, is worth 0.31153: two times out of three its goal tile has no merging move.

## Lemma 34: loss accounting (2026-11-10, Account.lean, `ladder ... acct:1,...`, eval/acct8_1ply.txt)

A tool to say where a player loses against an exact table, move by move.

**Statement.** Let V be the value of best play in a forward game and W the value of a policy π. Call gap(x) = V(x) - Q(x, π(x)), where Q(x, a) is the average of V over the spawns after move a. Then V - W is the value, under π, of the game that pays gap(x) at every state x that π visits (`loss_eq`). It is the only function with that property (`backup_unique`), so it can be computed by the same pass as a value. Any function that is at least its own π-backup with reward gap is above the loss (`loss_le`): if every gap is at most d and π plays at most T moves, the loss is at most d T.

Proof. V(x) = max_a Q(x, a) and W(x) = average of W after π(x). The π-backup is an average, so it is additive: the π-backup of V is the π-backup of V - W plus the π-backup of W. Subtract. QED.

**Game by game.** Along one played game the table values change in three ways: a move inside the table (the value falls by the gap), a spawn (mean 0, it is an average), an exit from the table (the player makes the goal tile or breaks the frame, and we later see either a new entry into the same table or the end of the rung). The sum of the three kinds of steps is the last value minus the first (`telescope`). So for every game, with no expectation:

  climbed (0 or 1) = table value at entry - sum of the gaps + sum of the spawn steps + sum over the exits of (value found after the exit - table value at the exit).

The program checks this identity on every rung of every game. The largest error of the mean is below 1e-5.

**Consequence for a margin gate.** A gate that keeps the network's move when its gap is at most d does not lose at most d. It loses up to d at every kept move, and a rung has about 110 moves. Measured on the six G = 8 rungs (eval/gate8_*.txt): 32768 falls from 17.40% at d = 0 to 13.40%, 12.70%, 12.10% and 11.45% at d = 0.02, 0.05, 0.1 and 0.2 (network alone 26.85%).

**The network against the safe table of G = 8** (1-ply, 2000 games, network alone, per entry of the rung):

| top row, walls | entries | table value at entry | gaps | spawn steps | exits | climbed |
|---|---|---|---|---|---|---|
| 8192 4096 2048 1024, 512 256 | 1721 | 0.949 | -0.070 | +0.003 | +0.085 | 0.967 |
| 16384 4096 2048 1024, 512 256 | 1487 | 0.943 | -0.064 | +0.001 | +0.084 | 0.964 |
| 16384 8192 2048 1024, 512 256 | 1327 | 0.941 | -0.057 | +0.010 | +0.063 | 0.958 |
| 16384 8192 4096 1024, 512 256 | 1203 | 0.961 | -0.055 | +0.000 | +0.023 | 0.929 |
| 16384 8192 4096 2048, 512 256 | 1043 | 0.960 | -0.105 | +0.009 | +0.056 | 0.920 |
| 16384 8192 4096 2048, 1024 256 | 940 | 0.973 | -0.094 | -0.010 | +0.035 | 0.903 |

The exits where the network chooses to move the top row while the table still has a move:

| rung | such exits per entry | table value at the exit | value found after |
|---|---|---|---|
| 1 | 0.142 | 0.354 | 0.906 |
| 2 | 0.124 | 0.257 | 0.887 |
| 3 | 0.093 | 0.209 | 0.798 |
| 4 | 0.052 | 0.052 | 0.323 |
| 5 | 0.041 | 0.040 | 0.140 |
| 6 | 0.043 | 0.047 | 0.075 |

What the table shows.

1. On rungs 1 to 3 the network climbs more often than the table value of its entry boards. The whole surplus is in the chosen breaks. The network moves the top row when the 3-move game is in a bad state (table value 0.2 to 0.35) and the rung is still climbed 80 to 90% of the time. With 2048 and 1024 at the end of the top row the fourth move is a rescue. The 3-move table cannot see it. Check with a stronger outcome (`acct:2`, eval/acct8c_1ply.txt): the rung counts only when its whole collapse is made, up to the first missing tile above B. The values found after these breaks are then 0.902, 0.881 and 0.790 against 0.906, 0.887 and 0.798. So the rescue is real. Some of these breaks move the largest tile out of its corner and the network still finishes the collapse.
2. On rungs 4 to 6 the network breaks the row only from states the table already values near 0, and the break saves almost nothing (0.08 to 0.32). There the 3-move game is the real game, and the table value at entry (0.96 to 0.97) is above what the network gets (0.90 to 0.93). The table can gain 3 to 7 points per rung on these three rungs and nothing on the first three.
3. On rungs 5 and 6 the network makes 87 to 91% of its goal tiles in positions that the safe goal does not accept, and 99.2 to 99.9% of those are merged with B. The safe goal asks for a collapse into the last cell of the top row. Rungs 5 and 6 do not need it: the climb is two merges and one merge. The safe goal is the wrong goal for these rungs and the chained goal of Proposition 33 is the right one.
4. Forced breaks (no legal move among left, right, up) happen in 0.3 to 1.0% of the entries and are nearly always lost on the late rungs.

## Proposition 35: a table with network exits, and the exit error (2026-11-10, src/bin/sq3s.rs, Exit.lean)

The completion-greedy tables fail for one reason. They value every exit of a rung as 1 or 0, and the boards they hand to the next rung are worse than the network's. Proposition 33 repairs it with the next table. This section repairs it with the network.

**The game.** Take one frame: a top row of four given tiles, the walls 2^A and 2^B in the second row, ten cells below 2^G with G = B. Every move is allowed. A move whose afterstate is still a state of the frame is worth its reward plus the value of what follows. Any other move leaves the table. It moved the top row or it made a 2^G tile. It is worth its reward plus W(afterstate), where W is the network value. The table value T is the best expected return of this game. The states, the layers and the policy file are those of Lemma 26. The table depends on the real tiles, so each rung has its own table.

**Statement.** Let pi be the network's 1-ply policy, U the real value of pi (expected score of the rest of the game), N the value of pi in the table game (exits valued by W), and R the real value of the policy "table inside the frame, pi after the exit". Then from every state of the frame

R - U = (T - N) + E_table[U - W at the exit] - E_pi[U - W at the exit].

T - N is at least 0. If W = U at every exit then R - U = T - N: the table policy is a policy improvement of the network by exactly the modelled gain. If W is exact at the exits of pi and at most e too high at the exits of the table policy, then R - U is at least -e.

**Proof.** T is the optimal value of the table game and N the value of one of its policies, so T is at least N. R and T are values of the same policy with two exit functions, U and W. The backup of a fixed policy is additive, so R - T satisfies that backup with no reward and equals U - W at the exits (`exit_diff`). It is the policy's average of the exit difference. The same holds for U and N under pi. The identity is the sum (`gain_split`). The bounds are `exit_lower`, `exit_upper` and `gain_lower`: a backup that is monotone and keeps constants cannot leave the range of its exit values.

**What it says about the risk.** The first bracket is what the solver reports. The two exit terms are what the solver cannot see. The table chooses its exits by their W, so it finds the exits where W is too high. This is the max bias of Lemma 12 at the scale of a whole rung. It can be measured: `ladder` records W at every exit of a score-mode frame in both arms and the score made after it.

**Self-test** (G = 5, top row 16384 8192 4096 2048, walls 1024 and 256, 117,187,500 states, 30 s): solver start value 137,005.1; stored policy played 400,000 times 136,998.5 (se 48.8). The network's own play of the same game returns 120,580 (se 74).

## Twenty more lemmas for the solver and the search (2026-11-10, Line2.lean, Count2.lean, Opt2.lean, Crowd.lean)

All four files check with core Lean. A line is written without its empty cells, as exponents, wall side first.

### Lemma 36: a merge frees a cell (`merge_len_le`, `merge_len_lt`)
A move never adds tiles to a line. If the line has two equal neighbours the move removes at least one tile.
**Use.** The count of empty cells after a move is the count before plus the number of merges. The solver and the search can count empty cells without building the board.

### Lemma 37: the dangerous afterstates (`merge_len_lt`, `merge_stuck`)
A board with an empty cell and a tile has a legal move. A full board has a legal move if and only if two equal tiles are neighbours. Two equal neighbours stay neighbours after a spawn. So the game can end at the next spawn only from an afterstate with exactly one empty cell and no two equal neighbours, and then only if the new tile differs from all its neighbours.
**Use.** An exact test of "can I die on the next turn" in a few bit operations. It gives the set of states where a deeper search is needed.

### Lemma 38: a new tile needs a pair (`merge_new`, `goal_needs_pair`)
Every tile on the line after a move was there before, or it is the merge of two equal neighbours one step smaller.

### Lemma 39: the biggest tile grows one step per move (`merge_bound`)
If every tile is at most 2^m before a move then every tile is at most 2^(m+1) after it.
**Use.** A table of the game "make 2^G" needs the alphabet below 2^G only, and the goal test reads only pairs of 2^(G-1).

### Lemma 40: a bigger goal is harder
In one frame, let V_G(s) be the best probability to make a 2^G tile in the free region. Then V_G(s) is at most V_(G-1)(s) for every state s with free tiles below 2^(G-1).
**Proof.** Take the best policy of game G and play it in game G-1 from s. On every path where game G is won, a 2^G tile appears. By Lemma 39 a 2^(G-1) tile appears before it. Until then every tile is below 2^(G-1), so the path is a path of game G-1 and it wins there. The policy wins game G-1 at least as often.
**Check.** Sliding squeeze, safe goal: 0.98479 for G = 7 and 0.95889 for G = 8.

### Lemma 41: the death horizon (`death_horizon`, `death_needs`)
A move never lowers the count of empty cells and a spawn lowers it by one. A board that is full after n turns had at most n empty cells.
**Use.** A search of d moves from a board with more than d empty cells sees no end of game. All its leaves are network values. Depth pays only when it exceeds the count of empty cells. So the depth of the search should follow the count of empty cells and not be fixed.

### Lemma 42: the length of a build (`rung_len`, `rung_exact`)
After n turns the sum of the tiles has grown by between 2n and 4n. It has grown by exactly 2n + 2f, where f is the number of 4 spawns.
**Use.** A build of sum S lasts between S/4 and S/2 turns, and S/2.2 on average (the mean spawn is 2.2). A rung with G = 8 lasts about 116 moves. The last rung (G = 9) lasts about 233.

### Proposition 43: the risk per move by rung
Divide minus the logarithm of the climb rate by the mean length of Lemma 42.

| | climb rate | deaths per 1000 moves |
|---|---|---|
| frame optimum, G = 7 | 98.48% | 0.26 |
| frame optimum, G = 8 | 95.89% | 0.36 |
| network at 1-ply, rung 1 | 96.7% | 0.29 |
| network at 1-ply, rung 5 | 92.0% | 0.72 |
| network at 1-ply, last rung | 63.7% | 1.94 |
| 3-ply, last rung | 74.3% | 1.28 |
| 3-ply with table leaves, last rung | 79.4% | 0.99 |

The last rung is twice as long as the others and each of its moves is three to seven times more dangerous. Both factors come from G = 9 in ten cells.

### Lemma 44: rounding drift of a stored table (`drift`)
Backups are averages and maxima, so they do not grow an error (Search.lean `lmax_close`, `wsum_close`). If every stored value is rounded by at most d then after n layers of the solve the error is at most n d.
**Use.** The free sum of the last rung is at most 2560, so a path has at most 1280 spawns (Lemma 42), and 256 when it wins without waste. Probabilities stored on 16 bits have d = 1/131070 and a worst error of 1.0% (0.2% on a path without waste). On 8 bits the bound is above 100%, so 8 bits are not safe. A table of 10^11 states can be stored on 16 bits.

### Lemma 45: a chance node with one error bound per child (`wsum_item`)
If child i has weight w_i and two values that differ by at most e_i, the two weighted sums differ by at most the weighted sum of the e_i. This is `wsum_close` with a bound per child.

### Corollary 46: the cost of pruning unlikely spawns
Give the pruned children the value 0 or any value in the range [0, R]. The error at the root is at most R times the pruned probability. The probability of two or more 4 spawns on a path of d spawns is 1.0% for d = 2, 2.8% for d = 3, 5.2% for d = 4, 8.1% for d = 5 and 18.7% for d = 8.
**Use.** At depth 4 there are 16 patterns of 2 and 4 spawns and 5 of them have at most one 4. Pruning the other 11 costs at most 5.2% of the value range. This is the bound behind the probability pruning of the best published search.

### Corollary 47: exact leaves
If the leaves in the table are exact and the network leaves have error at most e, the root error is at most e times the probability of ending at a network leaf.
**Check.** At 3-ply the table leaves moved the win rate inside the last rung from 74.3% to 79.4%.

### Lemma 48: the optimal table value follows its exit values (`opt_mono`, `opt_exit_bound`)
Raise every exit value and no optimal value inside goes down. Change every exit value by at most e and every optimal value inside changes by at most e. Proposition 35 says this for one fixed policy. This lemma says it for the best policy.
**Use.** Solve once with exit value 0 and once with exit value 1 in probability mode. The true best win probability of every state is between the two tables.

### Lemma 49: obstacles have no labels (`ok_of_fix` with Frozen.lean `move_map`)
If only tiles below 2^G can merge, a relabelling of the bigger tiles commutes with every move. In probability mode the value depends only on which cells are locked.
**Use.** One probability table serves rungs 1 to 5. They have the same walls and different top rows.

### Lemma 50: how crowded a build is (`spc_pow`, `crowded_8`, `crowded_7`)
The free region needs at least pc(h) tiles when its half-sum is h (Popcount.lean). Over all h below 2^m the popcounts add up to m 2^(m-1), so the mean is m/2. For the last rung m = 8: of the 256 ticks, 93 need at least five cells, 37 need at least six, 9 need at least seven and 1 needs eight. For a rung with G = 8 (m = 7): 29, 8 and 1.
**Use.** The ticks that need six or more of the ten cells are 14% of the last rung and 6% of the rungs before. This is the forced part of the risk gap of Proposition 43.

### Lemma 51: a sum of tuples has no interaction between tuples (`additive_no_interaction`, `additive_chain`)
If V(x, y) = g(x) + h(y) then V(a, c) - V(a, d) - V(b, c) + V(b, d) = 0. If three groups of cells x, y, z are covered by a tuple on (x, y) and a tuple on (y, z), the mixed difference in x and z at fixed y is 0. In general a network of 6-cell tuples has every mixed difference of order 7 equal to 0.
**Use.** "No legal move" is a product over all the cells of the board. A network of 6-tuples can only approximate it. The error is in the crowded states, where the game is decided. A tuple with more cells removes it.

### Lemma 52: a tuple that covers the free region is the table
A lookup tuple on all the free cells of a frame, with the alphabet of the frame, can hold any function of the frame states. TD on it is tabular. So the n-tuple network and the exact table are the two ends of one family: tuples of 6 cells with 16 symbols, tuples of 8 cells with 11 symbols, one tuple of 10 cells with 9 symbols.

### Lemma 53: three layers are enough
A move keeps the sum of the tiles (Move.lean `slide_sum`) and a spawn adds 2 or 4. The value of a state of sum s reads only states of sums s + 2 and s + 4. A solver that goes down in s needs three layers in memory.

### Proposition 54: the value is not monotone (src/bin/sqmono.rs, eval/sqmono.txt)
Exact squeeze table, G = 6, 60,466,176 states. A 4 spawn is better than a 2 spawn in the same cell in 24.7% of the cases and worse in 26.5%. One more tile is better than the empty cell in 25.4% and worse in 28.9%. A tile one step bigger is better in 23.2% and worse in 24.8%.
**Use.** A search cannot prune a spawn or a move by a dominance rule. The only safe pruning is by probability (Corollary 46).

### Lemma 55: the sum is the clock of the search (`rung_exact`)
A board met in a search at depth d with f fours has sum = root sum + 2d + 2f. Two paths that meet at the same depth have the same number of fours. A board met at two depths d1 < d2 has d2 - d1 more fours on the shorter path.
**Use.** A cache keyed on the board and the remaining depth is exact. The sum of a cached board gives its number of fours, so the probability pruning of Corollary 46 can be decided from the board alone.

## Where the overestimate of the late game comes from (2026-11-10, Tele.lean, src/bin/resid.rs)

### Lemma 56: the error of a value along a game is the sum of its one-step errors (`telescope`, `exit_split`, `tdsum_bound`)
Take one played game. Let V_t be the value of the afterstate at step t and r_t the reward of the next move. For every n:

V_t - (r_t + ... + r_{t+n-1}) = sum over the n steps of [V_i - (r_i + V_{i+1})] + V_{t+n}.

No expectation and no assumption on V. Cut the game at an exit step x. Then

rest - V_t = [score from t to x + V_x - V_t] + [score after x - V_x].

The first bracket is minus the sum of the one-step errors up to x. The second bracket is the error at x. If every one-step error is at most d then the first bracket is at least -n d (`tdsum_bound`).
**Use.** An error of the network at a board has an address. It was either made on the way to the exit or it sits at the exit. The two parts can be measured apart on played games.

### Measurement 57: the overestimate in the 16384 band sits after 32768 (eval/resid_1ply_split.txt)
combo_w64b, 600 games at 1-ply, seed 777, 32768 reached in 24.8%. Exit x = the first afterstate with a 32768, or the end of the game with V_x = 0. Means per afterstate, in points of score.

| place in the 16384 band | afterstates | mean V | V - backup | rest - V | inside the band | at the exit |
|---|---|---|---|---|---|---|
| 0-50% | 238,104 | 187,624 | -2.3 | -24,429 | -1,031 | -23,398 |
| 50-75% | 106,068 | 139,918 | -0.4 | -35,043 | -8,578 | -26,465 |
| 75-90% | 55,158 | 123,047 | -1.3 | -41,858 | -11,322 | -30,536 |
| 90-97% | 20,024 | 130,789 | -3.0 | -46,936 | -7,608 | -39,328 |
| 97-100% | 6,666 | 164,059 | -28.3 | -54,925 | +661 | -55,585 |

At the first afterstate with a 32768 (149 games): mean V 172,743 and the real rest of the game is 91,813. The network values the game after 32768 at 1.9 times what the player makes. Later in the 32768 band the error stays: -78,935 at 0-2%, -80,010 at 2-25%, -75,762 at 25-50% (mean V 90,158 against a real rest of about 14,400). No game went past 50%.

Reading.
- The exit part is 81k times the chance to reach 32768 from the board (0.29 at the start of the band, 0.69 at the end). It explains 66 to 100% of the error in every row. This is the bias of the calib table ("Where the network's error is"), now with its address.
- The inside part is not separated from zero. The count of games that reach 32768 has a standard error of about 4 to 5k points per row in these units, the rows share the same games, and this sample reached 32768 in 24.8% against 26.85% over 2000 games. The mean one-step error V - backup is -0.4 to -3 points per move, except -28 at the very end.
- In the 16384 band the error acts as a bonus of 81k points for making the 32768, on top of the real 32,768 + 92k. A bonus for the event we count does not lower P(32768). So this bias is not the missed lever for P(32768).
- It is a real defect for the score and for 65536. The network does not know that the 1-ply player stops soon after 32768 + 8192. Not tested: the cause. Candidates are the optimistic start of the weights (320k) on boards visited too seldom, and Lemma 12.

### Measurement 58: the network is consistent on the moves it takes and far off on the moves it rejects (src/bin/resid2.rs, src/bin/sibling.rs, eval/resid2_*.txt, eval/sibling_*.txt)
combo_w64b, 16384 band. B_d(a) = expectimax value of the afterstate a with d more moves, leaves valued by V = B_0. Means in points, mean absolute value in brackets.

Afterstates the player takes (start of the band, 0-50%):

| player | B1 - B0 | B2 - B1 | B3 - B2 | moves that are not the greedy move | r + V given up on those |
|---|---|---|---|---|---|
| 1-ply | +2 (116) | +53 (99) | +50 (84) | 0% | |
| 3-ply | +792 (855) | +45 (86) | +8 (49) | 33.3% | 2,729 |

All legal afterstates at a board of the 1-ply player (same band, 200 games):

| afterstate | V - B1 |
|---|---|
| the one taken | -2 (115) |
| the best other move | -4,589 (5,218) |
| all the others | -44,370 (45,029) |

The two best moves by r + V are 10,182 points apart on average. Their order is reversed under r + B1 in 21.8% of the moves (22 to 24% on the boards of the 3-ply player).

Reading.
- Plain TD updates only the afterstate the player takes. On those the network is a fixed point of its own one-step backup. An afterstate the player rejects is never updated. Its value comes from the tuples it shares with visited boards, and it is 4,600 to 44,000 points below what the network itself says one move later.
- On the boards of the 3-ply player one move of lookahead closes the gap: +792, then +45, then +8. So the gap is a hole in V at that board and not the bias of a max over noisy leaves (that bias would grow with every level).
- This is the mechanism by which search doubles the win rate with this network. The search player takes a move the network rejects in one move out of three.
- The backup target of an afterstate, the average over the spawns of the best reward + V, does not depend on the policy that led there. So the one-step update is valid on any afterstate, taken or not (the same reason Q-learning is off-policy). Training can fill the holes directly: at every move also update a rejected afterstate with a sampled spawn (kernels/td.cu, `SIB`).
- Expected effect if the holes are filled: the 1-ply player on the new network decides like the 2-ply player on the old one, and the leaves of every search are valued on boards the network has learned.

## Optimism, pessimism and the rejected moves

Lean file: `/mnt/steamlibrary/g2048math/Optim.lean` (core only, checks). The file uses a game tree without chance. Every step of the proofs is an inequality that holds spawn by spawn, and an average keeps inequalities, so the statements hold for 2048 with expected values.

Setting. V is a value estimate of the afterstates. The greedy player takes the move with the best r + V. `opt` is the best expected total reward. V is exact on the greedy path when the value of every afterstate the player takes is the reward the player really makes from it. This is what TD(0) converges to on the afterstates it visits.

**Lemma 59 (every policy is a fixed point of plain TD, `trap`).** Exact values on the greedy path do not make the greedy player optimal. Take any policy p. Set V to the real value of p on the afterstates p takes, and set V low on every other afterstate. Then the greedy player by V is p, V is exact on its path, and no TD update changes V. Lean example: the left move pays 1, the right move pays 2, V is 1 on the left afterstate and 0 on the right one. The player takes the left move for ever.

So plain TD with greedy play has no force toward the best policy by itself. The force comes from what V says about the moves the player does not take, and those values are never updated.

**Lemma 60 (optimism, `optimism`).** If V is exact on the greedy path and V is at least `opt` on every rejected afterstate of that path, then the greedy player is optimal from every board of the path. Proof at one board: the taken move g has r_g + opt_g >= r_g + V_g >= r_i + V_i >= r_i + opt_i for every other move i. Induction from the end of the game gives the rest.

This is why an optimistic start of the weights works (the published recipe of Guei et al.), and it tells what is wrong with a hole: a value that is too low on a rejected move.

**Lemma 61 (the loss is at most the sum of the holes, `loss_le_holes`, one-step form `hole_bound`).** Let V be exact on the greedy path. At each board of the path let h be the amount by which V is below `opt` on the rejected move (0 if V is not below). Then `opt` minus the reward of the greedy player is at most the sum of h along the path. In 2048: at most the expected sum.

So only holes cost points. A rejected move whose value is too high costs nothing in this bound because the player will try it and TD will correct it.

**Measurement 58 read again.** The network is 4,589 points below its own one-step backup on the best rejected move and 44,370 points below on the others. The rejected moves are pessimistic. This is the bad side of Lemma 59 and the opposite of the hypothesis of Lemma 60.

**Measurement 62 (the direct fix diverges).** Sibling updates: at every training move one rejected afterstate gets a one-step update toward its own backup, at the same rate as the normal update. Started from our best network, late stage only, rate 1.5625e-4 per weight. After 5 minutes the values are in the millions (V - B1 on the taken afterstate: mean +163,518, mean absolute 1,879,478) and the player reaches 32768 in 0 of 2000 games (16384: 86.85%, the first stage is untouched). The control run without sibling updates stays at its level (25.8% of its restarted games reach 32768 after 13 minutes).

Cause: the boards that follow a rejected move are never played, so nothing anchors their values. Two-weight example: V(sibling) = w and V(board after it) = 2w share one weight. The update w <- w + rate x (2w - w) multiplies w by 1 + rate at every step. This is the known divergence of off-policy TD with shared weights (Baird 1995).

Three variants were planned (journal): play the second best move with a small probability and keep the game going from there, so the boards after it get plain TD updates; sibling updates at a twentieth of the rate; sibling updates with the target capped by the value of the best move of the same board. Result of the first: with a probability of 0.01 the player falls from 23.3% (control, same rate) to 14.0% after 5 minutes and 6.35% after 30 minutes. The two others were cancelled. A 1-ply learner that visits or updates its rejected afterstates loses its late stage. Lemma 67 below says why a search player wants those values low.

**Measurement 63 (where the 1-ply player loses to the 3-ply player).** Our best network, 1000 games, seed 424242. The player searches 3-ply when the board has at most k empty cells and 1-ply otherwise.

| searches 3-ply when | share of the moves | reaches 32768 |
|---|---|---|
| never | 0% | 28.3% |
| no empty cell | 3.0% | 30.6% |
| at most 1 | 16.0% | 37.1% |
| at most 2 | 39.3% | 48.9% |
| always | 100% | 55.3% |

The boards with at most 2 empty cells are 39% of the moves and carry 76% of the gain of the search (20.6 of 27.0 points). The gain per searched move is 0.77, 0.50 and 0.51 points per percent of the moves at 0, 1 and 2 empty cells, and 0.10 beyond. The loss of the 1-ply player is spread over the tight boards. It is not a few blunders on full boards.

The regret of the greedy move measured by r + B2 (200 games, every 16th move of the 16384 band) is positive in 31.5% of the moves and adds up to 295,000 points per game. The whole remaining value at the first 32768 is 172,743 points by V. So most of the difference between two moves under B2 is noise of V on the leaves and not real loss. A single-board comparison of two moves by the network is not a measure of the loss. Only played games are.

**Lemma 64 (survival horizon, `Horizon.lean`).** A spawn adds one tile and a move removes one tile per merge. The player is without a move only on a board with 16 tiles. So from an afterstate with e empty cells the board is not full before spawn number e, and the player has a legal move after each of the first e - 1 spawns.

Use for the search. A search that looks s spawns ahead can see a death only from an afterstate with at most s empty cells. The 3-ply search looks 2 spawns ahead. Beyond 2 empty cells it sees no death, and every line ends on a value of the network. This matches Measurement 63: the gain of the search per move is 5 times larger on the boards with at most 2 empty cells. It also gives the depth a search needs on a tight board: s = e spawns, which is cheap there because a board with e empty cells has only 2e spawns.

## What a search asks of the values (2026-11-10, Gauge.lean, Price.lean, Leaves.lean)

All three Lean files are in `/mnt/steamlibrary/g2048math`, core only, and check. Ply convention of the tools: an N-ply player looks N player moves ahead. 1-ply scores a move by r + V. 2-ply scores it by r + B1, where B1 of an afterstate is the average over the spawns of the best r + V after one more move. 3-ply uses B2, the same one level deeper.

### Lemma 65: the price of death (`gauge`, `gauge_order`, `death_price`, `gauge_depth0`)

Take a search of any depth with leaf values V and with a dead board worth D. Add a constant c to V and to D. Every search value rises by c, so every decision stays the same. Proof: induction on the depth. A chance node is an average, a move node is a maximum over rewards plus values, and both commute with adding c. A dead board is a move node without a move.

Consequence: a search with V + c and dead boards worth 0 decides like a search with V and dead boards worth -c. A constant error of the network is the same thing as a price on death. If the network is too high by c, the search fears death by c too much. If it is too low by c, the search is paid c to die.

At 1-ply the value of a dead board does not enter (`gauge_depth0`). Every afterstate of a board has the same tile sum, so at 1-ply even V + f(tile sum) decides like V. This is why a 1-ply learner can drift in level without changing its play, and a search player can not.

For a shift by a function of the tile sum, the equivalent death value depends on the depth (0.9 f(s + 2) + 0.1 f(s + 4) per spawn), so the statement is exact for constants only.

Use: the value of a dead board inside the search is a free parameter (`DEATHV` in kernels/td.cu, `gpu_eval --deathv`). Zero is the right value for the expected score. It is not known to be the best value for P(32768).

### Lemma 66: the price of a win (`price_mono`, `price_score`, `score_player_trade`)

Describe a policy of the late stage by two numbers: S, its expected score before the first 32768, and p, its probability to make it. A player that is paid K for the win maximizes S + K p.

Let x be best at price K and y be best at a higher price K'. Then p_y >= p_x and S_y <= S_x. Proof: x best at K gives S_x + K p_x >= S_y + K p_y. y best at K' gives S_y + K' p_y >= S_x + K' p_x. The sum of the two gives (K' - K)(p_y - p_x) >= 0. With p_y >= p_x the first inequality gives S_x >= S_y.

So the win probability of the best policy never falls when the price rises, and the score player (K = C, the real value of the game after a 32768) gives up dp of win probability whenever that buys more than C dp of score before the win. We are judged on p and we train with K = C. The real C is about 91,800 + 32,768 points. The network believes 172,743 + 32,768.

Use: the win objective (`WINK` in kernels/td.cu, `G2048_WINK=K`, `gpu_eval --wink K`). The game ends at the first 32768 and that afterstate is worth K. The late stage then holds S + p (32768 + K), the boards after 32768 leave the training set, and K is a knob between the score player and the pure probability player.

### Lemma 67: when a 2-ply player is optimal (`optimism2`, `look_ge`, `look_le`)

Game tree without chance as in Lemma 60. The 2-ply player takes the move with the best r + B1. Suppose that at every board of its path the backup B1 of the taken afterstate is not above its best total reward, and the backup B1 of every rejected afterstate is not below its best total reward. Then the 2-ply player is optimal. Proof: for the taken move g and another move i, r_g + opt_g >= r_g + B1_g >= r_i + B1_i >= r_i + opt_i. Induction from the end.

The second condition holds when V is optimistic two moves ahead (`look_ge`). The first holds when no value under the taken afterstate is too high (`look_le`).

Compare with Lemma 60. The 1-ply player needs V exact on its path, and plain TD gives that by itself. The 2-ply player needs B1 of the taken afterstate right, and B1 reads V on every move of the next board: the one the player will take and the ones it will reject. On the ones it will reject, V must not be too high. So the two players ask opposite things of the rejected moves. The 1-ply player wants them optimistic (Lemma 60, 61). The 2-ply player wants the rejected moves of the next board pessimistic.

### Lemma 68: a search player never visits the leaves it likes too much (`ex_optimistic`, `ex_pol2`, `ex_exact`, `ex_td_fixed`, `ex_pol1`)

The leaf of a search is chosen by the 1-ply rule (the inner maximum takes the best r + V). The move the player makes one step later is chosen by a new search. Where the two differ, the leaf is a board the player never reaches, and no on-policy update ever corrects its value.

Example, checked in Lean. First move: to A or to B. B pays 5 and the game ends. From A the moves go to A1 (pays 0, ends) or A2 (pays 3, ends). V is the real value everywhere except V(A1) = 10. So V is optimistic everywhere. The 2-ply player sees 10 behind A and goes to A. There it searches again, sees that A1 pays 0, and takes A2. It makes 3 of 5, for ever: V(A) = 3 and V(A2) = 3 are exact on its path, and no TD update changes V with either target (reward + V of the next taken afterstate, or the search value of the next board). V(A1) is never visited. The 1-ply player with the same V takes B and is optimal.

So "a value that is too high costs nothing because the player tries it" (after Lemma 61) is true for the 1-ply player only. For a search player a value that is too high on a leaf it will not take is a permanent error.

In our network the rejected moves are 4,589 points (best rejected) and 44,370 points (others) below their backup (Measurement 58). That is a defect for the 1-ply player and it is what Lemma 67 asks for the search player. It may be part of why the search gains so much on this network.

### Measurement 69: the 1-ply rate of our best network is 25.2%

10,000 games on the CPU (seed 777): 25.25% [24.41, 26.11]. 16,384 games on the GPU evaluator (src/bin/gpu_eval.rs, the training kernel without learning): 25.23% +- 0.34. The 26.85% of the journal came from 2000 games with one seed. A 2000-game number has a standard error of 1 point. The GPU evaluator agrees with the CPU at 2-ply too (44.93% +- 0.55 over 8192 games against 43.90% over 2000 games). All comparisons of networks now use 16,384 games (+- 0.33) or the pool: 13,969 boards where a game first made a 16384, played to the first 32768 or to death (+- 0.4).

On the pool our best network converts 29.41% at 1-ply and 47.76% at 2-ply.

### Measurement 70: the training rate sets a floor, and the floor hides the level

The published recipe (a fresh optimistic late stage, rate 1.5625e-3 per weight, then the rate divided by 10): at the high rate the conversion of pooled boards stays at 12.55% for hours. Two minutes after the rate drop it is 28.6%, and 31.8% after 30 minutes (our best network in the same measure: 29.4 to 29.8%). A plateau at a constant rate says nothing about what the weights have learned. The noise of the rate has to be removed first, by a lower rate or by an average of the weights.

The average works: three snapshots of one constant-rate run score 21.59%, 22.55% and 23.22% at 1-ply (16,384 games each) and the average of their weights scores 24.58%. The value is linear in the weights, so the average of the weights is the average of the values.

### Measurement 71: a search player that learns from the board it takes loses everything

The learner plays the late stage by the 2-ply search and updates V of the previous afterstate toward reward + V of the afterstate it takes (plain TD on its own path, target B). Start: our best network, rate 1.5625e-4 per weight, the rate at which the 1-ply control is stable. Before learning the 2-ply learner converts 47% of its pooled boards. Ten seconds after learning starts the deaths triple. After 5 minutes it converts 2.6%.

The weights after the collapse, on 4000 pool boards: the best r + V is 195,828 on average (start: 215,056) with a spread of 7,693 (start: 4,246). At 2-ply the network reaches 32768 in 4% of the games. At 1-ply from the pool it reaches it in 0 of 13,969 games and lives 1000 moves.

Reading with Lemmas 67 and 68. The search player takes a move the 1-ply rule rejects in about a quarter of its moves. The value of such an afterstate is far below its backup, so target B pulls the values of the path down, while the values of the boards the player never visits stay where they were. The unvisited afterstates then look better than the visited ones. The 1-ply rule follows them (0%), and the leaves of the search are chosen by the 1-ply rule, so the search reads the same garbage. This breaks the first condition of Lemma 67 everywhere at once.

## Distilling a search into the values (2026-11-10, Distill.lean, kernels/td.cu `FVI`)

`Distill.lean` is in `/mnt/steamlibrary/g2048math`, core only, and checks. The idea under test: a frozen teacher network V_T plays no role except to give targets. A student network starts as a copy and learns V_S(a) <- B1_T(a), the 2-ply backup of the teacher. If the fit is good the student is a 2-ply player at the cost of a 1-ply player, and the step can be repeated with the student as the next teacher.

### Lemma 72: an exact fit of the backup gives the 2-ply player (`distill_exact`, `iter_opt`, `pol_exact`, `sweeps_optimal`)

If V_S = B1_T on every afterstate, the 1-ply player with V_S makes the same moves as the 2-ply player with V_T. Proof: the 1-ply player scores a move by r + V_S = r + B1_T, which is the score of the 2-ply player.

k sweeps of exact fit give the (k+1)-ply player. After k sweeps the values are exact on every position that ends within fewer than k moves, whatever the start values, and the 1-ply player is optimal on every position that ends within k moves.

On the pool the prize of one sweep is 47.76% against 29.41% (the 2-ply and the 1-ply rate of our best network).

The lemma needs the fit on every afterstate the student compares: the one it takes and the ones it rejects. That is where it fails in practice (Measurement 75).

### Lemma 73: on the path of the 1-ply player the backup is the value (`onpath_noop`, `tdfix_pol`)

At the fixed point of TD(0), the value of an afterstate of the path is the reward of the next move plus the value of the next afterstate. The next move is the 1-ply move, so that sum is the best r + V of the next board. So B1(a) = V(a) on every afterstate of the path, and V(a) is what the 1-ply player makes from a.

With chance the same holds for the average over the spawns: B1(a) is the expected TD target of a.

With features: at the fixed point of TD(0) the feature-weighted sum of the TD errors over the path is zero. The regression of V_S on the targets B1_T over the same afterstates has the gradient "feature-weighted sum of B1_T - V_S", which is the same sum at V_S = V_T. So V_T is a fixed point of that regression.

Consequence: a student fitted to the teacher's backup on the afterstates the 1-ply player takes is the teacher. Distillation on the path is a no-op. The whole gain of the 2-ply search over the 1-ply player sits in the afterstates the 1-ply player rejects, where V_T is 4,589 points (the runner-up) and 44,370 points (the others) below the backup (Measurement 58).

### Lemma 74: a shared weight under many learners (`reg_round`, `reg_gain`, `td_round`)

Take a weight w that is part of the value of every board, and n learners that compute their error from the same old w and all add rate * error.

Regression on targets: the error of learner i is c_i - w. One round multiplies the distance of w to the mean target by 1 - rate n. The round is stable only if rate n < 2.

TD: the error of learner i is r + (v' + w) - (v + w). The weight cancels. One round moves w by an amount that does not depend on w. The gain along the shared weight is zero for any n.

So TD runs with 65,536 games in parallel at a rate where a regression on targets would need rate * (number of learners that share the weight) < 2. The level of the values is the fully shared direction (Lemma 65), and TD pins it only through the dead boards.

### Measurement 75: distillation fails as soon as a rejected afterstate gets an update

Teacher: our best network of the morning (pool 29.41% at 1-ply, 47.76% at 2-ply). The student starts as a copy and learns V_S(a) <- B1_T(a) on some afterstates of each board of the late stage. 120 s of warm-up without learning. The score is the conversion of pooled boards by the player named in the table.

| run | afterstates that get the update | who plays | rate per weight | result |
|---|---|---|---|---|
| fvi1 | all four | student | 1.5625e-3 | 0.00% within 60 s |
| fvi2 | all four | student | 1.5625e-5 | 0.00% within 60 s |
| fvi3 | the one it takes | student | 1.5625e-5 | 28.81% +- 0.38, no change |
| fvi4 | the one it takes and its runner-up | student | 1.5625e-5 | collapse |
| fvi5 | the one it takes and the teacher's 2-ply move | student | 1.5625e-5 | 27.26, 5.98, 1.94, 1.44% in 30 s windows |
| fvi6 | the same two | teacher at 2-ply | 1.5625e-5 | stopped at 275 s for memory, student not scored |

fvi3 is Lemma 73: on the path the backup is the value, so the student stays the teacher. Every run that updates an afterstate the student rejects collapses, at a rate 100 times lower as fast as at the high rate. The rate is not the cause.

The collapsed student of fvi2 plays the early stage like the teacher and dies within a few hundred moves of its first 16384.

In fvi6 the student's 1-ply move differs from the teacher's 2-ply move on 9.9% of the moves in the first minute of learning and on 41% in the next two minutes. The student was not scored, so this run is open. The counter moved the wrong way.

Reading. B1_T(a) on a rejected afterstate is read from teacher values two steps away from the teacher's path. TD never constrained them (Lemma 77) and they sit thousands of points away from the values of the path (Measurement 58: 4,589 points for the runner-up, 44,370 for the others). The student is pulled toward them, leaves the teacher's path, and on the new boards the frozen teacher gives targets that no game ever corrected. In TD the same error would be corrected by the next real outcome. Here nothing corrects it.

## The rejected moves, averages of saves, and the order of the stages (2026-11-10, Offpath.lean, Polyak.lean, Stage.lean)

### Lemma 76: the 1-ply player reads only the best value of each board (Offpath.lean `lower_same`)

Take the path of the 1-ply player with the values V. Let W equal V on the afterstates it takes and be at most V on the afterstates it rejects. W can be anything on every other board. Then the 1-ply player with W plays the same game as with V.

So every value the 1-ply player rejects can be lowered at no cost, and the values of boards it never meets can be anything. A 1-ply score says nothing about them.

### Lemma 77: a search reads what TD left free (Offpath.lean `search_misled`, `pess_repairs`)

A tree with five afterstates and values that are a fixed point of TD along the path of the 1-ply player. The 1-ply player is optimal. One afterstate that the 1-ply player never reads holds an optimistic 100 (it is worth 1). The 2-ply player with the same values reads it and is strictly worse than the 1-ply player.

Replace the 100 by 0: the 1-ply player does not change (Lemma 76) and the 2-ply player becomes optimal.

So a network can be perfect for the 1-ply player and wrong for the search, and the repair is free for the 1-ply player. This is the formal version of the morning's finding that our 1-ply ranking of networks does not predict their ranking at 5-ply.

### Measurement 78: the average of the last saves is worth three points

Phase 2 of the published recipe (late stage, rate 1.5625e-4 per weight, 64-bit weights) saves its weights every 10 minutes. `runs/collect.sh` keeps the newest saves and `runs/avgnets.py` averages them. Conversion of the 13,969 pooled boards at 1-ply:

| network | conversion |
|---|---|
| newest single save, at 2 h 10 | 32.36% +- 0.40 |
| average of the 4 newest | 35.22% +- 0.40 |
| newest single save, at 2 h 50 | 33.02% +- 0.40 |
| average of the 8 newest | 36.02% +- 0.41 |
| phase 1 (rate 1.5625e-3): single, average of 2, average of 4 | 15.70%, 24.03%, 27.63% |

From an empty board, 16,384 games, 1-ply: 30.30% +- 0.36 for the average of 4 and 30.69% +- 0.36 for the average of 8 (score 404,201). A single save scores 27.8%. The morning's best network scores 25.2%. Guei et al. report 30.17% for 2 stages at 1-ply. At 2-ply on the pool the average of 4 scores 50.60% against 47.76% for the morning's network.

The numbers fit "conversion = L - c / K" for the average of K saves (Lemma 16: the cost of weight noise is proportional to its variance, Lemma 79: K uncorrelated saves divide the variance by K). Phase 2: c = 3.4 to 3.8 points and L = 36.2 to 36.5%. Phase 1: c = 14 to 17 points and L = 31 to 32%.

Two consequences.
1. The rate drop from phase 1 to phase 2 moved L by about 5 points. At a high rate the games are the games of a noisy player and the values are the values of that player. An average removes the noise of the weights and keeps the values of the noisy player. So averaging does not replace the rate drop.
2. At the next rate (10 times lower) the noise cost is c / 10, about 0.4 point. The published third rate can gain more than that only by moving L again.

Cost: nothing. The trainer does not change.

### Lemma 79: an average never has a larger error than its members (Offpath.lean `avg_err`, `avg2_uncorr`)

K networks have the errors c_1, ..., c_K at one board. The value is linear in the weights, so the error of the average network is the mean of the c_i. Then

    (c_1 + ... + c_K)^2 <= K (c_1^2 + ... + c_K^2)

so the squared error of the average is at most the mean squared error of the K networks. With uncorrelated errors the squared error of the sum is the sum of the squared errors, and the average has 1/K of the mean squared error.

### Measurement 80: the weights that still hold their start value are never read

28% of the late-stage weights of our best network are exactly 5000.0, the optimistic start value. They were never updated. Replacing them by 0 or by 3000 (`runs/pess.py`) changes nothing: 29.41% at 1-ply for both and 47.76% at 2-ply with 0, the same numbers as the original file on the same boards. The 1-ply player and the 2-ply player never read them. The optimism that misleads the search (Lemma 77) is in weights that were trained, through the afterstates the player rejects.

### Measurement 81: the late loss sits after the 8192

Of the games that start from a board with a first 16384, 83% reach a board with a 16384 and an 8192. From 14,696 pooled boards of that kind (pools/combo_w64b_stage3.bin) the morning's network reaches 32768 in 35.22% +- 0.39 of the games at 1-ply and the average of 4 saves in 40.26% +- 0.40.

So 13 to 17% of the games are lost between the 16384 and the 8192 next to it, and 60 to 65% of the rest are lost after it. This is the case for the third stage of Guei et al. (a table of its own for boards with a 16384 and an 8192).

### Lemma 82: the average of the iterates is the average of the targets (Polyak.lean `iter_avg`, `iter_avg_err`, `iter_step`, `td_shared`)

One weight moves by w_(t+1) = w_t + (c_t - w_t) / m, with the targets c_t and the rate 1 / m. Then for every K

    m (w_K - w_0) = (c_0 + ... + c_(K-1)) - (w_0 + ... + w_(K-1))

so the mean of the K iterates is the plain mean of the K targets minus m (w_K - w_0) / K. With targets v + e_t the summed error of the iterates is the summed noise minus m (w_K - w_0).

A single iterate gives the newest target the weight 1 / m whatever came before (`iter_step`): its noise never goes below the floor of Lemma 15. The average of the iterates has the error of the plain mean, which falls like 1 / K, at any rate. This is why the average of saves at a high rate reaches the level of a lower rate.

`td_shared`: if the target is r_t + (w_t + d_t), as in TD with a weight shared by both afterstates, then m (w_K - w_0) is the sum of r_t + d_t. The weight cancels and the average says nothing about it (Lemma 74).

### Lemma 83: the first stage reads the last stage only through the entry (Stage.lean `tdfix_prefix`, `stale_shift`, `dead_same`)

Along a path, afterstates 0 to n - 1 are in the first stage and afterstate n is the entry of the last stage. At the fixed point of TD on the first stage

    V(0) = r_0 + ... + r_(n-1) + V(n)

and nothing after the entry is read. If the last stage changes by d at the entry, the fixed point of the first stage changes by d on every afterstate of a path that reaches the entry, however far back. A path that dies before the entry does not change.

Two uses.
1. Training the first stage against a frozen last stage needs no move after the entry. The trainer option `G2048_ENDLATE` ends the game there. Every move then trains the first stage, and the share of games that end at the entry is the live P(16384).
2. Our first stage was trained against a last stage that converted 20% of its boards. The last stage now converts 36% and the score from an empty board went from 370,000 to 404,000. The first stage has not seen that change. Its fixed point is off by the change of the entry value on every path that reaches the 16384.

### Lemma 84: a stale first stage crosses at the wrong time (Stage.lean `stale_rush`, `stale_delay`, `stale_loss_le`)

At a board of the first stage, move 1 enters the last stage and move 2 stays in the first stage. The last stage rose by d at the entry and the first stage is stale. The player compares r1 + L + d with r2 + E, where E is stale and the true value is E + d (Lemma 83). If staying is better by a with 0 < a <= d, the stale player crosses and the consistent player stays. The loss at one crossing is at most d. If the last stage fell by d the stale player stays too long.

So after a gain of the last stage the player makes its 16384 too early, on boards that are not ready. The size of the effect is measured by the run `e1` (first stage resumed against the average of 8 saves, `runs/early.sh`).

## Where the best 1-ply player loses, and a rank update from the search (2026-11-10, Rank.lean)

### Measurement 85: the loss after the 16384 is spread over every build

Ladder census of the average of 8 saves (`nets/s2oi_tailavg8.bin`), 2000 games at 1-ply, seed 424242 (`eval/ladder_1ply_tailavg8.txt`). The same games with `combo_w64b` are in `eval/ladder_1ply.txt`. Share of games whose tile sum reaches 32768 - 2^e:

    2^e          16384  8192  4096  2048  1024   512   256   128    64    32    16     8 | sum 32768 | tile 32768
    avg8          88.5  77.5  71.2  63.8  56.2  50.0  46.0  42.7  39.0  37.6  36.9  36.4 |   35.5    |   30.9
    combo_w64b    87.7  75.8  66.4  59.3  50.5  45.1  41.0  37.4  34.9  33.4  32.6  32.0 |   31.6    |   26.9

Three facts.
1. No build is the weak one. From the 16384 to the 64, each build keeps 88 to 93% of its games (avg8). The loss of 50 points between the 16384 and the 32768 is 8 losses of about 10% each. The new network gained a little on every build and most on the 4096 build (91.9% against 87.6%).
2. 4.6% of all games reach the sum 32768 and die without the tile. 4.5% die after the whole chain from 16384 down to 2 stood on the board at the same time. That is 12.8% of the games that got there.
3. The dead boards of the 8192 build all hold the 16384 alone, as they must. In the later builds the dead board misses the tile it should hold more and more often (29% for the 4096 build, 44% for the 1024 build, 69% for the 64 build). The sum says that the material for that tile is on the board, and the tile is not made: the material sits in smaller tiles that are not merged. In the late builds the player dies with scattered material more often than with the chain in order.

By rungs (top row and walls locked, build 2^G in the free cells): the six rungs with G = 8 are climbed 92 to 97% of the time. The last rung (16384 8192 4096 2048 | 1024 512, G = 9) is entered by 46.2% of games and climbed 66.5% of the time. 15.5% of all games die with it open. It is the largest single loss and it is the rung that the exact squeeze table covers.

### Lemma 86: the rank update moves a pair of afterstates to the search margin and sets no level (Rank.lean)

One board, two moves. Move 1 is the move of the 1-ply player: reward r1, afterstate value V1, backup B1 (the 1-ply backup of the afterstate, MATH.md B1). Move 2 is the move of the 2-ply search: r2, V2, B2. The 1-ply scores are v = r + V and the 2-ply scores are s = r + B. Write gap = v1 - v2 >= 0 and adv = s2 - s1 > 0. The rank step is

    d = gap + adv.

- `rank_resid`: d = (B2 - V2) - (B1 - V1). The step is the difference of the Bellman residuals of the two afterstates.
- `rank_margin`, `rank_flips`: raise V2 by u and lower V1 by w with u + w = d. Then the 1-ply margin of the pair is v2 - v1 = adv, the 2-ply margin. The 1-ply player now takes the move of the search.
- `rank_target`: with the raise alone, the new V2 is B2 - (B1 - V1). A regression sets V2 to B2.
- `rank_level_free`: if both backups carry the same error e (B = V + e on both moves), d = 0. A common error of level does not move anything.
- `regress_flips`: the regression of the rejected move on its backup is not level free. With the same shared error e > gap, the 1-ply player flips to move 2, and the 2-ply order of the two moves was the 1-ply order. This is one way the distillation runs of Measurement 75 changed moves that the search did not ask to change.
- `rank_partial`: a step of a fraction of d moves the margin toward adv and never past it.
- `rank_pos`: d > 0 at every board where the two players differ. The fixed points of the update are the value functions whose 1-ply move is the 2-ply move.

The update is Tesauro's comparison training with the deeper search of the same network as the expert. The trainer option is `G2048_RANK=UP,DOWN,T` (`runs/rank.sh`): the game is the game of the 1-ply learner, the TD update is unchanged, and at a last-stage board where the 2-ply move differs and adv > T the afterstate of the 2-ply move is raised by rate x UP x d and the afterstate of the 1-ply move is lowered by rate x DOWN x d.

What the lemma does not cover: the weights are shared, so a raise of V2 also moves other afterstates, and B2 carries the upward bias of a maximum over noisy values (Lemma 77). The TD update of the 1-ply game is kept for that reason: once the pair flips, the game goes through the afterstate of move 2 and TD brings its value to what the game returns.

### Measurement 87: the raise alone collapses, and the two moves of a board share few weights (runs/rkA.log, runs/rkC.log, src/bin/share.rs, eval/share_s2oi_p2_avg8.txt)

Run rkA: rank update with the raise alone (`G2048_RANK=1,0,0`), start `nets/s2oi_p2_avg8.bin`, rate 1.5625e-4 per weight, 16,384 games restarted from the pool, learning from 300 s. Live conversion: 36% before learning, 5.92% in the first minute of learning, 0.15% in the second, 0.00% after. The control rkC (`0,0,0`, the 2-ply scores are computed and nothing uses them) stays between 33 and 38%.

`share POOL WEIGHTS GAMES EVERY` plays 1-ply games from pool boards and looks at every 25th board (400 games, 107,217 boards, `nets/s2oi_p2_avg8.bin`):

    the 2-ply move differs from the 1-ply move                  25.97% of the boards
    where it differs: gap (1-ply margin for the 1-ply move)     1,260
                      adv (2-ply margin for the 2-ply move)       184
                      step d = gap + adv                        1,444
                      weights shared by the two afterstates     14.9% of 64
    every board: 1-ply margin of the best move over the second 10,687, shared weights 14.0%
    shared weights where the moves differ, by tenths: 47.1% of the boards below 0.1, 28.5%, 9.7%, 9.1%, 3.1%, 2.5% and none above 0.6

Three facts.
1. The search overrules the 1-ply player where its two best moves are close (1,260 points against 10,687 on all boards), and by a small margin (184 points). The 15 points between the 1-ply player and the 2-ply player on the pool (36.4% and 51.5%) come from decisions at the scale of 1,000 points on values near 200,000. An error of 0.5% of the value decides a quarter of the moves.
2. The two afterstates of a pair share 15% of their weights. By `share_margin` (Lemma 88) 85% of a step moves the margin of the pair. Sharing inside the pair does not explain the collapse. My first reading (the raise lifts the 1-ply move with it) is wrong.
3. The drift explains it. A raise adds its step to 64 weights and nothing in the rank update takes it back (`raise_drift_many`). At total rate 0.01 a step adds 14 points to V(a2). The run made about 65,000 steps per second, so about 0.9 M points of value entered the tables every second. TD removes value only on afterstates that the game visits. A weight of an a2 afterstate of one board is a weight of the 1-ply move of another board, so the inflow lands on the path as noise of the same sign.

### Lemma 88: the arithmetic of shared weights in a rank step (Rank.lean)

The value of an afterstate is the sum of n = 64 weights. Move 1 and move 2 share k of them. A step adds u to each weight of move 2 and takes w from each weight of move 1.

- `share_margin`: the 1-ply margin of the pair moves by (n - k)(u + w). The shared weights cancel.
- `share_onpath`: with the raise alone the value of the 1-ply move rises by k u.
- `share_sum`: with u = w the sum of all the weights does not move. `raise_drift`, `raise_drift_many`: with the raise alone, m steps of at least c each add at least m n c to the sum of the weights.
- `share_third`: a third afterstate that shares k2 weights with move 2 and k1 with move 1 moves by k2 u - k1 w. With u = w and k1 = k2 it does not move.

So the step with u = w is the one to run: it conserves the sum of the weights, it does not move an afterstate that has as much in common with one move as with the other, and it moves the margin by the same amount as a raise of twice the size. Runs rkS1 (`1,1,0`) and rkS02 (`0.2,0.2,0`) test it.

### Lemma 89: the rank distance is the sum of two one-step residuals (Rank.lean `rank_split`, `rank_split_e2`, `act_margin`, `act_flip`, `act_flip_threshold`)

On a board the 1-ply move is a1 and the 2-ply move is a2. Write e1 = V(a1) - B1(a1) and e2 = B1(a2) - V(a2). e1 is how much one more move lowers the 1-ply move. e2 is how much one more move raises the 2-ply move. Both are one-step residuals of the value function: TD on a visited afterstate a drives V(a) to B1(a).

- `rank_split`: gap + adv = e1 + e2. The rewards cancel.
- `rank_split_e2`: if e1 <= 0 then gap + adv <= e2. When the 1-ply move is not overvalued, the whole distance is the undervaluation of the 2-ply move.
- `act_margin`: if the value of a2 is set to B1(a2), the 1-ply margin of a2 over a1 becomes adv - e1.
- `act_flip`, `act_flip_threshold`: so the 1-ply player takes a2 by itself as soon as adv > e1. A board with adv > T and e1 <= T flips.

The split says which afterstate is wrong. If e1 carries the distance, the played move is a trap that the network does not see. If e2 carries it, the search finds a move that the network undervalues and never plays.

### Measurement 90: the symmetric rank step collapses too, and the distance sits in the move that is never played (runs/rkS1.log, runs/rkS02.log, eval/share_s2oi_p2_avg8_split.txt)

The symmetric step (raise a2 and lower a1 by the same amount, Lemma 88) conserves the sum of the weights. It still collapses. Live conversion on the pool per minute, learning from 300 s:

    rkS1  (factor 1):   37.0% | 15.2%, 8.9%                        stopped
    rkS02 (factor 0.2): 34.8% | 32.1%, 24.5%, 21.3%, 18.6%, 17.8%, 14.1%, 11.7%   stopped

During the fall the disagreement grows. rkS1: the moves differ on 24.8% of the boards before learning and on 28.4% after two minutes, the mean gap goes from 1,277 to 3,298 and the mean adv from 211 to 1,447. The update is meant to remove the disagreement and it feeds it. Lemma 88 fact 3 (drift of the sum) does not explain this run. The feedback does: the step writes into weights that the game does not visit, and B1 reads those weights at its leaves.

The split of Lemma 89, measured on 107,217 last-stage boards of the 1-ply player (`share`, every 25th board of 400 pool games, `nets/s2oi_p2_avg8.bin`):

    every board: mean of V(a1) - B1(a1) = -5, mean absolute value 152, mean empty cells 2.84
    adv band         boards    gap      adv     e1       e2    e1 > e2   empty cells
    0 to 100         19,011      627      35     22      640    22.0%      3.14
    100 to 300        5,697    1,446     171     63    1,554    17.5%      2.57
    300 to 1,000      2,298    2,974     518    195    3,298    18.0%      2.42
    1,000 to 3,000      653    6,965   1,575    573    7,968    15.5%      2.26
    3,000 to 10,000     153   17,627   4,880  1,427   21,080    19.0%      1.86
    above 10,000         32   26,478  16,164  8,928   33,715    37.5%      1.66

Three facts.
1. On the played move the network is consistent with one more move: the mean residual is -5 and its mean absolute value is 152. TD does its work where the game goes.
2. Where the search overrules the player, more than 90% of the distance is e2. The search does not find that the played move is a trap. It finds another move that the network undervalues by thousands of points. The player never plays that move, so TD never visits its afterstate, and its value is what the shared weights give it from other boards.
3. A large advantage comes with a large gap. On the boards with adv above 1,000 the 1-ply player prefers its own move by 7,000 points and more. So the costly mistakes are confident ones. The margin of the 1-ply player does not flag them. (This corrects fact 1 of Measurement 87, which read the means only.)

### Measurement 91: the gain of the 2-ply search sits in very few moves (gpu_eval `--advt`, eval/gpu_eval.txt tags advt*)

The player moves 1-ply and takes the 2-ply move only where the search prefers it by more than T points (adv > T). 4,096 pool boards each, `nets/s2oi_p2_avg8.bin`, standard error 0.78. The 1-ply player makes the 32768 from 36.44% of the pool boards and the 2-ply player from 51.47%.

    T          share of the moves where the 2-ply move is taken    32768     gain over 1-ply
    10,000          0.02%                                          39.99%      +3.6
    3,000           0.15%                                          44.12%      +7.7
    1,000           0.63%                                          47.53%     +11.1
    300             2.43%                                          50.83%     +14.4
    100             7.10%                                          52.66%     +16.2
    0              25.31%                                          51.20%     +14.8

Two moves in 10,000 carry a fifth of the gain of the search. Six moves in 1,000 carry 70%. The 18% of the moves where the search overrules the player by less than 100 points carry nothing (52.66% without them, 51.20% with them).

Consequences.
- A search does not need to be deep everywhere. It needs to be deep where one more ply changes the picture by a lot. `selsearch` (src/bin/selsearch.rs) tests this: it goes one ply deeper only while the deeper search overrules the shallower one by more than T.
- For learning, the target is small: the player loses 16 points on 7% of its moves, and those moves are afterstates it never visits (Measurement 90 fact 2).

### Lemma 92: a greedy learner corrects an overvalued move and never an undervalued one (Rank.lean `greedy_stable`, `greedy_selfcorrect`, `greedy_trap`, `greedy_margin`)

At a board the 1-ply player takes a1 because r1 + V(a1) > r2 + V(a2). TD visits a1 only. It moves V(a1) toward its one-move target B1(a1). The value V(a2) of the move that is not played does not move.

- `greedy_margin`: after the full correction of a1 the margin of a1 over a2 is gap - e1, with gap = (r1 + V(a1)) - (r2 + V(a2)) and e1 = V(a1) - B1(a1).
- `greedy_selfcorrect`: if gap < e1 the correction of a1 alone makes the player switch to a2. An overvalued move corrects itself, because the game goes there.
- `greedy_stable`: if gap > e1 the player still takes a1 after the full correction.
- `greedy_trap`: as long as the value of a1 stays at or above a level that beats r2 + V(a2), a1 stays the chosen move, for any number of updates.

So an undervalued move stays undervalued. Nothing in greedy TD ever visits it. Measurement 90 gives the sizes: on the boards where the search overrules the player, the mean gap is 627 to 26,478 by band and the mean e1 is 22 to 8,928, so the mean gap is 3 to 30 times the mean e1. Counted on 173,918 boards where the search overrules the player (eval/share_s2oi_p2_avg8_split2.txt): gap > e1 on 81.5% of the boards with adv below 100, on 73.6 to 76.6% of the boards with adv from 100 to 10,000, and on 64.2% of the boards with adv above 10,000. Each of these boards is a fixed point of greedy TD. The 2-ply search gains 15 points on the pool from them (Measurement 91), and no amount of 1-ply TD training removes them.

### Measurement 93: every update off the greedy path collapses, and the values of rejected moves are off by 39,000 points (runs/act100o.log, runs/act100c.log, runs/fvi7.log, runs/fvi8.log, runs/fvirate.py)

All runs start from `nets/s2oi_p2_avg8.bin` (pool: 36.44% at 1-ply, 51.47% at 2-ply) at rate 0.00015625 per weight.

| run | what it does | result |
|---|---|---|
| act100 | the game takes the 2-ply move where adv > 100, the previous afterstate keeps the 1-ply target | diverges |
| act100o | same jump, the previous afterstate learns the 1-ply score of the move taken | live rate 51.1%, then 40.5, 29.0, 23.9, 18.1, 14.0% per minute. Share of moves with adv > 100: 7.4% to 31.7% |
| act100c | same jump, no update across the jump, so every update is a plain greedy TD update | live rate 50.7%, then 7.58, 0.59, 0.06, 0.00% per minute. Mean gap where the moves differ: 1,277, then 15,382, 103,481, 1,453,219, 52,147,634, 653,647,017 |
| fvi7 | the frozen teacher plays its 2-ply move, all four afterstates are regressed to the teacher's B1 | differ 25.66% to 47.7% in 7 s, then 45.6 to 46.5%. Student at 600 s: 0.00% at 1-ply |
| fvi8 | fvi7 with the error clipped to +-300 | differ 25.66%, then 33.3, 35.4, 35.9, 36.1, 36.0%. Student at 600 s: 0.20% +- 0.14 at 1-ply |

Before any update, on the path of the teacher's 2-ply player (fvi8 baseline, 60 s):

- mean |B1(a) - V(a)| on the 2-ply move: 484 to 489.
- mean |B1(a) - V(a)| on the other legal afterstates: 39,235 to 39,287.
- examples of rejected afterstates: V = -59,671 where B1 = 63,236. V = -3,191 where B1 = 95,244. V = -28,539 where B1 = 508.

During fvi8 the error on the rejected afterstates falls from 39,235 to 15,861 and the error on the teacher's move stays at 486 to 507. The level of the best r + V on 4,000 pool boards goes from 233,600 to 251,054 and its spread from 1,927 to 21,117 (`vstat`).

Reading.

1. The value of a rejected afterstate is not an estimate. It is a low number that keeps the player away from the move. This follows from Lemma 92: greedy TD visits a rejected move only when its value is too high, so the errors that survive are the low ones. Negative values are common, and no true value is negative (Lemma 94).
2. B1 of a rejected afterstate is a max over children with values of the same kind. It is not a better target than V. A regression to B1 on all four afterstates is a least-squares fit where the rejected moves weigh 6,000 times more than the move that matters (39,235 squared against 486 squared), and their targets are wrong.
3. The clipped student agrees more with its own one-move backup off the path and plays 0.20%. The agreement of V with its backup off the path does not make a player good. The low values of rejected moves are part of what makes the 1-ply player good.
4. act100c makes only plain TD updates and its values grow by a factor 7 to 36 per minute. That is exponential growth. Lemma 95 gives the mechanism.

### Lemma 94: a leaf value below 0 can be read as 0 (Triad.lean `clamp_closer`, `clamp_between`, `clamp_id`, `clamp_mono`)

Every reward is at least 0 and a dead board is worth 0. So the value of any afterstate under any policy is at least 0.

- If V(a) < 0 then 0 is closer to the true value than V(a) is (`clamp_closer`, `clamp_between`). If V(a) >= 0 the clamp changes nothing (`clamp_id`).
- A max over moves and a mean over spawns keep the order. So a search with clamped leaves returns a value at least as large as the search with raw leaves, at every node (`clamp_mono`).

In the CPU search: `G2048_LEAFMIN=0` (src/search.rs `leaf_min`). Dead boards inside the tree were already worth 0. Without the clamp a board whose only legal moves have negative leaves looks worse than death.

Measured on 1,024 pool boards, seed 7, `nets/s2oi_p2_avg8.bin`: 2-ply 53.61% with the clamp and 53.61% without. The clamp changes nothing at 2-ply: the search already takes the max over moves at each chance outcome, and one move with a sane value is enough. At 3-ply with the clamp: 58.79% +- 1.54 at 654 leaf evaluations per move, and 58.79% without the clamp (eval/selsearch.txt). The clamp changes no result at 2-ply or at 3-ply.

### Lemma 95: a bootstrapped update made on a part of the path can grow without bound (Triad.lean `triad_step`, `stepA_double`, `stepA_iter`, `onpath_pair`, `onpath_contract`)

The n-tuple network is linear in its weights. For a linear network, TD(0) converges when the states are updated with the frequencies of the policy whose value the targets define (Tsitsiklis and Van Roy 1997). Without that condition there is no guarantee. The standard example has two states and one weight w.

- State A has feature 1, so V(A) = w. State B has feature 2, so V(B) = 2w. A goes to B with reward 0.
- The TD error at A is 2w - w = w. A step on A alone moves w by rate times w. The weight grows at every step (`triad_step`). At rate 1 it doubles, and after n steps it is 2^n times its start (`stepA_double`, `stepA_iter`).
- When B is updated too (B ends the game, target 0), the two steps sum to -3w times the rate (`onpath_pair`). With a rate below 1/3 the weight shrinks and stays positive (`onpath_contract`).

So the update on A reads V(B), and V(B) rises with every step on A because the two states share the weight. Only the update on B pulls the weight back. A learner that skips the update on B diverges exponentially.

Where our runs skip the update on B:

- act100c: the afterstate before a jump gets no update at that step. Its predecessor was already updated toward it. Jumps happen on 7.4% of the moves at the start and on more as the values drift (19.9%, then 25.1% in the first two minutes).
- act100: the target is the 1-ply move a1, which the game does not take. V(a1) is read at every jump and corrected at none.
- The rank runs and the regression runs write into afterstates the game does not continue from. Nothing that follows them pulls their weights back.

The runs that hold are the ones where every afterstate of the path is updated toward the afterstate the game takes next: plain greedy TD, and the evaluation of a fixed policy. This gives one design that has a convergence guarantee and uses the search: freeze the teacher, let the game follow the teacher's 2-ply move, and give the student the plain TD update along that path (`G2048_FVITD=1` with `G2048_FVIPLAY=teacher`). The policy is fixed because the teacher is frozen. The student learns the value of the 2-ply player on the boards of the 2-ply player. This is the evaluation step of policy iteration with the search as the improvement step. Run pe1 tested it. The student converges, as the guarantee says, and it is useless as a player (Measurement 96). The guarantee is about the values on the path. It says nothing about the moves the path does not take (Lemma 97).

### Measurement 96: the student of a frozen search player converges and cannot play (runs/pe1.log, weights/pe1_t600.bin, eval/selsearch.txt)

Run pe1. The frozen teacher `nets/s2oi_p2_avg8.bin` plays its 2-ply move. The student starts as a copy of the teacher and gets the plain TD update along that path. The boards and the policy do not depend on the student.

| time | differ (student 1-ply move against the teacher's 2-ply move) | mean abs(B1_teacher - V_student) on the teacher's move | on the other legal moves |
|---|---|---|---|
| before learning | 25.66% | 478 | 39,266 |
| first minute | 39.90% | 1,547 | 38,053 |
| 300 to 900 s | 46.45 to 47.44% | 4,192 to 4,350 | 38,053 to 38,504 |

The run is stable. Nothing grows without bound, in line with Lemma 95. The live rate stays at 50 to 52%, which is the teacher's play.

The student after 600 s, on the pool:

| | teacher | student |
|---|---|---|
| mean of the best r + V | 233,600 | 230,783 |
| spread of the best r + V | 1,927 | 7,859 |
| gap from the best move to the second | 3,011 | 6,163 |
| 1-ply, 1,024 boards, seed 7 | 35.94% | 0.00% |
| 2-ply, same boards | 53.61% | 14.16% +- 1.09 |

Reading.

1. The student disagrees with the teacher's move on 47% of the boards, up from 26%. Learning the value of the search player made the student worse at picking the search player's move.
2. At a board where the teacher's 2-ply move is not the student's 1-ply move, the TD error of the previous afterstate is minus the gap (Lemma 98). The visited afterstates go down by thousands of points. The afterstates the teacher never enters are never updated on purpose. They move only through the weights they share with visited afterstates, and no later visit checks them.
3. The fence of low values around rejected moves (Measurement 93) is built by the visits of a greedy player to its own mistakes (Lemma 92). The student never plays. So nothing keeps its fence, and it walks into moves the teacher's search avoids.
4. The student is also a bad leaf evaluator (14.16% at 2-ply). A 2-ply search reads the leaves after every move, and most of those leaves are off the teacher's path.

This closes the family "learn the value of the search player on the search player's boards". Evaluation of a fixed policy gives values that are right for following that policy and wrong for choosing moves.

### Lemma 97: exact values on the path of a policy do not bind the greedy player of those values (Jump.lean `offpath_free`, `eval_blind`, `greedy_loss_split`, `greedy_one_sided`, `greedy_trap_loss`)

Take one board with two moves a and b. The true values under the best continuation are qa and qb. The stored scores are va and vb. A greedy player picks b when vb >= va.

- The loss of the pick is at most the undervaluation of a plus the overvaluation of b: qa - qb <= (qa - va) + (vb - qb) (`greedy_loss_split`). So with both one-sided errors at most e, the pick loses at most 2e (`greedy_one_sided`). Only these two one-sided errors count. An undervalued b and an overvalued a cost nothing at this board.
- Policy evaluation makes the move of the policy exact and leaves the other move free. For any loss L there are a true value and a stored value of the other move such that the greedy player picks it and loses L (`offpath_free`). The stored value can sit above any bound, and no TD error on the path shows it (`eval_blind`).
- A greedy learner visits its own pick. Once the pick is exact, the loss is at most the undervaluation of the other move (`greedy_trap_loss`). This is the greedy trap of Lemma 92 seen as a bound: the greedy learner removes the overvaluation term by itself and keeps the undervaluation term.

Consequence for the design of a learner. The term that pe1 lets grow is the overvaluation of unvisited moves, and only the learner's own greedy visits remove it. The term that greedy TD keeps is the undervaluation of rejected moves, and only a visit to a rejected move removes it. A learner that fixes both has to play greedy almost everywhere and visit the undervalued move where the search finds one.

### Lemma 98: at a jump the on-policy target lowers the previous afterstate and the search-value target raises it (Jump.lean `onp_error`, `sv_error`, `sv_minus_onp`, `jump_opposite`, `dip_sum`)

A board where the game takes the 2-ply move a2 in place of the 1-ply move a1 is a jump. The previous afterstate holds p. For a learner at its fixed point on the 1-ply path, p = r1 + V(a1).

- On-policy 1-ply target r2 + V(a2): the error is -(gap) (`onp_error`).
- Search-value target r2 + B1(a2): the error is adv - e1 (`sv_error`).
- The two targets differ by e2 = B1(a2) - V(a2) (`sv_minus_onp`).
- With gap > 0 and adv > e1 the first error is negative and the second is positive (`jump_opposite`).
- A path with k jumps of gap at least g and no other error has a sum of on-policy errors of at most -(k g) (`dip_sum`). The on-policy learner lowers its path at every jump.

With the numbers of Measurement 90, band adv 1,000 to 3,000: gap 6,965, adv 1,575, e1 573. The on-policy error is -6,965 and the search-value error is +1,002. In the band above 10,000: -26,478 against +7,236.

This is the dip of act100o and of pe1. Each jump pushes the afterstate before it down by the rate times the gap. The afterstate upstream then looks bad to the 1-ply player and fine to the search, so a new disagreement appears there. The search-value target has the opposite sign and one seventh of the size. V(a2) is not read by it. V(a2) then gets its own plain TD update from the afterstate the game takes next, with an error of about +e2.

Run sv1000 uses this target (kernel `RANK_SV`, 6th value of `G2048_RANK` set to 3): 1-ply play, the learner's own 2-ply move where adv > 1,000 (0.63% of the moves, the player that scores 47.53% on the pool), and r2 + B1(a2) as the target of the previous afterstate at a jump.

### Measurement 99: the search-value target collapses too, upward (runs/sv1000.log)

Run sv1000: 1-ply play, the learner's own 2-ply move where adv > 1,000, and r2 + B1(a2) as the target of the previous afterstate at a jump. Before learning (three windows of 20 s): live rate 47.8 to 48.6%, moves differ on 25.3 to 25.7%, adv > 1,000 on 0.85% of the moves, mean gap 1,280, mean adv 206.

| 20 s window after the start of learning | live rate | adv > 1,000 | mean gap | mean adv |
|---|---|---|---|---|
| 1 | 32.04% | 5.17% | 2,181 | 812 |
| 2 | 15.29% | 11.35% | 4,278 | 2,257 |
| 3 | 7.03% | 14.47% | 6,890 | 3,910 |
| 4 | 2.30% | 16.65% | 9,473 | 5,666 |
| 6 | 0.46% | 18.14% | 13,360 | 8,299 |
| 9 | 0.00% | 20.82% | 25,392 | 16,188 |

The run was stopped after 3 minutes of learning. It is the fastest collapse of the series.

Reading.

1. Lemma 98 was right about the sign: the previous afterstate is no longer pushed down. The run fails in the other direction. Mean gap + mean adv = e1 + e2 goes from 1,486 to 41,580. The one-move backups of unplayed moves move away from the stored values at about 13,000 points per minute.
2. Two updates at a jump are large and positive. The previous afterstate gets adv - e1. The afterstate a2 then gets the plain TD error, about +e2, which is 8,000 to 34,000 points against a usual error of 152. Rejected afterstates share weights with other rejected afterstates. So the other rejected moves rise, their backups rise, more boards pass the threshold, and the loop feeds itself.
3. B1(a2) is a mean of maxima over afterstates that the player never visited. A maximum over values with errors is biased upward (Lemma 100). So a part of e2 can be bias and not undervaluation. The tool `truth` measures which part (Measurement 101).

Eighteen runs have now tried to teach search moves to the 1-ply player: fvi1, fvi2, fvi4, fvi5, fvi6, fvi7, fvi8, rkA, rkS1, rkS02, act100, act100o, act100c, pe1, sv1000, and the earlier ply3b, ply3sv, expl1. All ended below the starting network.

### Lemma 100: a maximum over values with errors is biased upward (Jump.lean `max_bias`, `max_bias_eq`, `max_bias_none`, `max_bias_le`)

Two moves with true scores a and b. Each stored score is the true score plus d or minus d, the four cases equally likely.

- The mean of the maximum of the stored scores is at least max(a, b) (`max_bias`) and at most max(a, b) + d (`max_bias_le`).
- For two equal moves the mean of the maximum is a + d/2 (`max_bias_eq`).
- When the moves are further apart than 2d the mean of the maximum is exact (`max_bias_none`).

Consequence. B1 of an afterstate is a mean over spawns of such maxima. On the greedy path the stored values are checked by visits and d is small (mean absolute residual 152, Measurement 90). On an afterstate the player never enters, the children were never visited either, and d is the error of unvisited afterstates, which is thousands of points (Measurement 93). There B1 is above the true score by up to d. A learner that copies B1 into V copies the bias. The next backup then reads the raised values, and the bias adds up along the path. This is the maximisation bias of Q-learning (van Hasselt 2010) at the scale of the unvisited errors.

### Measurement 102: the one-move residual is a lack of fit, and it sits on tight boards at the end of the road

Network `nets/s2oi_p2_avg8.bin`, 1-ply games from the pool of boards at the first 16384. For an afterstate a, B1(a) is the mean over the spawns of the best reward + V after the spawn, and 0 when the game ends. The residual is e(a) = B1(a) - V(a). The TD error of one game step is e(a) plus the spawn noise, so E[TD error^2] = E[e^2] + E[spawn variance].

1. No bias by empty cells (`tdbyempty`, 4,000 games to the death, 36.3 M afterstates, eval/tdbyempty_s2oi_p2_avg8.txt). The mean TD error is 1.1 +- 0.3 over all afterstates. By empty cells of the afterstate, 1 to 7: -9.3 +- 4.9, 4.9 +- 1.1, 1.3 +- 0.4, 2.6 +- 0.2, -2.3 +- 0.6, 1.1 +- 0.4, -0.5 +- 0.5. The mean absolute TD error falls from 1,123 at 1 empty cell to 142 at 7. Every death follows an afterstate with 1 empty cell (3.18 deaths per 1,000 of them).

2. Size of the residual (`tdclass`, 1,500 games stopped at the 32768, 9.88 M afterstates, eval/tdclass_s2oi_p2_avg8_stopwin.txt). RMS residual 679.8, mean absolute residual 148.6, RMS spawn noise 1,579.2. The residual is 16% of the variance of the TD error. The other 84% is the luck of the spawn, which no value function removes.

| empty cells | share of afterstates | RMS residual | mean absolute residual | RMS spawn noise | share of the squared residual |
|---|---|---|---|---|---|
| 1 | 3.36% | 2,583 | 622 | 5,139 | 48.48% |
| 2 | 13.88% | 906 | 272 | 2,475 | 24.65% |
| 3 | 25.59% | 472 | 148 | 1,042 | 12.33% |
| 4 | 28.85% | 312 | 97 | 688 | 6.09% |
| 5 | 15.85% | 433 | 91 | 1,392 | 6.44% |
| 6 | 8.09% | 274 | 76 | 553 | 1.32% |
| 7 | 3.42% | 251 | 70 | 444 | 0.46% |

Afterstates with at most 3 empty cells are 42.8% of all and hold 85.5% of the squared residual.

3. The same residual by other classes. Tile sum from 30,720 to 32,767: 9.04% of the afterstates, RMS residual 1,414, 39.14% of the squared residual. Tile sum of 32,768 or more without the tile: 0.12% and 5.28%. Five tiles of 512 or more: 13.74% of the afterstates and 32.06% of the squared residual. Six such tiles: 1.93% and 25.74%. An 8192 on the board: 44.87% and 67.74%. V below 131,072: 1.4% of the afterstates and 53.7% of the squared residual, with a mean residual of -100 to -416. These are boards on the way down, and the network still values them too high. V below 1,024 has a mean residual of +3,876.

4. Noise or lack of fit (`tdnoise`, eval/tdnoise_s2oi_p2.txt). Two saves of the same run 71 minutes apart (A = s2oi_tail_5, B = s2oi_tail_4) and their 8-save average, on the same 6.62 M afterstates.

| | RMS residual |
|---|---|
| save A | 698.0 |
| save B | 704.0 |
| average of 8 saves | 686.5 |

The residuals of A and B have correlation 0.952 (0.977 at 1 empty cell, 0.899 at 4). The residuals of A and of the average have correlation 0.980. The values themselves move more than that between saves: the RMS of V_A - V_B is 1,314 and of V_A - V_average 848.

Reading.

- If the residual were the noise of the weights, two saves would have independent residuals and the average of 8 would divide it by about 2.8. The residuals are the same to 95% and the average keeps 98% of them. So the residual is a lack of fit: the 8 patterns of 6 cells cannot hold the one-move backup on these boards. More averaging and a lower rate will not remove it.
- The values drift between saves by twice the residual. The drift is common to an afterstate and to its successors, so it cancels in the backup. It is a drift of level, and Lemma 104 says when a drift of level is harmless.
- The lack of fit is in two places that overlap: boards with at most 3 empty cells, and the last eighth of the road from 16384 to 32768.

### Measurement 103: where the games are lost and where the search earns its gain

1. Deaths by tile sum (`whereloss`, all 13,969 pool games at 1-ply, 36.63% reach the 32768, eval/whereloss_s2oi_p2_avg8.txt). The tile sum grows by 2.2 per move, so a band of 1,024 is about 460 afterstates.

| tile sum from | games that reach the band | games that die in it | share of all deaths |
|---|---|---|---|
| 16,384 to 23,551 (7 bands) | 99.96% | 5.63% | 8.9% |
| 23,552 | 94.38% | 4.47% | 7.1% |
| 24,576 | 89.91% | 2.25% | 3.6% |
| 25,600 and 26,624 | 87.66% | 1.88% | 3.0% |
| 27,648 | 85.77% | 4.10% | 6.5% |
| 28,672 | 81.67% | 2.64% | 4.2% |
| 29,696 | 79.02% | 5.09% | 8.0% |
| 30,720 | 73.94% | 8.52% | 13.4% |
| 31,744 | 65.42% | 23.42% | 37.0% |
| 32,768, tile not made yet | 41.99% | 5.36% | 8.5% |

A tile sum of 30,720 or more holds 58.9% of all deaths in about 9% of the afterstates. From the first board at 30,720 the 1-ply player wins 49.31% +- 0.49 (10,413 boards, `pools/s2oi_band30720.bin`). In bands of 64 the death rate per band rises from 0.4 to 2.9% after 31,744 to 3.7% at 32,256, 6.7% and 7.8% in the last two bands below 32,768, and 12.6% in the 18 afterstates where the sum is 32,768 or more and the tile is not made yet. This is Lemma 32 at work: the board holds at least popcount(S/2) tiles, and the popcount is largest just below 32,768. The bands that end at 24,576, 28,672, 30,720, 31,744 and 32,768 are the bands with the most deaths, and each of them ends where a chain of merges makes room.

2. Search depth by tile sum (`bandsearch`, 1,024 pool boards, seed 7, eval/bandsearch.txt).

| plies below 30,720 | plies from 30,720 | 32768 | leaf evaluations per move |
|---|---|---|---|
| 1 | 1 | 36.13% +- 1.50 | 3 |
| 1 | 3 | 47.56% +- 1.56 | 47 |
| 3 | 1 | 45.70% +- 1.56 | 605 |
| 3 | 3 | 58.79% +- 1.54 | 654 |

With 1-ply below 31,744 and 3-ply from there: 43.46% +- 1.55 at 20 leaf evaluations per move.

Reading.

- The win rate is close to a product of two factors. The road before 30,720 gives the factor 1.265 or 1.236 when it goes from 1-ply to 3-ply. The band from 30,720 gives 1.316 or 1.286. The band is 9.7% of the moves and gives more than the other 90%.
- 3-ply in the band alone costs 7% of 3-ply everywhere and gives half of its gain.
- An estimate for the 3-ply player. The 1-ply player reaches the band in 73.9% of the games and wins 49% from there. If boards entered by the 3-ply player are worth the same, 45.70% means that the 3-ply player reaches the band in about 93% of the games, and 58.79% means that it wins about 63% from there. Then about 34 of the 41 points lost by the 3-ply player are lost in the band. A direct count needs `whereloss` at 3-ply.
- So both players lose most of their games in the last 900 moves before the 32768. A method that only helps there has a ceiling: with 1-ply play before the band no method wins more than 73.9% from the pool.

### Lemma 104: a table split by the tile sum never sets two tables against each other inside one decision (Split.lean `mergeRow_sum`, `mergeRow_len`, `sum_split_safe`, `empty_split_differs`, `empty_split_flip`, `same_table_keep`, `same_table_scale`)

A multi-stage network picks the weight table of a board from a feature of the board. Take two late tables, and call a level difference a constant c added to every value of one table.

- A move keeps the tile sum (`move_sum`, also Move.lean). So all afterstates of one board have the same tile sum. If the table is chosen from the largest tile and the tile sum, two afterstates of one board with the same largest tile read the same table (`sum_split_safe`).
- A constant added to the table that both afterstates read keeps their order (`same_table_keep`). So does any increasing change of unit of that table (`same_table_scale`).
- Each merge removes one tile (`mergeRow_len`), so two afterstates of one board can differ in empty cells. Under a split by empty cells they can read different tables (`empty_split_differs`), and then a level difference larger than their value gap reverses the choice (`empty_split_flip`).

Consequences for the split used in run band30 (kernel `SUMSPLIT`: a board whose largest tile is the 16384 and whose tile sum is 30,720 or more reads the third table).

1. In a 1-ply decision inside the band every afterstate without a 32768 reads the band table. The only decision that reads two tables is the one where a move makes the 32768. This is the same kind of border that every multi-stage network has at the first 16384.
2. The level drift between saves of Measurement 102 (RMS 1,314 for two saves) cannot change a decision inside the band. Under the split by empty cells (run tight3) it can, on every board whose moves end on both sides of the limit.
3. In an N-ply search the tile sum of a leaf is the tile sum of the root plus the spawned tiles. It does not depend on the moves. So every root move has the same probability of leaves in each table, and a level difference c shifts every root move by the same c times that probability. The exceptions are the branches that end in a dead board (worth 0, no shift) and the branches that make the 32768.
4. The band table can hold another quantity than the other tables, for example the probability of making the 32768, as long as the afterstate that makes the 32768 gets the top value of that quantity. A split by empty cells cannot do this.


### Lemma 105: a weight mix of two networks is the mix of their values, and the larger margin wins each board (Mix.lean `mix_value`, `mix_margin`, `mix_agree`, `mix_flip`, `mix_flip_tenth`, `mix_threshold`, `mix_below_both`, `avg_keeps_sign`)

Two networks A and B of one architecture read the same cells of their tables for a board. Write p and q for two weights of 0 or more.

- The file p A + q B, mixed cell by cell, has the value p V_A + q V_B on every board (`mix_value`). So an ensemble of two networks of one architecture costs nothing in play.
- The margin of the mix between two moves is p times the margin of A plus q times the margin of B (`mix_margin`).
- Where A and B prefer the same move, the mix prefers it too (`mix_agree`).
- Where they disagree, the larger weighted margin wins, whatever network is right (`mix_flip`). With weights 9 and 1 the mix follows B against A when the margin of B is more than 9 times the margin of A (`mix_flip_tenth`, `mix_threshold`).
- A mix can be worse than both networks. Two boards, A right on the first by 1 and wrong on the second by 10, B the other way round. Each network loses one board and the even mix loses both (`mix_below_both`).
- If every member has a margin of 0 or more for a move, the sum has too (`avg_keeps_sign`). This is the case of the saves of one run on the path of that run.

### Measurement 106: the weight mix of two independent runs is below both (runs/mixnets.py, eval/gpu_eval.txt tags mix_s2oi_combo_*)

A = `nets/s2oi_p2_avg8.bin` (36.44% +- 0.41 at 1-ply on the 16384 pool). B = `combo_w64b.bin` (29.41%). Both are 2-stage 8x6 files, trained in separate runs. Mix (1 - x) A + x B, 13,969 pool games at 1-ply:

| x | 0 | 0.10 | 0.25 | 0.50 | 1 |
|---|---|---|---|---|---|
| 32768 | 36.44% | 32.37% | 25.60% | 18.68% | 29.41% |

A tenth of B costs 4 points, and the even mix is 10.7 points below the weaker network.

Reading with Lemma 105. A greedy TD learner has values of the right size only where its own player goes (Lemma 92, Lemma 97). Off its path the values of rejected moves are off by 39,000 points (Measurement 93), against a margin of a few hundred between the two best moves on the path. On the boards of the player of A the margins of B can then be much larger than the margins of A and wrong, and by `mix_flip_tenth` a margin 9 times larger wins the vote at x = 0.10. The mix player then leaves the path of A too, where the values of A are off as well. This explanation fits the numbers. The margins of B on the path of A were not measured.

The average of saves of one run (Measurement 78, +3 points) is the other case of the same lemma: the saves share one path, their margins have the same sign on it, and only the noise is averaged out.

Consequence. A free ensemble needs members that share a path: saves of one run, or runs that restart from the same pool of boards under the same player. Two networks from separate runs cannot be mixed in weight space. They can still vote in a search, where each one is asked about its own leaves, at twice the cost.

### Lemma 107: the rollout player is one step of policy improvement, and k steps are exact for k decisions (Roll.lean `improve_sel`, `improve`, `rollout_ge_all`, `improve_gap`, `improve_thr`, `vsel_le_opt`, `iter_opt`, `iter_one`, `rollout_last_exact`, `ex_values`)

A game is a finite tree of leaves, chance nodes and choice nodes. The base player takes a fixed child at every choice. The rollout player takes the child with the best base value. The base value of a move is the value of that move followed by the base player to the end.

- A player that only leaves the base move for a move with a base value at least as high is at least as good as the base player from every position (`improve_sel`). The rollout player is such a player (`improve`). The rollout player with a threshold d of 0 or more is one too (`improve_thr`).
- At a choice the rollout player is at least as good as any first move followed by the base player (`rollout_ge_all`). So its gain is at least the base-value gap of the move it takes (`improve_gap`).
- No such player beats best play (`vsel_le_opt`).
- k steps of improvement give best play in every position with at most k choices left on every path (`iter_opt`). One step is the rollout player (`iter_one`). So the rollout player plays the last decision of every game exactly (`rollout_last_exact`).
- The rollout player can sit strictly between the base player and best play: values 0, 1 and 5 in a game of two decisions (`ex_values`).

In 2048 the base player is the 1-ply player of the network and the payoff is 1 when the game makes the 32768. The base values are measured by played games. They are not read from the network, so they do not carry the errors of the network off its path (Lemma 97).

### Measurement 108: the rollout player gains 4.6 points, less than a search of the same cost (src/bin/rollplay.rs, eval/rollplay.txt)

Network `s2oi_p2_avg8.bin`, 64 games from the pool of boards at tile sum 31744, seed 11. The rollout player judges the top 3 moves with 128 to 2048 played games each and leaves the 1-ply move when another move is ahead by 3 standard errors.

- It leaves the 1-ply move on 138 of 27,349 moves (0.50%). Fresh rollouts at those moves (4096 per move) give a mean advantage of 0.0213 in the probability of the 32768. The advantage is positive at 65% of them.
- Measured gain over the 1-ply player: 4.59 +- 0.82 points per game.
- Cost: 3318 M rollout moves for 64 games, 318 s on 16 cores. A 3-ply search gains 13.5 points on a pool of the same kind (Measurement 103) for 1.4 s per game per core.

The rollout player is closed as a player. Lemma 107 holds, but one step of improvement bought with played games costs more than a search that reads the network. The measurement keeps one use: fresh rollouts are an unbiased judge of a single move (Measurement 113 uses the same idea).

### Measurement 109: tile downgrading at the root does not transfer to this network (src/bin/bandsearch.rs `--down`, eval/bandsearch.txt)

Tile downgrading (Guei et al., arXiv 2111.11090) halves the tiles of a board before the network reads it, so a late board looks like an earlier board that the network knows better. Network `s2oi_p2_avg8.bin`, 1-ply, the root board downgraded:

| pool | downgraded moves | 32768 |
|---|---|---|
| first 16384, 1024 games | none | 36.44% +- 0.41 (13,969 games) |
| first 16384, 1024 games | all | 9.38% +- 0.91 |
| first 16384, 1024 games | from tile sum 30720 (8.9% of the moves) | 11.13% +- 0.98 |
| tile sum 30720, 512 games | none | 50.39% +- 2.21 |
| tile sum 30720, 512 games | all, 1-ply | 14.26% +- 1.55 |
| tile sum 30720, 512 games | all, 3-ply | 19.73% +- 1.76 |

Our network has a late table trained on the real late boards. The downgraded board is read by tables that never saw the same arrangement with a 16384 in it, and the value of the missing top tile is lost. In the paper the method serves boards beyond the training range (a 32768 on the board), which is not our case before the 32768. Closed.

### Measurement 110: deaths by rung on the last part of the road, and the overtime (src/bin/rungdeath.rs, eval/rungdeath.txt)

10,413 games from the pool of boards at tile sum 30720, seed 7. A rung is the stretch between two tile sums 32768 - 2^j.

| from tile sum | reach the next rung, 1-ply `s2oi_p2_avg8` | 1-ply with the band table (`band30_b30a_avg4`) | 3-ply `s2oi_p2_avg8` (2048 games) |
|---|---|---|---|
| 30720 | 89.48% | 88.93% | 92.50% |
| 31744 | 89.36% | 90.60% | 94.60% |
| 32256 | 90.49% | 92.06% | 94.57% |
| 32512 | 91.01% | 92.49% | 95.62% |
| 32640 | 93.85% | 94.11% | 96.84% |
| 32704 | 96.47% | 96.70% | 98.27% |
| 32736 | 98.37% | 98.50% | 98.83% |
| 32766, then the 32768 tile | 85.47% | 86.80% | 87.28% |
| whole road | 48.87% | 51.99% | 64.01% |

- Each of the first four rungs costs about 10% of the games at 1-ply and 5 to 7% at 3-ply. The rungs halve in length (465, 233, 116, 58 moves), so the death rate per move doubles from one rung to the next. Lemma 114 gives the cause: the tile sum forces the number of tiles.
- The overtime is the stretch after tile sum 32766 with no 32768 tile yet. About 20 boards per game. 13 to 15% of the games that reach it die there, and a 3-ply search recovers only 1.8 points of that. A deeper search does not repair the overtime. The loss is decided before, by the order of the chain.

### Measurement 111: a table for the last band and a table for tight boards add up (nets/bt_a.bin, eval/bt_combo.txt, eval/gpu_eval.txt tags bt_a_1ply, bt_a_scratch1)

All from the 13,969 boards at the first 16384, 1-ply, 32768 rate:

| network | late tables | 32768 |
|---|---|---|
| `s2oi_p2_avg8` | 1 | 36.44% +- 0.41 |
| `band30_b30a_avg4` | + boards with tile sum 30720 or more | 38.50% +- 0.41 |
| `tight3_tg3b_avg8` | + boards with at most 3 empty cells | 38.55% +- 0.41 |
| `tight3` running average of 8 saves | same | 38.74% +- 0.41 |
| `bt_a` | both tables, the band table first | 39.81% +- 0.41 (CPU), 39.57% +- 0.41 (GPU, other seeds) |

`bt_a` is built without any training: the early and the open late table of `s2oi_p2_avg8`, the band table of `band30`, the tight table of `tight3` (`runs/assemble.py`). Both specialist tables were trained against the same frozen late table, so they fit together. The gains are 2.06 and 2.11 points alone and 3.37 together.

From an empty board, 16,384 games at 1-ply: 33.49% +- 0.37 (score 413,823, 16384 at 84.97%). The network `s2oi_p2_avg8` gives 31.09% +- 0.36, and the best published 1-ply result is 33.55% (Guei et al., 3 stages).

### Lemma 112: a table map, and a specialist table is only valid on its own domain (kernels/td.cu `TMAP`, src/net.rs `stage_base`, src/bin/splitcheck.rs, eval/bt_combo.txt)

The table of a late board is now given by a map. The band k of a board is the number of the sums S_1 < ... < S_n at or below its tile sum. A board is tight when it has at most K empty cells. `G2048_TMAP=o_0,...,o_n,t_0,...,t_n` sends an open board of band k to table o_k and a tight board to table t_k. A board with a 32768 always uses table 1. Three independent implementations (GPU kernel, CPU network, the checker) agree on 1,301,597 late boards for each map in use (`splitcheck`, 0 disagreements).

Two rules for a start without loss.

1. A new table must start as a copy of a table that was trained on a superset of its boards. Measured: a 7-table file whose band tables [24576, 28672) and [28672, 30720) were copies of the tight table scores 12.17% +- 0.28 at 1-ply, against 39.81% for the same tables laid out right. The tight table never saw a board with more than 3 empty cells, and its values there are arbitrary (Lemma 97 again: values off the training set do not bind).
2. A table that is read as a target after the end of training games must not be trained by them. The joint trainer ends a game at the 32768 and bootstraps from the value of that afterstate in table 1. So table 1 holds only boards with a 32768 and stays frozen. The open boards below the 32768 get their own copy.

By rule 1 the map `SUMSPLIT=30720 TIGHT=3 TMAP=1,2,3,2` is the network `bt_a`, and any refinement of it starts at the same strength when each new table is a copy of the table it splits.

### Measurement 113: where the 1-ply and the 2-ply move differ, the real continuation (src/bin/truth.rs, eval/truth_s2oi_p2_avg8.txt)

Network `s2oi_p2_avg8.bin`, 2000 games from the 16384 pool at 1-ply. On one board in 10 where the 2-ply move a2 differs from the 1-ply move a1 and the 2-ply search claims an advantage above 300 points, both moves are continued by 4 games of the 1-ply player. 37,132 boards, about 186 such boards per game. V = network value of the move, B1 = its one-move backup, G = mean score of the continued games.

| claimed advantage | boards | G(a2) - G(a1) | 32768 rate, a2 - a1 | G - V for a1 | G - V for a2 | G - B1 for a1 | G - B1 for a2 |
|---|---|---|---|---|---|---|---|
| 300 to 1000 | 27,688 | -42 +- 565 | 0.06% +- 0.21 | -1592 | +1221 | -1393 | -1949 |
| 1000 to 3000 | 7,225 | 648 +- 1070 | 0.01% +- 0.38 | -1535 | +6047 | -906 | -1872 |
| 3000 to 10000 | 1,866 | 2130 +- 2004 | 0.46% +- 0.71 | -2342 | +12244 | -486 | -3350 |
| above 10000 | 353 | 4889 +- 4103 | 3.19% +- 1.56 | -5407 | +28287 | +1996 | -10749 |
| all | 37,132 | 248 +- 482 | 0.10% +- 0.17 | -1655 | +2972 | -1221 | -2088 |

- The network overrates the move it prefers and underrates the move it rejects (G - V of -1655 and +2972). This is the bias of a maximum over values with errors (Lemma 100), seen from both sides.
- The one-move backup overrates both moves, and the 2-ply move more (-2088 against -1221). Of the claimed mean advantage of 1116 points, 248 +- 482 is real when the game goes on at 1-ply. A search partly follows its own optimism.
- The real gain sits in few boards. A claimed advantage above 10,000 points happens about 1.8 times per game and is worth 3.19 +- 1.56 points of 32768 rate each time. The other 184 disagreements per game are worth 0.1% each or less, below what this run can resolve.
- The 2-ply player still gains 15 points over the 1-ply player on this pool (51.47% against 36.44%). The sum of the rows allows it (186 x 0.10% = 18.6 +- 31 points), and a 2-ply move is also worth more when the 2-ply player continues the game.

### Lemma 114: the tile sum forces the number of tiles, so the last rungs force a full board (Pop.lean `pc_succ`, `pc_add_pow`, `tiles_ge_pc`, `empty_le`, `pc_values`, `no_jump`, `bottleneck`, `pc_shift`, `pc_ones`, `rung_tiles`, `rung_32256`, `rung_32512`, `rung_32736`)

Write pc(S) for the number of ones in the binary writing of S.

- Adding one tile to a sum raises pc by at most 1 (`pc_add_pow`). So a board with tile sum S holds at least pc(S) tiles (`tiles_ge_pc`) and has at most 16 - pc(S) empty cells (`empty_le`). No player can do better. Equality needs every tile to be different.
- The rung law (`rung_tiles`). When the k largest tiles of the chain are in place, the tile sum is 2^j (2^k - 1) + r with r below 2^j, and the board holds at least k + pc(r) tiles. From tile sum 32256 on that is 6 + pc(r), from 32512 on 7 + pc(r), from 32736 on 10 + pc(r).
- The tile sum grows by 2 or 4 per move, so no game jumps over both 32764 and 32766 (`no_jump`). pc is 13 and 14 there (`pc_values`). Every game that makes the 32768 from a 16384 passes a board with at least 13 tiles (`bottleneck`).

Reading. On the rung that starts at 32768 - 2^j the rest r runs over the even numbers below 2^j, and its mean pc is (j - 1) / 2. The mean floor of the number of tiles is 15 - j + (j - 1) / 2. That is 9.5 tiles at j = 10, 10.5 at j = 8, 11.5 at j = 6, 12.5 at j = 4. The real boards hold the floor plus the tiles that are not merged yet. So the room to move shrinks by half a cell per rung whatever the player does, and the death rate per move doubles per rung (Measurement 110).

Two uses.

1. The split "at most 3 empty cells" mixes a forced part and a free part. The number of empty cells is 16 - pc(S) - x, where the excess x = tiles - pc(S) counts the tiles the player has not merged. On the last rungs every board is tight by force and the tight split says nothing. The excess x is the part the player controls. It is a candidate split variable for the last bands.
2. The bands of the table map follow the rungs. A table per rung sees boards with the same forced tiles.

### Lemma 115: the win horizon (Horizon.lean `step_nopair`, `reach_nopair`, `pair_needs`, `win_horizon`, `overtime_13`, `see_32768`, `see_3ply`, `see_5ply`, `chain_tight`)

Write c(e) for the number of tiles 2^e on a board. A tile merges at most once per move. So a move takes p(e) pairs of tiles 2^e away and gives p(e) tiles 2^(e+1), and then one tile 2 or 4 is added (`Step`). Say that a board has no pair above 2^k when c(e) is at most 1 for every e above k (`NoPair`).

- One move raises the largest value that holds a pair by one step at most: no pair above 2^k (k at least 2) gives no pair above 2^(k+1) after the move (`step_nopair`). After t moves there is no pair above 2^(k+t) (`reach_nopair`).
- The tile 2^(m+1) is made from a pair at 2^m. From a board with no pair above 2^k that pair is at least m - k moves away (`pair_needs`), so the tile 2^(m+1) is made by move number m - k + 1 at the earliest (`win_horizon`).
- The bound is reached in the model of the counts: from the chain 16384, 8192, ..., 8, 4, 4 the pair of 16384 stands after 12 moves (`chain_tight`), and never sooner (`overtime_13`).

Reading for the 32768 (m = 14). Let q be the largest value that holds a pair. The 32768 is at least 15 - log2(q) moves away. At the entry of the overtime the board is the chain with one pair at the 2s or the 4s, so the 32768 is 13 or 14 moves away at least. A search of d moves sees a 32768 only when a pair at 2^(15-d) or above is on the board: a pair of 4096 for 3 moves (`see_3ply`), a pair of 1024 for 5 moves (`see_5ply`).

Three uses.

1. The overtime cannot be searched to its end. For the first ten moves of it no search of 3 or 5 moves sees the 32768, and the decision rests on the leaf values. This fits Measurement 110: a 3-ply search recovers 1.8 points of the 13 to 15% lost there.
2. The reward of the 32768 reaches the entry of the overtime through 13 one-step updates at least. The table for the overtime (table 10 of the 11-table layout) is the place where this chain of updates lives, with no other boards to fit.
3. log2(q) is a clock inside the overtime that the player cannot rush: it grows by one per move at most. It can split the overtime boards by the distance to the end.

### Lemma 116: the survival upper bound (Upper.lean `upper_bound`, `bound_tightens`, `bound_antitone`, `upper_bound_policy`; src/bin/survive.rs; eval/survive.txt)

Write S(b, d) for the largest probability, over all ways of playing, that d more moves can be made from board b. A board with a 32768 counts as a success. S(b, 0) = 1, S of a dead board is 0, and S(b, d) is the largest over the legal moves of the mean over the spawns of S(next board, d - 1). No network is used.

- For every board b, every player and every depth d: P(the player reaches the 32768 from b) is at most S(b, d) (`upper_bound`, `upper_bound_policy`). The proof uses one property of the backup: it keeps the order between two value functions.
- The bound gets tighter with the depth: S(b, d + 1) is at most S(b, d) (`bound_tightens`, `bound_antitone`).
- S(b, d) = 1 when b has d empty cells or more (Lemma 8), so the recursion stops early on open boards.

Measurement 116 (bt_b, the 6636 boards on which a 1-ply game first has a tile sum of 32766 or more, the entry of the overtime).

| depth d | mean of S(b, d) | real 1-ply games that make d moves |
|---|---|---|
| 2 | 98.37% | 98.19% |
| 4 | 90.96% | 89.27% |
| 6 | 88.96% | 87.45% |
| 8 | 88.23% | 87.12% |
| 10 | 88.00% | 86.97% |
| 12 | 87.96% | 86.91% |

The real games reach the 32768 86.38% of the time. So no player wins more than 87.96% from these boards, and the 1-ply network already wins 86.38%. The play inside the overtime is within 1.6 points of the best possible. The loss of the overtime (12 to 14% of the games that enter it) is decided by the boards on which the games arrive.

Three more facts from the same tool.

1. Survival first does not work as a move rule. A player that takes the move with the best S(., 6) and breaks ties with the network wins 39.18% from the boards at tile sum 32700, against 81.60% for the network alone (7104 games). With S(., 8) it wins 40.99%. The reason is the horizon: S at depth 6 or 8 is 1 on most moves, and where it is below 1 it prefers a move that is safe for 8 moves and loses the chain.
2. S as a factor does not help either. Taking the largest S times the network score gives 81.62% at depth 6 and 82.12% at depth 8, against 81.60%. With S to the power 4 it gives 80.19%.
3. The one-row trap. On the rigid snake (the chain 16384, 8192, ..., packed in order with the small tiles in one row), S stops at 0.91 = 1 - 0.1 x 0.9: one spawn of a 4 in the wrong cell, followed by one spawn of a 2, fills the last row with tiles that do not merge. But safe arrival boards exist: 5.8% of the real arrival boards have S(b, 12) = 1 (the table above: 94.17% have S below 1). In a sample of 56 of them, 54 still have S = 1 at depth 14, and 53 of the 56 games won. These boards have their small tiles and empty cells spread over two lines.

Reading. The lever for the last 13% is the shape of the arrival, and the shape is set tens of moves before the overtime. A value function sees it only if the reward of the 32768 has travelled back that far (Lemma 115, use 2).

The reward potential (Upper.lean `merge_potential`, `spawn_potential`). Give a tile 2^e the potential (e - 1) 2^e and let F(b) be the sum over the tiles of b. A merge of two tiles 2^e pays 2^(e+1) points and raises F by the same amount. So the reward of a move is F(afterstate) - F(board), and the score of a game is F(last board) - 4 x (number of spawned 4s). The score carries no information beyond the board and the count of 4s.

### Lemma 117: the luck-adjusted outcome (Luck.lean `luck_identity`, `luck_exact`, `luck_diff`, `luck_mean_zero`, `luck_mean_zero_scaled`; src/bin/luck.rs, runs/luckfit.py)

A game is a path: board s_0, the afterstate x_0 the player moves to, a spawn, board s_1, and so on to the last board s_T. Let Z be the outcome (1 if the game made the 32768). Take any function U on boards and write Ubar(x) for the exact mean of U over the spawns of the afterstate x. The luck of spawn t is U(s_{t+1}) - Ubar(x_t).

- Every luck has mean zero given the game so far, whatever the player and whatever U (`luck_mean_zero`). A weight chosen before the spawn keeps the mean at zero (`luck_mean_zero_scaled`). So Z minus any such weighted sum of the lucks of the game has the same mean as Z. It is an unbiased estimate of the win rate.
- The identity (`luck_identity`): Z - (sum of the lucks) = U(s_0) + (Z - U(s_T)) + sum over t of (Ubar(x_t) - U(s_t)). The spawns have left the formula. What remains is the value at the start, the error of U at the end, and the one-step errors of U along the path.
- If U is the true win chance of the player, every one-step error is zero and Z - (sum of the lucks) = U(s_0) in every game (`luck_exact`). The estimate then has no variance at all. Between two games the adjusted outcomes differ only through the errors of U (`luck_diff`).

Reading. The number of games an evaluation needs is set by how wrong U is, and no longer by the luck of the spawns. The search already computes what is needed: after a PLY-ply search of s_t, the search value of x_t is the mean over the spawns of the (PLY - 1)-ply values of the next boards, so the luck costs one cached lookup per move. The network values are scores and not win chances, so the lucks are summed per band of the tile sum and the weights of the bands are fitted on other games (cross-fitting). This is the idea of the AIVAT estimator of poker (Burch, Schmid, Moravcik, Bowling, 2018) applied to 2048. One web search on 2026-11-11 found no use of it in work on 2048.

### Lemma 118: a game cut at a level (Cut.lean `comp_cut`, `comp_split`, `stage_linear`, `stage_mono`, `split_compare`, `split_improve`, `split_ceiling`; src/bin/luck.rs `--dump`, runs/rungdepth.sh)

A cut is a set of boards that a game enters before it can win and never leaves. The boards with a tile sum of S or more are a cut for every S up to 32768, because the tile sum never goes down and a board with a 32768 has a tile sum of 32768 at least. Take two players. The composite player plays as player 1 before the cut and as player 2 from the cut on. The board of arrival is the first board of the game inside the cut.

- The splitting identity (`comp_split`). P(the composite player wins) = the mean, over the games of player 1 up to the cut, of P(player 2 wins from the board of arrival). A game that dies before the cut counts 0. On the cut the composite player is player 2 (`comp_cut`).
- The first stage is linear in what the cut pays (`stage_linear`). So for two second players behind the same first player, the difference of the two win rates is the mean over the boards of arrival of the difference of their chances from that board (`split_compare`).
- A second player that is at least as good from every board of the cut gives a composite player that is at least as good (`split_improve`, from `stage_mono`).
- The ceiling (`split_ceiling`). If no second player wins more than c from any board of the cut, the composite player wins at most c times P(player 1 arrives).

Three uses.

1. A pool of boards of arrival. `luck --dump S FILE` plays player 1 once and keeps the boards. Every question about the play after S is then answered by games that start at S. For S = 31744 a game is 500 moves at most in place of 7,400 from the first 16384, so a run costs 15 times less at 3-ply, and the luck adjustment (Lemma 117) applies on top.
2. A comparison of two ways to play the last part of the road needs no new game on the first part, and its error has no term from the first part.
3. The win rate of a depth schedule "d1 below S, d2 from S" is P(the d1 player arrives at S) times the mean win rate of the d2 player from the pool of the d1 player. The two factors are measured apart.

One caution. The pool belongs to player 1. A second player that also plays the first part would arrive on other boards, so a rate from the pool of the 3-ply player is the rate of the schedule "3-ply, then player 2" and of no other.

### Lemma 119: how to share the games between two levels (Cut.lean `alloc_two`, `alloc_bound`, `alloc_opt`)

The win rate is a product p1 p2 of two rates measured apart, with n1 games on the first part and n2 on the second. To first order the relative variance of the product is a1 / n1 + a2 / n2, with a_k = var_k / p_k^2 and var_k the variance of one adjusted outcome of level k. A game of level k costs c_k seconds. For every n1 and n2:

(a1 / n1 + a2 / n2) (c1 n1 + c2 n2) is at least (sqrt(a1 c1) + sqrt(a2 c2))^2,

with equality exactly when n1 / n2 = sqrt(a1 / c1) / sqrt(a2 / c2). The proof is one identity (`alloc_two`, with a_k = x_k^2 and c_k = y_k^2): the left side minus the right side, with the denominators cleared, is the square (x1 y2 n2 - x2 y1 n1)^2.

Reading. The share of the games of a level goes with the square root of its variance per second of cost. Numbers for the schedule "3-ply, then 5-ply from 31744": p1 = 0.899 and c1 = 1.5 s for the first part, p2 = 0.74 for the second part with a variance ratio of 10 from the luck adjustment and about 40 s per game. Then a1 = 0.112, a2 = 0.035 and n1 / n2 = 9. The 4096 games already played on the first part go with about 450 deep games on the second. More deep games than that are spent on a number whose error comes from the first part.

### Lemma 120: stochastic rounding of a float32 update (Round.lean `sround_mean`, `nearest_small`, `nearest_grid`, `skew_reversal`, `bias_is_reward`; kernels/td.cu `sround`, runs/sroundtest.sh)

A float32 weight sits on a grid of spacing u (2^-12 for a weight between 2048 and 4096). A step d = k u + r with 0 <= r < u falls between two grid points.

- Round-to-nearest loses every step below half a spacing (`nearest_small`) and keeps a step on the grid (`nearest_grid`). So n small positive steps and one large negative step of m spacings add up to -m u whatever n is (`skew_reversal`). The TD errors of 2048 have this shape: many small positive errors and a few large negative ones at the deaths. This is Lemma 11 again, with a proof.
- Stochastic rounding takes the step (k + 1) u with the chance r / u and the step k u otherwise. Its mean is d (`sround_mean`), for every d and every u. The weight plus the step is on the grid, so the addition is exact.
- A constant bias b per update at the rate a moves the fixed point of TD as a reward of b / a per move would (`bias_is_reward`): the value of a board moves by (b / a) times the number of moves that are left.

In the kernel (`G2048_SROUND=1`) the spacing is read from the bits of the weight, d is split with one random number per weight (a small generator seeded from the game), and the rounded step goes through the same atomic add. It costs no memory. 64-bit weights (Lemma 11's fix) double the tables, and 9 trained tables of the 11-table layout do not fit in 8 GB then.

Measurement 120 (runs/sroundtest.sh: the late table of `s2oi_p2_avg8`, 40 s of training per mode from the same start, the GPU shared with the joint run; net change of the sum of the weights per 10^9 positions).

| rate per weight | float32, nearest | float32, stochastic | 64-bit |
|---|---|---|---|
| 1.5625e-4 | 15.04 M | 15.78 M | 16.17 M |
| 7.8125e-5 | 9.38 M | 10.11 M | 10.35 M |
| 1.5625e-5 | 0.78 M | 2.97 M | 2.87 M |

Round-to-nearest loses 7% of the net change at 1.5625e-4, 9% at 7.8125e-5 and 73% at 1.5625e-5. Stochastic rounding stays within 3% of the 64-bit run at the three rates. Speed in this shared test: 17.5 M positions per second with nearest, 15.3 with stochastic rounding, 14.3 with 64-bit weights.

Size of the bias in play. At 7.8125e-5 the loss against the 64-bit run is 0.97 M per 10^9 positions, a bias of -0.00097 per update of a value. One update moves a value by 0.005 times the TD error, so the bias is a reward of -0.19 point per move, against about 26 points of score per move. That is small. At 1.5625e-5 the same count gives -2.1 points per move on a step of 0.001 times the error, which is why that rate failed in float32.

### Measurement 121: what search depth is worth on the last rungs (pools/f94_3ply_31744.bin, eval/rung.txt, eval/rung_detail.txt, runs/luckpair.py)

The pool: the 3,686 boards on which the 3-ply player of the f94 average first has a tile sum of 31744 or more (4,096 games from the pool of the first 16384, so 89.99% arrive). From each board one game per depth, same seed, luck-adjusted, and the difference to the 3-ply run is taken game by game with fixed band weights (Lemmas 117 and 118).

| plies from 31744 | 32768 rate from the pool | difference to 3-ply | seconds per game per core |
|---|---|---|---|
| 1 | 68.13% +- 0.19 | -6.48 +- 0.21 | 0.003 |
| 2 | 72.59% +- 0.20 | -2.02 +- 0.21 | 0.007 |
| 3 | 74.61% +- 0.18 | 0 | 0.055 |
| 4 | 75.81% +- 0.17 | +1.19 +- 0.18 | 0.63 |
| 5 (first 1,024 boards) | 76.37% +- 0.30 | +1.79 +- 0.30 | 5.3 |
| 5, pruned at 0.01 (first 1,024 boards) | 76.21% +- 0.32 | +1.64 +- 0.32 | 2.6 |
| 6, pruned at 0.01 (first 1,024 boards) | 76.53% +- 0.32 | +1.95 +- 0.32 | 6.4 |

The plain count of the 5-ply run is 73.93% +- 1.37 and its plain difference to 3-ply is -1.37 +- 1.44. The adjusted difference is +1.64 +- 0.32. Without the luck adjustment this run says nothing.

Rate of each rung (share of the games that reach a tile sum and go on to the next one):

| from | 1-ply | 2-ply | 3-ply | 4-ply |
|---|---|---|---|---|
| 31744 | 93.98% | 96.23% | 96.45% | 96.58% |
| 32256 | 94.72% | 96.28% | 96.48% | 97.19% |
| 32512 | 94.64% | 95.72% | 96.12% | 96.53% |
| 32640 | 96.49% | 96.85% | 97.00% | 97.22% |
| 32704 | 98.06% | 98.39% | 98.69% | 98.46% |
| 32736 | 97.96% | 97.75% | 98.23% | 98.40% |
| 32766 (overtime) | 88.12% | 89.00% | 89.65% | 89.00% |

Each rate has an error of 0.2 to 0.6 point.

Reading.

- The gain per ply shrinks by about half each time: 4.5, 2.0, 1.2, 0.6, 0.3 points. The curve points to a limit near 77% from this pool for this network, however deep the search.
- Pruning at 0.01 costs nothing that can be measured (-0.15 +- 0.23 against the exact 5-ply search on the same boards) and halves the time.
- The overtime does not move with the depth (88 to 90% at every depth), as Lemma 115 and Lemma 116 say: the play inside it is near its best and the loss is set by the board of arrival.
- At 4-ply the four long rungs still lose 2.8 to 3.5% each and the overtime 11%. These five items are 22 of the 24 points lost from the pool.
- Price: the fourth ply costs 11 times the third for 1.2 points. A 3-ply game from an empty board costs 3.9 s per core, so 4-ply on the last part alone adds about 15% to it.

### Lemma 122: the inert blocks and the exact ceiling of the last rungs (Relax.lean `merge_is_small`, `merge_dichotomy`, `small_merge_keeps`, `spawn_keeps`, `quiet_keeps`, `quiet_blocks`, `quiet_no_top`, `quiet_then_dichotomy`, `lower_goal_first`; src/relax.rs, src/bin/relax.rs; eval/relax_6_9.txt)

Fix G between 3 and 14. Call a board G-distinct when its tiles 2^G and above are pairwise distinct. Call the merge of two tiles 2^(G-1) the goal merge of level G.

- On a G-distinct board two equal tiles are below 2^G (`merge_is_small`). So every merge is either quiet (its result is below 2^G) or the goal merge (`merge_dichotomy`).
- A quiet merge and a spawn keep the board G-distinct and leave the count of every tile 2^G and above unchanged (`small_merge_keeps`, `spawn_keeps`, `quiet_keeps`, `quiet_blocks`). So until the goal merge the tiles 2^G and above are inert blocks: they slide, they never merge, and their values do not matter.
- No 32768 appears before the goal merge (`quiet_no_top`). So for every player, P(32768 from b) is at most R_G(b), the largest probability, over all ways of playing, that the goal merge happens. This is the order argument of Lemma 116 with an event that the 32768 needs.
- R_G is the value of a small game, the blocks game: k blocks in any of the C(16, k) layouts, the other n = 16 - k cells with tiles below 2^G, all four moves allowed. It has C(16, k) G^n states, 8 times fewer with the symmetries of the square applied to the layout. A move keeps the tile sum of the small tiles and a spawn adds 2 or 4, so the game is solved exactly in one backward pass over that sum with three layers in memory.
- If the chain is also distinct down to a lower level G' < G, the goal merge of level G needs the goal merge of level G' first (`lower_goal_first`). So on such a board R_G is at most R_G'.
- All the goal merges of a full chain happen in the last cascade. So for a board whose tiles 2^G and above are exactly the chain 2^G, ..., 2^14 (k = 15 - G blocks, n = G + 1 free cells), R_G is the exact ceiling of the last 2^G of tile sum, about 2^(G-1) moves. The bound ignores one thing: after the goal merge the new tile must still meet its twin and the cascade must run.

Why the end is tight for every player. A board with tile sum S has at least popcount(S / 2) tiles, because S is a sum of that many powers of two at least. Every game passes through tile sum 32764 or 32766, so through a board with 13 or 14 tiles at least. No way of playing avoids the last squeeze.

Measurement 122 (G = 6: 9 blocks, 7 free cells, 410,106,240 states, 11 s on 6 cores; checked against a direct recursion for five small cases, largest difference 3e-8).

- From an empty region with one random spawn: best layout of the 1465, 0.87729. Snake layout (two full rows and one block), 0.86647, place 51. Median layout 0.80277. Worst 0.50518.
- On the 3,154 boards on which a 3-ply game of f94 first holds the full chain down to 64 (from the arrival pool at 31744): mean R_6 89.24%, real wins 88.11%. 79% of the boards have R_6 near 0.906 and the largest is 0.918. The 3.4% of boards below 0.85 win as R_6 says (bound 0.41, real 0.34; bound 0.72, real 0.67).

Reading. The last 32 moves cost every player 10.8% on average over these entry boards and at least 8.2% from the best of them, and the 3-ply player is 1.1 points below the best possible play there. Search depth, tables and network changes could not move this number because nothing can. The loss that can be won back is before the last rung.

Measurement 122b (the blocks tables on the earlier crossings and as players).

- G = 7 (8 blocks, 8 free cells, 9,650,276,874 states, 316 s): best layout from an empty region, two full rows, 0.89752. On the 3,192 real entry boards of the last 64 moves: mean R_7 88.88%, real wins 87.06%.
- (G, k) = (6, 8) covers the last 32 moves before every crossing whose squeeze has 13 tiles (2,811,677,184 states, 97 s). Mean R on real entry boards against the rate at which the 3-ply network makes the goal merge: 99.83 against 98.01 (crossing 32256), 99.82 against 98.86 (32512), 99.72 against 97.66 (32640), 99.43 against 97.74 (32704).
- By the ceiling of the entry board: ceiling 0.998 or more (84 to 97% of the entries), the network fails 0.6 to 1.6%. Ceiling 0.99 to 0.998: it fails 2.3 to 8.6%. Ceiling 0.90 to 0.99: it fails 11 to 24%.
- As players the tables lose. Filter at 0.002 of the best value: -1.04 +- 0.34 with (7,8), and worse with (6,8). Mixed with the network score: +0.49 +- 0.11 at best with (7,8), -2.11 to -11.02 with (6,8) at a high weight. With a terminal value that asks the blocks to be back in place: -1.3 to -6.6. The value of the blocks game is a bound for one event. Its policy ignores the order of the chain and the board after the merge.

### Proposition 123: frames, exact tables of real play (src/tb.rs, src/bin/tb.rs, runs/tbspec.py)

A frame is given by G, a chain (k pairwise distinct tiles 2^G and above, with their real values) and a list of kept placements of the chain on the board, up to the 8 symmetries. A board is in the frame when its tiles 2^G and above are exactly the chain in a kept placement. The other n = 16 - k cells hold tiles below 2^G.

- Inside a frame the tile sum of the small tiles never goes down, and it goes up by 2 or 4 at each spawn. So the value of the game "play inside the frame, and any move that leaves it is worth its reward plus a given exit value" is computed exactly in one backward pass over that sum. The exit value is the network value of the afterstate. A move leaves the frame when it makes a tile 2^G or when it puts the chain in a placement that is not kept.
- The value is in points, like the network's, so no exchange rate between a probability and a score is needed, and the chain keeps its real values, so its order cannot be lost without the network seeing it at the exit.
- The contents of the n cells are ranked inside their layer by counting (cnt[j][r] = number of ways to fill the cells 0..j with half-sum r), so no index table is stored. The rank of a board after a spawn in cell j reuses the terms of the cells below j.
- The kept placements are the ones real play uses. In a trace of 1.6 million boards of 3,686 games from the arrival pool (3-ply f94), 7 to 34 placements per chain hold 99.9% of the boards.

Check: table against a direct recursion on full boards, 300 states, largest difference 0.094 point on values near 200,000.

Measurement 123 (arrival pool at 31744, 3,686 games, 3-ply f94 outside the frames, stored move inside, paired luck-adjusted against 74.61%).

| frames | states in all | solve time on 6 cores | 32768 rate | gain |
|---|---|---|---|---|
| five frames of level 7 (chains of 7 and 8 tiles) | 1.7 billion | 3 minutes | 77.40% | +2.79 +- 0.21 |
| eight frames of level 7 (adds the chains of 6 tiles) | 10.8 billion | 21 minutes | 78.36% | +3.75 +- 0.24 |
| the first five, exits valued only when forced or when a tile 2^G is made | 1.7 billion | 1.3 minutes | 76.88% | +2.27 +- 0.23 |

Reading. Valuing every exit with the network is worth 0.5 point over "stay inside unless forced". The rungs with eight frames: 96.91, 97.76, 96.28, 98.10, 99.12, 98.72, and 89.28 for the last step, which stays at its ceiling.

### Lemma 124: the squeeze is a law of the game (Popcount.lean `pc_add_le`, `pc_two_pow`, `pc_ones`, `tiles_ge_pc`, `squeeze_32766`, `squeeze_32764`, `tiles_at_32766`, `tiles_at_32764`, `pass_squeeze`, `squeeze_general`)

Write pc(S) for the number of ones of S in base 2.

- pc is subadditive: pc(a + b) is at most pc(a) + pc(b), because a carry never adds a one (`pc_add_le`). A tile is one bit (`pc_two_pow`). So a board with tile sum S holds at least pc(S) tiles (`tiles_ge_pc`).
- pc(32766) = 14 and pc(32764) = 13 (`squeeze_32766`, `squeeze_32764`). A board with tile sum 32766 has 2 empty cells at most, and a board with tile sum 32764 has 3 at most (`tiles_at_32766`, `tiles_at_32764`).
- The tile sum is even and grows by 2 or 4 per move. A game that goes from below 32764 to 32764 or more lands on 32764 or on 32766 (`pass_squeeze`). So every game that makes a 32768 passes through a board with 13 tiles or more, whatever the way of playing.
- The same holds below every power of two: at tile sum 2^(k+1) - 2 the board holds k tiles at least (`squeeze_general`). Inside a rung the law gives the squeeze of each carry of the tile sum: the number of tiles is at least the number of ones, and it is largest just before a long carry.

Reading with Lemma 122. The squeeze before the 32768 cannot be avoided, and the exact ceiling of the last 64 moves from the boards real play reaches is 88.9%. So about 11% of the games that get there are lost by any player. The deaths of real games sit right after each carry of the tile sum (first eighth of each rung), where the board is fullest.

### Lemma 125: a frame does not amplify the error of its exit values (Frame.lean `max_nonexp`, `spawn_nonexp`, `sum_nonexp`, `exit_nonexp`, `max_mono`, `lazy_le_eager`, `dead_nonexp`)

Let U and U' be two exit valuations of a frame with |U - U'| at most e on every exit afterstate, and V, V' the values of the frame game under each (Proposition 123).

- |V - V'| is at most e on every state of the frame. Proof by the backward pass: a dead board is worth 0 under both (`dead_nonexp`), an exit move moves by at most e (`exit_nonexp`), the mean over the spawns of values that move by at most e moves by at most e (`spawn_nonexp`, `sum_nonexp`), and so does the max over the moves (`max_nonexp`).
- With U' the true value of the exits under best play, V' is the true value of the game restricted to "stay in the kept placements or pay the true exit value". So inside a frame the table is within the largest exit error of the best restricted play, however long the frame is. A search with the same leaves has the same bound only up to its depth.
- The backup keeps the order (`max_mono`), and valuing more exits never lowers the value of a state (`lazy_le_eager`): the table that values every exit dominates the table that leaves the frame only when forced. Measured in play: +0.5 point (Measurement 123).

Measurement 125 (arrival pool, nine frames, trace of the 3,686 games with the tables). 82.5% of the boards to move are inside a frame. Of the 776 lost games, 709 die on a board inside a frame, 529 of them after 64 moves or more inside. 478 die in the frame of the last 128 moves (chain 14..8), about 300 of them after tile sum 32768. A search of 4 moves outside the frames changes nothing (+0.15 +- 0.21), and letting the search decide when the stored move leaves the frames changes nothing (+0.12 +- 0.09). The late tables of the network matter little once the frames are there: the assembled network with the better late tables gives 78.87% against 78.75%.

### Lemma 126: what the leaves of a search cost, and Measurement 126 (Leaf.lean `choice_loss`, `choice_loss_split`, `pessimism_safe`, `max_shift`, `max_under`; src/bin/resid.rs)

- A player that takes the move with the best estimate loses at most ea + eb, where ea is how much the best move is undervalued and eb how much the chosen move is overvalued (`choice_loss_split`, and 2e for a two-sided error e, `choice_loss`). The max and the mean of a search pass an undervaluation of the leaves upward without growing it (`max_under`, `max_shift`, Lemma 125).
- So a search is hurt by the leaves it undervalues on the moves it should have played. It is never led to a move worse than it thinks by leaves that are only too low (`pessimism_safe`).

Measurement 126 (4,000 boards of the 3-ply trace per band, s1 = reward + V(afterstate), s3 = 3-ply score of the same move, in points).

| network | band | on the path: mean, rms of s1 - s3 | off the path: mean, rms | 3-ply from the 16384 pool |
|---|---|---|---|---|
| f94 | 20480 to 24576 | -746, 5,269 | -47,965, 89,134 | 67.10% (68.05% on the GPU) |
| f154 | 20480 to 24576 | -800, 5,965 | -50,758, 94,471 | 67.38% on the GPU |
| j14, 180 folds | 20480 to 24576 | -1,181, 9,230 | -82,635, 235,279 | 57.17% (58.01% on the GPU) |
| f94 | 26624 to 28672 | -617, 4,761 | -39,218, 73,335 | |
| f154 | 26624 to 28672 | -578, 4,578 | -41,549, 78,544 | |
| j14, 180 folds | 26624 to 28672 | -588, 4,137 | -71,099, 227,499 | |

Reading. The value of a board is near 400,000 points. On the path of the player the direct value agrees with the search within 1.5%. One move off the path it is 40,000 to 80,000 points too low on average. The learner plays 1-ply and trains only the positions it visits, so the positions next to its path keep old weights while the values on the path rise. A 1-ply player never reads them. A search puts its leaves there, and by `choice_loss_split` it loses what the undervalued moves were worth. This is the mechanism of the regression of j14 (1-ply score up, 3-ply score down by 10 points), and a reason why deeper search saturates: the deeper the leaves, the further off the path they sit.

### Measurement 127: where the games die, and a hazard law for the squeezes (runs of 2026-11-11, from the 13,969 boards at the first 16384, f94 at 3-ply)

Carry points. Call a multiple c of 64 a carry point, and say it needs p tiles when (c - 2) / 2 has p ones (Lemma 124: the board holds p tiles at least just below c). Between 16384 and 32768 there are 8 carry points that need 13 tiles, 28 that need 12, 56 that need 11, 70 that need 10. Each death is given to the carry point with the most tiles among those passed in the last 128 of tile sum (a jam can last that long).

| tiles needed | carry points | f94 alone, share of the games | per point | with the 31 frames | per point |
|---|---|---|---|---|---|
| 13 | 8 | 16.80% | 2.10% | 11.74% | 1.47% |
| 12 | 28 | 6.54% | 0.23% | 5.83% | 0.21% |
| 11 | 56 | 1.46% | 0.026% | 1.54% | 0.027% |
| 10 | 70 | 0.68% | 0.010% | 0.73% | 0.010% |
| last squeeze and after 32768 | 1 | 7.91% | | 8.08% | |

The deaths sit after the carry point, not before it (13 tiles, f94 alone: 2.29% of the games before the point, 10.94% within 32 after it): the tile sum has passed the point and the merges have not happened.

The spawned 4. Over all the moves 10.0% of the spawns are a 4. Among the last n spawns before the last move of a lost game the share is 35.7% (n = 1), 31.2% (2), 27.1% (3), 25.5% (4), 22.2% (6), 20.1% (8), 17.6% (12), 16.2% (16), 13.6% (32). A death takes about one 4 more than usual in its last 8 spawns.

Hazard law (conjecture, exact at two points). Under best play that keeps the chain in place, a squeeze that leaves f free cells at its tightest costs about 0.9 x 0.1^(f-1): the board absorbs f - 2 unwanted 4s, and dies on one more followed by a 2 in the wrong cell.
- f = 2 (14 tiles, the last squeeze): 9%. Exact: the best entry boards of the last 32 moves have a ceiling of 0.918 to 0.906, the rigid snake 0.91 (Measurement 116).
- f = 3 (13 tiles): 0.9%. Exact: the blocks game (6, 8) with a clean goal gives 0.99066 from an empty region for the best layout, and 0.9912 on the good real entry boards.
- Composition: the blocks game (6, 9) from an empty region passes four carries with 13 tiles (tile sums 32736, 32752, 32760, 32764) and the last squeeze. The law gives 1 - 0.991^4 x 0.91 = 12.2%. The exact value is 1 - 0.87729 = 12.3%.
- f = 4 (12 tiles, law 0.09%): the blocks game (6, 7) with a clean goal (14,763,824,640 states, 603 s) gives 0.99977 from an empty region for its best layouts, a loss of 0.023%. So at 4 free cells the hazard is at most the law, and four times lower for the best layout. The layout of real play (four blocks on an edge line and three in the next) scores 0.90487 under this clean goal, which is a defect of the clean criterion for seven blocks (it asks the new tile to touch an end of the group of three), not a property of the game. f = 5: solve queued, (6, 6).

If the law holds, best play from the first 16384 loses about 0.9% at each of the 8 carries with 13 tiles, 0.09% at each of the 28 with 12, and 12.3% on the last 64 of tile sum: survival 0.991^8 x 0.9991^28 x 0.877 = 0.80. The best published player (macroxue, depth 8) reaches the 32768 in 81.6% of the games that reach the 16384. So the ceiling of the game is near 80%, and that player is at it.

Correction of 2026-11-13: this conjecture is refuted. The record program (87.67% from an empty board) loses 1.27% of its games before tile sum 32150, not 0.9% at each of eight carries, and the exact table of its author gives 0.8763 for the whole last stage from four large tiles (journal 2026-11-13 00:53). The ceiling of the game is near 87.6%, not 80%. The hazard counted here is the hazard of OUR player with frozen large tiles. Read every later use of this law (the 83% ceiling of the pool below, the estimates in the journal of 2026-11-11 and 12) as a property of that player.

Our excess over the law, with the frames: 13 tiles, 1.47% per point against 0.9% (about 5 points of the games in all). 12 tiles, 0.21% against 0.09% (about 3 points). 11 tiles and fewer, about 1.5 points. The last squeeze is at the law.

### Proposition 128: chained frames (src/bin/tb.rs `--values`, `--next`, `--vmax`; runs/tbchain.sh; runs/tbspec.py `dup`)

- The tile sum of the chain never goes down along a game, and a merge of two chain tiles keeps it and lowers their number. So the frames of a game are ordered by (tile sum of the chain, minus the number of chain tiles), and a move that makes a tile 2^G or merges two chain tiles leads to a frame later in that order or to no frame.
- Solve the frames from the last to the first. When an exit afterstate lies in a frame solved before, give it that frame's exact value (the mean over the spawns of the stored values) in place of the network's. By induction over the order the value of every frame is then the exact best expected score of the game "stay in the kept placements of the frames, pay the network value only when no frame holds the afterstate".
- A cascade state (the new tile next to its twin, not yet merged) holds two equal chain tiles. With the chain taken as a multiset it is a frame like the others, so the chain of frames is not broken at the cascades.
- By Lemma 125 the error of the network now enters only at the exits that leave every frame, and it is not amplified on the way back, however many frames it crosses.

Measurement 128 (arrival pool at 31744, 3,686 games, 3-ply f94 outside the frames, paired against the nine frames of Measurement 123, 78.76%).

| frames | 32768 rate | against the nine frames |
|---|---|---|
| eight frames of level 7, not chained | 78.35% | -0.41 +- 0.20 |
| the same chains with their seven cascade frames, chained (13.8 billion states, 30 minutes) | 78.83% | +0.06 +- 0.29 |
| one frame of level 9 for the tile sums from 32256 (140 billion states, 2.5 hours) with the nine frames | 79.76% | +0.99 +- 0.54 |
| the frame of level 9, then the chained set | 80.03% | +1.27 +- 0.54 |

Chaining is worth 0.5 point at level 7, and the level 9 frame one more point on its stretch. By the hazard law (Measurement 127) the ceiling of this pool is near 83%.

### Lemma 129: relabelling the large tiles, and why the late crossings cost more (Relabel.lean `merge_map`, `compact_map`, `slide_map`, `gd_zero`, `gd_inj`, `gd_step`, `slide_gd`; src/net.rs `gapdown`, `overdue`; runs/entrypool.py, runs/entryrun.sh, runs/entrydeaths.py, runs/entrydiff.py)

Statement. Let phi be a map on exponents with phi(0) = 0 and phi(a) > 0 for a > 0. On a line of the board, let phi be injective on the tiles of the line, and let phi(a + 1) = phi(a) + 1 for every a that sits next to an equal tile after the empty cells are dropped. Then the move of the line commutes with phi: slide(phi(line)) = phi(slide(line)).

Proof. Dropping the empty cells commutes with phi because phi keeps exactly the empty cells empty (`compact_map`). The merge reads the line from the front. Two neighbours a and b merge on the line exactly when phi(a) and phi(b) merge on the image, because phi is injective on the line. A merged pair gives a + 1 on the line and phi(a) + 1 = phi(a + 1) on the image (`merge_map`, `slide_map`). The four moves of a board are moves of its lines read in four orders, and a spawn puts the same tile in the same cell on both boards.

The gap map. Let h < 13 be an exponent that no tile of the board has, and gd_h(e) = e - 1 for h < e < 14, e otherwise. It is injective on the exponents other than h (`gd_inj`) and it steps with every merge except the merge of two 8192 (`gd_step`). So a board without a tile 2^h and its image under gd_h make the same moves, merges, rewards of small tiles and spawns until a tile 2^h is made (`slide_gd`). With h the largest missing exponent below 13 (`gapdown`), the image has no 8192: every board of the later stages is played, until its next large tile is made, as a board of the first stage (tile sums 16384 to 24575).

Consequence for the crossings. A crossing is a tile sum X at which a cascade makes a large tile (24576 the 8192, 28672 the 4096, 30720 the 2048, 31744 the 1024). Thirty-two moves before each of them the chain of real play sits in one placement in 95 to 97% of the games: `14 12 11 10 / 9 8 7 .`, `14 13 11 10 / 9 8 7 .`, `14 13 12 10 / . 7 8 9`, `14 13 12 11 / 9 8 7 .`. The three boards with the second row `9 8 7 .` are images of each other by a relabelling of the top row, so by the lemma the game up to the first 1024 is the same game on all of them.

Measurement 129 (f94 at 3-ply, the boards of the trace at X - 64 in the standard placement, 4 games per board, about 7,400 games per cell; a game stops at X + 256). Share of the games that die before X + 256:

| boards of the crossing | played with the labels of 24576 | of 28672 | of 30720 | of 31744 |
|---|---|---|---|---|
| 24576 | 0.65% | 0.60% | 2.08% | 1.67% |
| 28672 | 0.69% | 0.71% | 1.89% | 2.09% |
| 30720 | 0.75% | 1.57% | 1.76% | 2.58% |
| 31744 | 0.51% | 0.60% | 1.93% | 1.89% |

Standard errors 0.08 to 0.18. The column decides, not the row: the same board dies three times more often with the labels of a late crossing. Under 0.3% of the games die before the tile sum reaches X. With the labels of 31744 the deaths are 1.74% before a 1024 is made and 0.14% after. With the labels of 24576 they are 0.65% in all. The two games differ after a median of 6 boards.

Reading. Until the first 1024 the two labellings are the same game, so the difference is the policy alone. The policy of the first stage breaks the top row when the squeeze goes wrong (the 16384 or the last tile of the row moves down). In its own stage this costs nothing: the cascade of 24576 swallows the whole row except the 16384. The policy of the late stage keeps the row, because there the row must survive, and it dies at the squeeze instead.

Check. The first-stage policy played on the real boards of 31744 through `gapdown` (`luck --dg`): 0.52% die before the 1024 is made (1.74% for the native policy) and 1.39% after it, with a broken top row, 1.93% in all. At 30720, where the cascade swallows the last tile of the row in both labellings: 0.85% against 1.76%. On the arrival pool at 31744 the same player wins 19.3% against 74.6%: in its labels every coming cascade swallows the row, so it never repairs it.

So the cost of a squeeze is set by how much of the chain must survive it. The hazard law of Measurement 127 counts free cells only and is too optimistic for the late crossings. The lever it points to is the value of boards with a broken row in the late stages: the native policy never plays them, so the network never learned them (the off-path error of Lemma 126), and a frame values them by that network.

A sharp signal for these states (`overdue`): the tile sum has passed X and the tile is not made. 1.7% of the boards of the trace are overdue and 66% of the lost games end on one (453 of 688).

Two side results. Bands chosen by the tiles made in place of the tile sum (`G2048_CHAINBAND`, a jammed board keeps the tables of the band before X) change nothing: 2.17% against 1.89% at 31744, 0.82% against 0.65% at 24576. The retrained network with the 55 frames scores 72.55% from the first 16384 against 72.87% for f94 with the same frames, so its gain without frames (+1.22) is not added to theirs.

### Measurement 130: the cost of a kept-row crossing, the inventory of small tiles, and the gap to macroxue rung by rung (runs/tbsolver.sh, runs/layspec.py, runs/layrun.sh, runs/mxprofile.py, runs/regretpool.py, runs/regretfit.py; journal 2026-11-12 13:31 to 15:28)

Probability mode with ready patterns (`tb solve --prob W`, spec lines `ready P CELL:EXP ...`): the value of a state is the largest probability of reaching a ready board, or of making a tile 2^G next to its twin, with every move that leaves the kept placements worth 0. It is a lower bound of the best win rate, and exact for play that keeps the placements.

- Stretch before 31744 (chain 14, 13, 12, 11, 512 in `14 13 12 11 / 9 . . .`, tiles up to 256 free, 31.4 billion states): on the 1,372 real boards at 31744 - 480 the value is 0.9664 on average, median 0.9826, 95th percentile 0.9836, 5th percentile 0.905. The score-mode frame of the same states played from these boards loses 2.06% before 32000, the probability table 1.86%.
- Last 256 moves (chain 14 to 512): ready = second row `10 9 256 256` or `10 9 256 128` with a 128 under the last cell (the win is then forced in eight merging moves). One placement: 0.690 on average over the 3,474 entry boards. Six placements (98.9% of the boards of real play): 0.776 on average, median 0.806. Real play with the score-mode frames wins about 82% from these boards.

So in this layout the objective is not what limits the tables: the exact optimum of the cleanest objective is at or below what the score-mode frames already win. A crossing where the row must be kept costs about 1.7% for a typical entry and more for a cluttered one.

Inventory. On the 14.8 million boards of the trace the board holds 13.23 tiles on average and its tile sum needs 7.47 (its binary digits): 5.76 tiles in excess. The death rate within 30 moves is 0.06% at 13 tiles, 0.14% at 14, 0.36% at 15 and 0.70% at 16, and at equal need it rises with the excess. The solves from an empty region (Measurement 127, 0.93% per crossing with 13 tiles) assume no excess, which real play never has: at X - 64 the boards hold 13 to 15 tiles.

Layouts under one strict rule (six fixed tiles 14 to 512, the next 512 to be made next to the anchor, no fixed tile moved, from an empty region with one spawned tile): ours in parallel or snake order (one problem by a mirror) 0.436 on average and 0.610 for the best starts. The 3 by 2 corner block in snake order 0.428 and 0.596. The block with the anchor at its open corner 0.448 and 0.624. The rule is too strict for win rates, but it shows no large difference between layouts.

Regret of the player on dangerous boards. For 300 overdue boards from the games of the best player (3-ply, 55 frames) on the arrival pool, each legal move was followed by 300 games of the same player. The move with the best win rate on one half of the games, read on the other half, beats the chosen move by -0.03 +- 0.10 points per board. The player is locally optimal there for its own continuation, so a rollout player on top of it gains nothing.

The gap to macroxue's program by rung, from the logs in its repository (1000 games at depth 8) against f94 at 3-ply with the 55 frames. Share of the games at a rung that reach the next:

| from | to | macroxue, depth 8 | ours |
|---|---|---|---|
| 16384 | 31744 | 97.16% | 91.0% |
| 31744 | 32256 | 99.58% | 97.34% |
| 32256 | 32512 | 99.27% | 97.85% |
| 32512 | 32640 | 98.42% | 98.09% |
| 32640 | 32704 | 98.18% | 98.14% |
| 32704 | 32736 | 98.47% | 98.67% |
| 32736 | the tile | 89.25% | 88.63% |

From 32512 on the two players are level, so the last squeeze is the same law for both (Lemma 124). The gap is the middle game (5.8 points) and the two rungs after 31744 (3.3 points). Their middle game improves with depth from 23.2% lost at depth 3 to 2.8% at depth 8, and their rungs after 31744 do not (they are played by a table with five or six fixed cells in a 2 by 2 block plus pairs, and tiles up to 256 or 512 free).

### Lemma 131: a board with an empty cell can move, and the deaths are sudden (Surv.lean `mixed_line`, `not_zeroTail`, `zeroTail_packed`, `move_changes`, `zero_before_tile`; src/surv.rs, src/bin/survprobe.rs)

Statement. A board with at least one tile and at least one empty cell has a legal move.

Proof. Take an empty cell (i0, j0) and a tile (i1, j1), and look at the cell (i0, j1). If it holds a tile, row i0 holds an empty cell and a tile. If it is empty, column j1 holds an empty cell and a tile (`mixed_line`). A line with a zero and a tile has a zero before a tile, read from one end or from the other (`zero_before_tile`). A move toward that end leaves the line as tiles then zeros, whatever merges, and such a line has only zeros after its first zero (`zeroTail_packed`). The line before the move has a tile after a zero, so the move changes it (`move_changes`). All five statements are checked by Lean (exit code 0).

Corollary. After a move the board has e empty cells (e at least 1). The spawn leaves e - 1. If e - 1 is at least 1 a move exists, and a move never lowers the number of empty cells of the afterstate below e - 1. So an afterstate with e empty cells allows e - 1 more moves for sure. The survival search S_n(a), the largest probability of making n more moves after the afterstate a over all ways of playing, is 1 when n + 1 is at most e. Only the lines that keep the board full have to be walked. The mean cost per call on boards before a death is 201 nodes for n = 4, 5,403 for n = 6 and 112,359 for n = 8.

Measurement 131 (80 games of the 3-ply network that die between the first 16384 and 31744; the risk is 1 - S_n, safest move and played move).

| moves before the death | risk of the safest move within 8 moves | risk of the played move | played move riskier by more than 0.1% |
|---|---|---|---|
| 1 | 24.0% | 29.2% | 28.8% of the boards |
| 2 | 12.0% | 14.0% | 28.8% |
| 4 | 4.7% | 5.4% | 23.8% |
| 8 | 1.0% | 1.1% | 5.0% |
| 16 | 0.20% | 0.38% | 5.0% |
| 32 | 0.01% | 0.01% | 0% |

Control, 200 to 400 moves before the death: 0.001% on average, and 0.2% of the boards above 0.1%.

So a death is the tail of a run of bad spawns from a board that looked safe eight moves earlier. A check of the last moves can remove a part of the gap between 29.2% and 24.0% at the last move and nothing more. The risk has to be removed tens of moves earlier, by the layout of the small tiles, which is what an exact table does.

### Proposition 132: frames with ceilings, the exact value of a family, and the price of a frozen row (src/tb.rs `cap`, `norm_rel`, `state_value`; src/bin/tb.rs `goal_value`, G2048_VMIN, G2048_VREF, G2048_TBVERIFY; Relabel.lean `slide_small`; runs/chaincover.py, runs/stretchdeaths.py, src/bin/framecover.rs; journal 2026-11-12 19:11 to 20:46)

Definition. A frame with ceilings is given by G, fixed cells with their tiles (all 2^G and above, pairwise distinct) and a ceiling m(c) below G for each other cell c. A board is in the frame when its tiles 2^G and above are exactly the fixed ones on their cells and each other cell holds at most 2^m(c). It has prod (m(c) + 1) contents.

- Proposition 123 holds as it is: inside the frame the tile sum of the free cells never goes down and rises by 2 or 4 at each spawn, so one backward pass over that sum solves the frame. The contents of a layer are ranked by counting with a bound per cell (cnt[j+1][r] = sum over e up to the ceiling of cell j of cnt[j][r - val(e)]).
- Lemma 125 gives the frame the error of its exit values, and a frame that contains another has fewer exits. So a larger frame needs the network to be right on fewer boards.
- Check: a capped frame of 12,960,000 contents against the direct recursion on full boards, 300 states, largest difference 0.000. An older frame with 43 placements on the new code: 0.094 point, as before.

The value of a family. In probability mode (a goal merge worth 1 when the new tile touches its twin, W = 0.9 elsewhere, any other exit 0, a dead board 0) the value of a board is the largest probability of the goal over all the policies that never leave the frame. It is exact for that family of policies. With one frame from 31744 to the last cascade the goal is the second 2048 next to the first, and the value is the chance of the 32768 itself.

Measurement 132a (frozen top row).

| frame | contents | exact value | played |
|---|---|---|---|
| top row 14 13 12 11, ceilings 1024 / 128 / 16 by row | 3.75e10 | 0.7002 from the empty region; on the 3,645 arrival boards at 31744 that lie in it: mean 0.691, median 0.711 | 73.34% +- 0.50 on the arrival pool, against 80.13% for the 55 frames |
| top row 14 13 12 10, ceilings 512 / 128 / 16 | 2.56e10 | 0.9845 from the empty region; 0.978 on average 32 moves before the 30720 crossing (median 0.9825) | not played: the 55 frames lose 1.5 to 1.6% there |

So the exact value predicts the played rate (0.69 against 73.3%, the boards below 0.1 and outside the frame being left to the older frames), and a frozen top row is worth 7 to 10 points less than real play in the late game. At a middle crossing it is level with real play.

Why the frozen row fails late. In the trace of the 55-frame player, 83.1% of the games leave that frame at least once before their last 12 boards, for 21 boards in the median, and in 3,057 cases of 3,061 the first reason is the top row. 76% of the episodes start as `14 13 12 . / 10 9 . 11`: the level 9 frame with 40 placements plays down on the last column during the final squeeze, when left, right and up were legal. The 2048 lands at the end of the second row, a spawned tile takes the corner for good, and the last cascade runs in the second row: `10 9 9 11`, `10 10 11`, `11 11`, then the 4096 goes under the 4096. The move gives up one cell and the order of the row to merge a pair of the last column, and the cascade does not need the 2048 in the corner.

Lemma 132 (relabelling a frame that fixes only large tiles, Relabel.lean `slide_small`). Let phi keep every exponent below m and send the exponents m and above to exponents m and above, injectively. On a line where every pair of equal neighbours is below m - 1, a move commutes with phi. Proof: `slide_map` (Lemma 129) with injectivity by cases and the step condition phi(a + 1) = a + 1 = phi(a) + 1 for a + 1 < m. Checked by Lean (exit code 0).

Consequence. A frame whose fixed tiles are all above its free tiles plays the same game on any board with distinct tiles in the same order on its fixed cells and every other tile below the smallest of them, until a free tile reaches that smallest tile. `luck --tbrel` reads the stored move on the relabelled board and plays it on the real one (`Tb::norm_rel`). Test: 52 games from boards with 13 12 11 or 13 11 9 on the fixed cells against the same games with 14 13 12, a small frame: the same free cells for 40 moves in the median, the length of the stay in the frame.

Coverage on the games of the 3-ply network from an empty board (three largest tiles distinct on the first three cells of an edge row, the rest smaller and under the ceilings of the frame L3 below): 75.5% of all boards, 99.5% in each of the last 2048 before the 16384, the 24576 and the 28672, 99% from 28672 on, 30.5% between 16384 and 22528.

### Proposition 133 (split index)

Setting: a frame with free cells in a fixed order, each with a ceiling, cut into a first group ("big" code B) and a second group ("small" code s), states layered by the half-sum h of the free tiles. Order the states of a layer by (half-sum of B, index of B among the big codes of that half-sum, index of s among the small codes of half-sum h minus that of B). Then

  rank(B, s) = pre_h[class of B] + idx(B) * cnt(h - hB(B)) + r(s),

where pre_h[c] is the number of states of the layer in the classes before c, cnt(r) the number of small codes of half-sum r, and r(s) the index of s in its class. The map is a bijection from the states of the layer onto 0 .. size - 1, because the classes of B partition the layer and inside a class the states are the product of the big codes of the class and the small codes of one half-sum. A spawn in a small cell changes s only: its rank costs one read of r. Code: `src/sx.rs`, checked against a direct recursion (`tb2 check`).

### Proposition 134 (two passes, and the layout as the inner index)

For a layer of half-sum h let A(a) be the value of a board a of the layer seen as an afterstate, A(a) = (1/e) * sum over the e empty free cells c of 0.9 V(a + 2 at c) + 0.1 V(a + 4 at c), and V(s) = max over the legal moves of A(move(s)), with the goal and the exits valued by their rule. A move keeps the half-sum, so A and V of layer h need V of the layers h + 1 and h + 2 only, and computing A for every board first costs e reads per board where the one-pass form costs e reads per board and move. In the blocks game a state is (content, layout): the content is the string of the free tiles in reading order, the layout the set of block cells. A spawn changes the content and not the layout, and the content after a spawn at the j-th free place does not depend on the layout. So with values stored as rows indexed by the content and columns by the layout,

  A[content] = (1/e) * sum over the empty places j of 0.9 * V1[content + 2 at j] + 0.1 * V2[content + 4 at j]

is a sum of whole rows. Code: `src/bin/blk.rs` (pass A is 5% of the time), `src/bin/tb2.rs`. Measured: the same values as `minifree` and `relax`, 8 times the speed per thread.

### Proposition 135 (envelopes)

Let G be the game (finite, acyclic, value V = largest probability of the goal) and E a set of states. Let V_E be the value of the game in which a state outside E has no move and is not a goal. Then, with pi any policy and L_E(pi, s) the probability that play under pi from s meets a state outside E before the game ends:

1. V_E(s) <= V(s) for every s.
2. E inside E' gives V_E <= V_E'.
3. V_pi(s) <= V_E(s) + L_E(pi, s). With pi optimal: V(s) - V_E(s) <= L_E(pi*, s).
4. A player that plays, on states of E, a move that attains V_E, and anything outside E, wins at least V_E(s).

Proof: `Envelope.lean` (theorems `VE_le_V`, `VE_mono`, `Vpi_le_VE_add_L`, `VE_le_Vpi`, with the versions for tables rounded down and up), on top of `Cert.lean`. So the number a solve inside an envelope prints is a proved lower bound of the optimum, the real player reaches it, and its distance to the optimum is at most the probability that optimal play leaves the envelope.

Measurement (exact model `minifree 3 7 4`, 2.85e9 states, `src/bin/minimass.rs`): with E = the states that the optimal policy visits with probability above t, t = 1e-8 gives 0.113% of the states, L = 0.0043 and a loss V - V_E of 0.0016; t = 1e-9 gives 0.32%, 0.0013 and 0.0004. The loss is about a third of the bound of item 3, because the solve inside E avoids the exits. With a guide in place of the optimal policy (exact values plus noise), mass split among the moves within delta of the guide's best: noise 0.01 needs 1.35% of the states for a loss of 0.0001, noise 0.03 needs 2.2% for 0.0009. With no guide, growing E from the frozen player and exploring the frontier optimistically reaches a loss of 0.0005 at 2.4%. On real boards (`src/bin/envfwd.rs`, `src/bin/envsolve.rs`, journal 2026-11-13): 16 boards entering the last 256 moves, E = the 1.08e8 boards the 1-ply player reaches with probability above 1e-9: the guide wins 0.735 inside E, V_E = 0.792.

### Proposition 136: what a change of play on a set of states is worth (Splice.lean `gain_step`, `improve_on`, `worsen_on`, `table_join`, `table_join_gain`, `transfer`, `transfer_nonneg`, `agree_closed`, `stack_later`, `stack_base`)

Setting: the finite acyclic game of `Cert.lean`. A base player pi (the network) and a changed player sigma that plays like pi outside a set E (an envelope, a frame, a table). Every value below is a real win probability of a player (`Vpi`), never an estimate of the network.

1. The exact gain (`gain_step`). At a state where sigma plays the move m, the gain of sigma over pi is the advantage of m plus the mean gain over the outcomes of m. The advantage is the mean of pi's real win rate over the outcomes of m, minus pi's real win rate at the state. Unrolled, the gain from a board is the expected sum of the advantages that sigma's play meets.

2. Sign of the gain (`improve_on`, `worsen_on`). If on E every move of sigma has an advantage of at least 0, sigma wins at least as often as pi from every board. If on E every move of sigma has an advantage of at most 0, sigma wins at most as often as pi from every board. So a table gains exactly when its moves beat the continuation of the real player. A table that is optimal against the network's value estimates at its exits can still lose, because the advantage is judged with the real rates.

3. A table joined to the player (`table_join`, `table_join_gain`). Let T be a table on E with a move at each state that is consistent with exit values b. Suppose b overstates the real win rate of pi at the exits by at most eps, and at every entry into E the real win rate of pi is at most T minus eps. Then the joined player wins at least T minus eps on E and at least what pi wins outside E. The gain at an entry is at least T minus eps minus pi's real rate there. This is the rule measured this week, with the price of an optimistic boundary made explicit: the printed entry value must beat the real rate of the joined player by more than the boundary's overstatement. It is also the bound for a record-style partial tablebase, with pi the fallback and eps its estimate error at the exits.

4. Transfer from a pool (`transfer`, `transfer_nonneg`). If sigma plays like pi outside E and the gain on E is between lo and hi, the gain at any board is between lo times A and hi times A, where A is the probability that pi's play from that board reaches E. So a gain measured on a pool of entry boards transfers to the empty board scaled by the arrival probability, and never grows. The theorem needs sigma equal to pi before E. A change that also acts before the pool (the hybrid network uses the x14 tables up to 31744, which play long before the 16384 pool) is outside the theorem, and its pool gain says nothing about the empty board. This is consistent with stack1b: +0.31 from the 16384 pool, -0.01 from an empty board.

5. Stacking (`agree_closed`, `stack_later`, `stack_base`). Two players that agree on a set closed under every legal move have the same values there. So if a later stage F (for example the boards with a tile sum above a threshold, which play cannot leave) holds all of a change E2, and an earlier change E1 does not meet F, then the advantage of E2 judged against the base is also its advantage on top of E1, and the stack wins at least as often as E1 alone. In the other direction the theorem gives nothing: the earlier change was judged against the base's late values, and a later change alters those values. With both changes judged against the base on disjoint sets, the stack wins at least as often as the base. Neither theorem gives the sum or the max of the gains in general.

Decisions. Test a new table by its entry value against the real win rate of the current player, minus the overstatement of the network at the exits. Measure early changes again on top of the late ones, and late changes may be stacked on early ones without retest of their sign. Do not carry a pool gain to the empty board when the change acts before the pool.

### Lemma 137: the luck-adjusted estimate is unbiased over whole games (LuckGame.lean `adj_eq_ev`, `luckrs_fair`, `luckrs_fair_abs`, `adjusted_unbiased`, `paired_unbiased`; src/bin/luck.rs, runs/luckfit.py; 2026-11-21)

What it certifies. Lemma 117 gives the luck of one spawn mean zero and the identity along one path. The headline (76.22% luck-adjusted) needs the statement over the whole random game. LuckGame.lean proves it on any finite game tree. A leaf is the end of the game (death, the 32768, or the arrival board of a dump) with its outcome. A spawn node lists its outcomes with their probabilities. The player's moves are folded into the tree, so the player can be anything: network, tables, frames, a search with pruning. Every number at a node can depend on the whole path before it.

- `adj_eq_ev`. If the luck terms have mean zero at every spawn node, the mean of Z minus the sum of the luck terms met along the path equals the mean of Z. The game length is random and that is allowed.
- `luckrs_fair`, `luckrs_fair_abs`. The term of luck.rs and luckfit.py, b1 (u - ubar) + b2 (w - wbar) + c (u / ubar - 1), has mean zero at a node when the probabilities sum to 1, ubar and wbar are the means of the same numbers u and w, and b1, b2, c are fixed before the spawn. Here u is the search value, w the value of the second network (--luck2), and c the weight of the relative luck, which needs ubar different from 0. luck.rs adds that term only when ubar > 1.
- `adjusted_unbiased`, `paired_unbiased`. Together: the adjusted rate of one player, and the paired difference of two players, are unbiased.

Axioms: propext, Classical.choice, Quot.sound (the standard three). Values are exact rationals (core `Rat`, `grind`).

Three conditions stay outside the proof and were checked in the code.
1. ubar must be the mean of the same numbers u that the luck uses. luck.rs does this in its explicit branch (every spawn is valued before the draw, line 716 on). That branch is on whenever --cprob is above 0 or any table, frame or envelope is loaded, so every headline run uses it. Without pruning and tables, ubar is the search value of x, and its equality with the mean of the next values is a property of the search code, not of this proof.
2. The weights must not depend on the game they adjust. Cross-fitting does this for the regression. But luckfit.py divides each column by its standard deviation over all games, the adjusted game included (`X = X / X.std(0)`, in `adj` and in the --pair branch). That leaves a bias of order 1/n times the skew of the lucks: negligible at n = 8,500, but not zero. Computing the scale on the training folds only removes it.
3. Rounding: f32 values and f64 sums.

### Lemma 138: the cut of the survival search is exact on the real board (Survive.lean `survive_cut`, `surv_bounds`, `best_one`, `mv_c0`, `has_move`, `c0_set`; src/survive.rs, src/surv.rs; 2026-11-21)

What it certifies. `survival(a, n)` in src/survive.rs and `Surv::after` in src/surv.rs return 1 at once when n < (empty cells of the afterstate a), and stop the loop over the moves at the first move of value 1. Lemma 116 (the 87.96% ceiling of the overtime), Measurement 131 and THEORY 11.19 point 8 rest on this code.

Model: a board is its 16 cells, row by row. A move reads each line from the side it moves toward, applies `slide` of Move.lean and writes the line back. A move is legal when it changes the board. A spawn puts a 2 (9/10) or a 4 (1/10) on an empty cell chosen uniformly. surv 0 a = 1, and surv (n + 1) a is the mean over the spawns of the best legal move value (0 when no move is legal), and 0 when a has no empty cell. That is the recursion of survive.rs.

- `mv_c0`: no move lowers the number of empty cells.
- `has_move`: a board with an empty cell and a tile has a legal move. This is Lemma 131 on the full board: if no row and no column holds both an empty cell and a tile, all 16 cells are alike.
- `c0_set`: a spawn takes exactly one empty cell.
- `survive_cut`: surv n a = 1 whenever n < (empty cells of a).
- `surv_bounds`, `best_one`: every value is in [0, 1], so the best value is 1 as soon as one legal move reaches 1. The early stop changes no number.

Axioms: propext, Classical.choice, Quot.sound. survive.rs stores exponents in place of values, and that changes no emptiness, no equality of tiles and so no legality. One float check: in f32, the mean of all-one children (sum of 0.9 and 0.1 per empty cell, divided by the count) is exactly 1.0 for every count from 1 to 16, so the cut and the full recursion give the same bits.

A defect found while reading the code (not covered by the proof). The memo of survive.rs uses the slot level min(n, 15) and checks only the board, not n, on a hit. For n of 16 or more, a call reads a value stored by a call with n = 15 on the same board. Since survival falls with n, the answer can then be too high. Every run so far used --survive 4, so no published number is touched.

### Lemma 139: a corner taken by a small tile is frozen under the two corner moves (Corner.lean `front_eq`, `second_ge`, `front_ge`, `left_keeps`, `up_keeps`, `spawn_keeps`, `corner_frozen`, `corner_never_back`; THEORY 11.20; 2026-11-21)

What it certifies. THEORY 11.20 and the networks agent at 12:10 say: when a move slides the 16384 out of its corner and a spawn lands in the corner, the 16384 cannot come back, and the step-out costs about 58 points of survival over the next 400 of tile sum. On the real board (the model of Lemma 138), with the corner at cell 0, its neighbour on the edge row at cell 1 and on the edge column at cell 4:

- If the corner holds a tile s and both neighbours hold larger tiles, a move left or up keeps s in the corner and keeps both neighbours larger than s (`left_keeps`, `up_keeps`). The reason is on one line: the front tile of a line stays at the front, and it merges only with an equal second tile.
- A spawn goes to an empty cell and leaves the three cells alone (`spawn_keeps`).
- So along any sequence of left moves, up moves and spawns, in any order, the corner holds s for ever (`corner_frozen`), and never holds the 16384 again (`corner_never_back`).

Axioms: propext, Quot.sound.

Reading. After a step-out of the 16384 to cell 4 (or cell 1) with the 8192 still beside the corner, one spawn in the corner (probability 1/e, e the empty cells after the move) freezes that spawned 2 or 4 in the corner for the rest of the game under the two moves of the formation. The tile never grows, so the corner cell is lost, and the formation plays on 15 cells with its largest tile off the corner. Only a move right or down can free it, and those are the moves the tables refuse. The proof covers left and up only. A right move with a full edge row leaves that row in place but can shift the second row, so it can thaw the corner. That is why the theorem is stated for the two moves alone.

### Lemma 140: the cache key of the pruned search is exact (Prune.lean `Vc`, `key_cut`, `key1`, `key2`, `key3`; src/search.rs `fchance`, `pkey`; 2026-11-21)

What it certifies. With --cprob c (0.05 in the headline player) a chance node whose path probability is under c is searched one more ply only. A node's value then depends on its path probability, so the transposition table of the fast path keys it by its depth after its own cut and: nothing more at depth 1 and 2, two bits at depth 3 (does a child after a 2, and a child after a 4, fall under the cut), the probability itself at depth 4 to 7, no storage from depth 8. Prune.lean writes the recursion of `fchance` with every ingredient abstract (any boards, spawns, weights, rule for a child's probability, depth-1 value, best over the moves) and proves:

- `key_cut`: a node under the cut has the value of a node of depth 1 of the same board, so its key is 1.
- `key1`, `key2`: at depth 1, and at depth 2 after its own cut, the value does not depend on the path probability. The children of a depth-2 node have depth 1, and a depth-1 node is never cut.
- `key3`: at depth 3 after its own cut, two path probabilities with the same two cut bits give the same value.

Axioms: propext, Classical.choice, Quot.sound. The depth 4 to 7 rule is exact by definition. So a table hit always returns the value of the same pruned search, and the fast path computes the pruned expectimax it defines. Two points were checked in the code and are not part of the proof. `pkey` computes each bit with the same f32 expression as the child's own cut test (prob * 0.9f32 / ne, compared with cprob). The table is cleared when the freeze mask changes (search.rs line 125), so the freeze needs no key bit.

### Lemma 141: the moves commute with the eight symmetries of the board (Symm.lean `refl_left` to `tr_down`, `refl_refl`, `tr_tr`, `refl_c0`, `tr_c0`, `refl_set`, `tr_set`, `refl_legal`, `tr_legal`; 2026-11-21)

What it certifies. The networks sum their tuples over the eight images of a board, and the frames and masked tables turn a board so that its largest tile sits in one corner before the lookup. That is sound only if each symmetry maps the game onto itself. On the board of Lemma 138, with refl the mirror left to right and tr the transpose (together they generate the eight symmetries):

- refl swaps left and right and keeps up and down. tr swaps left with up and right with down. Each identity is an equality of boards for every board (`refl_left` and the seven others).
- Both are their own inverse, keep the number of empty cells, and carry a spawn on cell j to a spawn of the same tile on the image cell (`refl_set`, `tr_set`).
- So a move is legal on b exactly when the image move is legal on the image of b (`refl_legal`, `tr_legal`).

Axioms: propext, Quot.sound. Not proved here: that the reward is the same (it is the same lines that slide, but the model does not output the reward), and the step to "every value defined by the game recursion is symmetric".

### Lemma 142: after a down move, a tile above the 16384 in the corner column blocks its return for good under left, up and down (Stepout.lean `blocked_game`, `never_back`, `right_col`, `next_back`; journal 2026-11-21, networks agent 12:10 and 13:42; 2026-11-21)

Setting. The board of Lemma 138, turned so that the 16384 (value B) belongs in cell 0, with the corner column made of cells 0, 4, 8 and 12. Every statement assumes a tile sum below 2B (32768 for B = 16384), so the board holds one tile of value B. Near the 32768 merge the tile sum is about 32,350, so this holds on the boards of the journal finding (search plays down, the 16384 leaves its corner, 30.5% wins against 84% with the table move).

- `blocked_game`. Call a board blocked when the 16384 is at row j of the corner column and a tile sits in a row above it in that column. A blocked board stays blocked along any game of left, up and down moves and spawns of any length, in any order, as long as the final tile sum is below 2B. `never_back`: in such a game the 16384 never reaches cell 0.
- `right_col`. A right move never brings a tile into the corner column: each of its four cells keeps its tile or becomes empty. So a right move never puts the 16384 in the corner either.
- `next_back`. With the 16384 at row j of the corner column (j at least 1), the 16384 is in the corner after the next move d exactly when d is up and every cell above it in the corner column is empty.

What it certifies. A down move that takes the 16384 out of its corner can be undone at once only by up, and only if the spawn after the down move missed the cells of the corner column above the 16384. With m such cells among e empty cells, the spawn misses them with probability 1 - m/e (the spawn rule, not a theorem here). After one spawn lands there, no sequence of left, up and down moves brings the 16384 back. The return then needs a right move that empties every blocking cell, and a right move shifts the rows above the 16384, the chain row included. This is the exact mechanism behind the loss on the 187 boards of the journal: the cost of the down move is a spawn lottery followed by a forced right move, and a leaf evaluation that does not see the blocked state cannot price it.

Axioms: propext, Classical.choice, Quot.sound. Not proved here: what the forced right move costs, and the count of the m cells on the journal boards (the trace scan of the networks agent can measure m and e).

### Lemma 143: the survival value is the same on the 8 images of a board (SurvSym.lean `surv_refl`, `surv_tr`, `surv_sym`; 2026-11-21)

Statement. For every board a of 16 cells and every n, `surv n (refl a) = surv n a` and `surv n (tr a) = surv n a`, with `surv` the exact survival value of Lemma 138 (the value survive.rs computes). The mirror and the transpose generate the 8 symmetries of the square, so the value is the same on all 8 images. The generic step `surv_sym` takes any board map that commutes with the moves (up to a permutation of the directions), with the spawns and with the cell reads, and whose cell map permutes the 16 cells.

What it certifies. A memo or a table of survival values may be keyed by one canonical image of each board, which stores up to 8 times fewer boards, and a search may merge the 8 images of a node. survive.rs does not do this today (no canonical key in src/survive.rs or src/surv.rs), so this is a licence for a memory cut, not a check of present code.

Axioms: propext, Classical.choice, Quot.sound.

### Lemma 144: what a right move does to a full row with no pairs (Stepout.lean `right_keeps_free`, `left_keeps_free`, `right_west_iff`, `right_keeps_B`, `right_pushes_B`, `right_clears`; 2026-11-21)

Setting. The board and the tile-sum condition of Lemma 142. Call a row free when it has no empty cell and no two equal neighbours. An example is the chain row [2, 8192, 4096, 2048] after a 2 spawns in the corner that the down move emptied.

- `right_keeps_free` and `left_keeps_free`. Left and right leave a free row exactly as it is, cell by cell. A spawn cannot enter a full row either. So a free chain row changes only through an up or a down move.
- `right_west_iff`. After a right move, the west cell of row k is occupied exactly when row k was free. The west cell of a row that has a gap or a pair always empties.
- `right_keeps_B` and `right_pushes_B`. Say the 16384 is at row j of the corner column. The right move keeps it there exactly when row j is free. Otherwise the right move pushes it out of the corner column, and no cell of that column holds it.
- `right_clears`. After a right move, the 16384 is still in the corner column with every cell above it empty exactly when row j is free and no row above row j is free.

What it certifies. Suppose the down move took the 16384 out of the corner and a spawn then landed above it. A right move unblocks the column only when every row above the 16384 has a gap or a pair and the 16384's own row is free. A spawn that completes a free chain row in the corner, such as a 2 before 8192, 4096 and 2048, can never be cleared by a right move. Left and right do not change that row, and up and down keep the block by Lemma 142. Only an up or a down move that changes the chain row through columns 1 to 3 can free the corner. When the 16384's row is not free, the right move takes the 16384 out of the corner column. A return then needs a left move as well.

Axioms: propext, Classical.choice, Quot.sound (Stepout.lean audited).

### Lemma 145: the exits of an occupied corner (Stepout.lean `corner_exit`; 2026-11-21)

Statement. Take any board of 16 cells whose cell 0 holds a tile. A move empties cell 0 exactly when the move is right and the top row is not free, or the move is down and the corner column is not free (free as in Lemma 144). Left and up never empty cell 0. No condition on the tile sum.

What it certifies. Suppose the down move took the 16384 out of the corner and a spawn then filled the corner. From then on, the corner tile leaves only by one of these two exits. With a free chain row, the down exit is the only one, and it needs a gap or a pair in the corner column. An empty corner then starts the spawn lottery of Lemma 142 again. The networks agent measured at 14:04 that the 187 boards do not follow the lottery: 130 boards with m = e still win 22.3%. So those wins come from games that never bring the 16384 back. Lemmas 142 to 145 show exactly what the corner can and cannot do. They do not price the loss, and the coordinator puts a cap of about 0.5 points on this line.

Axioms: propext, Classical.choice, Quot.sound (61 theorems of Stepout.lean audited).

### Lemma 146: the st11j lookup through rel3 plays the real game up to the move that makes the 2048 (Rel3.lean `mv_rel`, `legal_rel`, `play_rel`, `park_sw`, `park_cy`, `rel3_141311`, `rel3_141211`; src/blku.rs `rel3`, src/bin/luck.rs line 549, runs/player.conf UMASKREL; 2026-11-21)

The code. luck reads st11j on b3 = rel3(b) and plays the advised direction on the real board b. rel3 writes the three parked tiles of 2048 and more, all different, as 16384, 8192 and 4096. With UMASKRELTOP=14 the board holds a 16384, and rel3 returns None on 16384 8192 4096. So the parked sets in play are {16384, 8192, 2048} and {16384, 4096, 2048}, and every relabelled board has a parked 2048 that the table reads as a 4096.

The model. A board maps the cells 0 to 15 to exponents (the nibbles of the u64), and a move slides each line with Relabel.lean's `slide` and pads with empty cells. A spot check by #eval on one board gives the expected left, right and down results.

Statement. Take phi that keeps every exponent up to 10 and sends the exponents 11 and more to 11 and more, one to one (`Park`). Call a move d calm on b when no line of d, read after dropping its empty cells, holds two equal neighbours of exponent 10 or more.
- `mv_rel`: phi commutes with every calm move, as an equality of boards.
- `legal_rel`: a calm move is legal on b exactly when it is legal on phi(b).
- `play_rel`: along any game of moves and spawns of 2 or 4 in which every move is calm on its board, the game on phi(b) is phi of the game on b, board for board.
- `park_sw`, `park_cy`, `rel3_141311`, `rel3_141211`: on the two parked sets in play, rel3 is such a phi on the board. One is a swap of exponents 11 and 12, the other a cycle 11 to 12 to 13 to 11.

What it certifies. On a rel3 board the parked tiles are all different, so the only move that is not calm is one that merges two 1024 tiles, and that move makes a 2048. The meta.txt of st11j gives target exponent 11, and Uni::value (src/blku.rs line 98) stops the table's game when a 2048 appears. So the first move that is not calm is also the last move of the table's game. Every move before it is certified: the advised move, its legality and every board on the way are the real ones under the relabelling. On the last move, both games make the 2048 by the same merge. The last move (`split_cells`, `split_2048`, added 2026-11-21). Take any move with no two equal neighbours above 1024 in its lines, so two 1024s may merge. Then every cell of the table's board is either the relabelled real cell, or both boards hold a 2048 made by this move. So a cell where the table sees its target 2048, where the home condition reads it, holds a 2048 on the real board, or holds the tile that phi writes as 11. That tile is 12 for `sw` and 13 for `cy`. Closed (`merge_mem`, `mv_absent`, `split_sw`, `split_cy`). Every value after a slide is a value of the line or a + 1 for a pair a of the line. So a tile absent from the board and above every merge of the move stays absent. On the two parked sets in play this gives: on the move that makes the 2048, a cell where the table sees a 2048 holds a 2048 on the real board, and a real 2048 shows in the table as a 2048 or as the relabelled parked 2048 (a 4096). So the st11j lookup is exact through the whole table game, its last move included. The table's home condition reads the real 2048 on the real cell. The only difference left is the objective after the table's game: the real 2048 can merge with the parked 2048 (THEORY 9.34). In the real game that 2048 can then merge with the parked 2048, but the table scores it against a 4096. This is the one place where the objective differs (THEORY 9.34).

The split move for a trace count. Count a move when all of these hold. luck takes the st11j branch at line 549: no earlier advice, the tile sum is 16384 or more, a tile of 16384 or more is on the board, rel3(b) is Some, and the table advises. In addition, along the axis of the advised direction (rows for left and right, columns for up and down), some line of b has two nibbles equal to 10 that are neighbours once the zero nibbles are dropped. Those moves are exactly the table's final moves. Of interest: how often another legal move would have made the 2048 next to the parked 2048 instead of at the table's home.

Axioms: propext, Classical.choice, Quot.sound (29 theorems of Rel3.lean audited).

### Lemma 147: the block form of a masked-table layer reads the same mask as the sparse form (BlockZ.lean `old_read_eq`, `new_read_eq`, `conv_nibbles`, `frame_read`, `key`, `countR_nzc`, `bsum_eq`, `nibAt_eq`, `chunk_offsets`; src/blkl.rs `write_sparse_z`, `ZLayer::read`; src/repr_zread.rs `BlockZ::read`; src/bin/repr_zconv.rs; data agent's change of 2026-11-21)

Model. A layer is a list mk of masks below 16, one per state, 0 for no advice. The bit of state t is set when mk[t] is not 0, and it is 0 past the end. A bitmap byte is its 8 bits, low bit first. count_ones is the number of set bits. `x & ((1 << m) - 1)` keeps the m low bits. Nibbles are packed two per byte, low first (`a | b << 4` is a + 16 b for a, b < 16), and `(x >> 4 * (k & 1)) & 15` is (x / 16^(k mod 2)) mod 16. The zstd round trip is not modelled. The converter asserts it for every frame.

Statement. For every layer and every state index i:
1. The old read returns mk[i] (`old_read_eq`). The old read is: the bit of i, then k = cnt[i / 4096] + the popcount of the bitmap bytes from byte 512 (i / 4096) to byte i / 8 + the popcount of the low i mod 8 bits of byte i / 8, then nibble k of the global nibble stream. cnt[q] is the number of nonzero masks before state 4096 q, as `write_sparse_z` writes it.
2. The new read returns mk[i] (`new_read_eq`). The new read is: q = i / 4096 and r = i mod 4096, the bit r of block q, then `before` = the popcount of the block's bytes before byte r / 8 + the low r mod 8 bits of byte r / 8, then nibble `before` of the block's own nibbles.
3. The nibbles of block q that the converter copies from the global stream, from position cnt[q] for popcount(block) nibbles, are exactly the nonzero masks of block q in order (`conv_nibbles`). The running sum k of the converter equals cnt[q] (`bsum_eq` with `countR_nzc`).
4. In the frame B_q ++ P_q, the byte at bl_q + p is P_q[p] (`frame_read`).
5. A 512-byte block never crosses a 16 KB chunk, so the chunk-local popcount of `ZLayer::read` (from (512 q) mod 16384 to (i / 8) mod 16384) is the global one (`chunk_offsets`).

Both reads give 0 past the end: the bit is 0 there. This covers `inb >= n` in the old read and `q >= nblk`, `r / 8 >= bl` and the absent frame (a == b) in the new read. An absent frame has an all-zero bitmap. The key step is `key`: the rank of a set state among the set states picks its own mask, so the global rank and the block rank both land on mk[i].

What it certifies. Replacing L{h}.zb, .zn, .cnt, .zi by L{h}.zk, .zo changes no advice of any state of any layer, given that every zstd frame decodes to its block, which repr_zconv asserts frame by frame. The dictionary changes only the compressed bytes. Not covered: the I/O code (offsets read from L{h}.zo, the header parse) and the zstd library itself. The converter's 20,000-state check per layer is the test of those parts.

Axioms: propext, Quot.sound (19 theorems of BlockZ.lean audited).

### Lemma 148: the trace codec reads back every raw trace word for word (Trace.lean `spawn_ok`, `code_dec`, `roundtrip`, `roundtrip_rust`; src/repr_trace.rs `encode`, `decode`, `spawn_of`; data agent's change of 2026-11-21)

Model. A word is a `BitVec 64`. The move is any function mv from a word and a direction to a word. The codec uses only that Tables::mv is deterministic, so no fact of the game is assumed. The encoded file is a list of tokens: one byte, or the 8 little-endian bytes of a word. The decoder reads 8 bytes exactly where a word token sits, at a game start and after 0xFE, so the tokens are the byte stream cut at those places. The encoder and the decoder are written as in the Rust: per game the first word raw (an empty game as the zero word and 0xFF), then per later word the first code that fits in the order a) move d (0x00 to 0x03), b) new tile s (0x04 + s), c) move d then new tile s (0x24 + 32 d + s), d) escape 0xFE and the word, and at the end 0xFF when a zero word follows or 0xFD when the input ends.

Statement.
1. `spawn_ok`: for every cell c below 16, if spawn_of with cell c returns s, then s < 32 and y = x | (s / 16 + 1) << 4 (s mod 16). This is the decoder's formula. The proof is bit by bit: inside nibble c, x is 0 and y is the tile; outside it, x ^ y is 0. The Rust takes c = trailing_zeros(x ^ y) / 4, which is below 16 because x ^ y is not 0 there.
2. `code_dec`: decoding the code of y after p gives back y and continues from y, for each of the four code kinds. The byte ranges 0x00 to 0x03, 0x04 to 0x23, 0x24 to 0xA3, 0xFD, 0xFE and 0xFF are disjoint, and (c - 36) / 32 and (c - 36) mod 32 recover d and s.
3. `roundtrip`, `roundtrip_rust`: for every move function and every list of u64 words, decode(encode(raw)) = raw. This includes empty games, a leading zero, two zeros in a row and a file that ends inside a game.

Not modelled: the header (magic and word count), the 8-byte little-endian round trip of a word, and the zstd frame of G2048RT2. The decoder's check of the word count follows from the round trip. The tool's check that read_any(written file) equals the raw words, run before a file is kept, covers the parts not modelled.

Axioms: propext, Classical.choice, Quot.sound (7 theorems of Trace.lean audited).

### Lemma 149: a change made only where it helps one step ahead under the base policy cannot lower the value, and such changes stack (Cond.lean `improve`, `conditional`, `stack`, `estimate_enough`, `conditional_estimate`; Lean agent, 2026-11-21)

Model. A finite-horizon game with a rank that strictly increases along every transition (the tile sum in 2048) and is bounded by N. `E s a f` is the value of move a in s when the states after it are worth f. It looks only at states of higher rank and is monotone there, as an expectation over spawns with nonnegative probabilities is. Values live in any type with a transitive order. The value V' of a policy π' is any solution of V' s = E s (π' s) V'.

Statement.
1. `improve`: if V s ≤ E s (π' s) V at every state, then V ≤ V' at every state. The proof is by induction on N - rank.
2. `conditional`: let V be the value of a base policy π and change π to alt only on a class C. If on C the new move is at least as good when π is played afterwards (Q^π(s, alt s) ≥ V^π(s)), the new policy is worth at least V^π at every state, the start included.
3. `stack`: two such changes against the same base, applied together with the first winning where both classes hold, are still safe. So stacking conditional gains measured against one base cannot lower the value. The gains need not add up.
4. `estimate_enough`, `conditional_estimate` (values in Int, as scaled probabilities): an estimate of the advantage with error at most e(s) is enough on every state of C where it is at least e(s).

The condition must use Q^π of the base, not Q*. Tunnel check on 3x3 to 512 (base: the depth-8 heuristic player, 36.69%), with the class taken as each stage, each build segment, cornered boards or loose boards:
- The V*-optimal move on the build of the 16 (tile sum 480 to 495) lowers P by 1.92 points. The Q^π-best move on the same class raises it by 4.05.
- The Q^π-best change raised P or left it equal on all 17 classes.
- The change in P equals the identity sum over the new player's visits of mu'(s) A^π(s, move) to every printed digit, in all 34 cases.
- The optimal move costs P in the build of the 16 because it assumes optimal play in the builds after it, which the base player does not give.

Not modelled: discounting and cycles, which 2048 does not have. The identity in the tunnel check is the performance-difference identity. It is measured there, not proved here.

Axioms: propext, Quot.sound (5 theorems).

### Lemma 150: a leaf offset keyed on the tile sum shifts every move of a fixed-depth search by the same amount (SumStep.lean `best_shift`, `shift`, `qshift`, `depth_matters`; Lean agent, 2026-11-22)

Model. `moves s` lists the legal moves, `aft s a` is the afterstate and `E x v` is the expectation of `v` over the spawns from `x`. `V k g` is the depth-`k` expectimax value with leaf values `g`. Values live in any type with an addition and a maximum. The hypotheses:
- `E` is additive.
- The law of the tile sum after the spawn depends only on the tile sum of the afterstate: `E x (h o sigma) = K h (sigma' x)`.
- A move keeps the tile sum.
- The maximum commutes with adding a constant.
- No board in play is dead.

Statements.
1. `shift`: `V k (g + f o sigma) s = V k g s + H k f (sigma s)`, where `H 0 f = f` and `H (k+1) f = K (H k f)`.
2. `qshift`: the value of every move from `s` is shifted by the same `H (k+1) f (sigma s)`. So a stage offset keyed on the tile sum never changes the move.
3. `depth_matters`: shifts at two depths differ. A witness is a step of `d` at sum `N + 2` with a spawn that adds 2, seen at sum `N`. So a depth that depends on the move (more plies on emptier boards, probability pruning) lets such an offset change the move.

What breaks it. The proof needs every node to have a move. A dead node is worth a constant and gets no offset, so the offset acts like a change of the death gap (THEORY 9.50) on decisions whose horizon holds a death. A won node that is not lifted acts the same way at the win. An offset keyed on the largest tile is not of this form, because a merge that creates the tile happens after one move and not after the others.

Tunnel check (THEORY 9.52): +0.2 at tile sum 256 or 320 with V* leaves and won boards lifted costs 0.039 points at depth 8. The same step keyed on the 256 tile cost 0.24 (9.49).

Axioms: `shift` and `qshift` use Quot.sound only; `depth_matters` uses propext and Quot.sound.

### Lemma 151: a player is exact if and only if its move is exact on every state it reaches (Except.lean `exact_iff`, `exact_of_good`, `lt_of_not_good`, `vp_le`; Lean agent, 2026-11-24)

Model. `acts s` lists the legal moves (empty: the game is over, worth 0). `succ s a` lists the chance outcomes of a move as (weight, next state). Values are natural numbers over a common denominator, so a chance node is a weighted sum. `V n s` is the exact value with n moves left and `Vp π n s` the value of the player π. `good π n s` says the move of π is exact on every state π reaches from s within n moves.

Statements.
1. `vp_le`: no legal player beats the exact table.
2. `exact_of_good`: if π's move is exact on every state it reaches, π is exact.
3. `lt_of_not_good`: with positive weights, one reached state where π's move loses value makes π strictly worse.
4. `exact_iff`: the two together. So "rule outside a table, table inside" is exact if and only if the table holds every state the player reaches where the rule's move loses value, and no smaller table is exact. Measured use: THEORY 9.95.

Axioms: propext, Classical.choice, Quot.sound. Builds in under 5 s on 4.35.

## Lean files: build and axiom status (2026-11-21, Lean 4.35.0, Lean agent)

How to build. Call the 4.35 binary by its path, dependencies first: `LEAN_PATH=. /mnt/steamlibrary/elan/toolchains/leanprover--lean4---v4.35.0/bin/lean -o X.olean X.lean`. A plain `lean` goes through elan, whose default toolchain is "stable", and on 2026-11-21 that fetched Lean 4.36 (now in /mnt/steamlibrary/elan/toolchains). Import order: Popcount before Ceiling, Minimal and Window; Cert before Envelope before Splice; Move and Surv before Survive before Corner and Symm, then Stepout and SurvSym; Relabel before Rel3; BlockZ and Trace have no imports. Splice needs about 2 GB and more than 45 s; every other file builds in under 5 s and under 0.7 GB.

Status. All 63 files build with exit code 0: the 51 older files and LuckGame, Survive, Corner, Prune, Symm, Stepout, SurvSym, Rel3, BlockZ, Trace, Cond and SumStep (Splice.lean in 47 s on 4.35, checked 13:53; Stepout in 15 s and 0.6 GB). No file has a sorry or an axiom declaration. A per-theorem audit of all 61 files (`#print axioms` on every theorem named in each file) finds only propext, Classical.choice and Quot.sound. Drag.lean was the one exception until 13:55: its six checks (drag_check, row_lock_check, valve_check, carry_check, col_check, empty_row) used native_decide, so drag, row_lock, valve, carry, col_keep and strip_lock rested on the compiler (`decide +kernel` on the 18^4 grid runs out of 2 GB). The checks are now proved from symbolic lemmas that hold for every value (`merge_nz`, `merge_len_eq`, `packed_app`, `drag_sym`, `row_lock_sym`, `pairIn_false`, `pairIn_true`, `carry_sym`, `col_sym`), with the statements unchanged. The file now rests on the standard axioms only (32 theorems checked).

Repairs of 2026-11-21. Ceiling.lean, Minimal.lean and Window.lean no longer built against Popcount.lean: its rewrite of 11-11 dropped `pc_two_mul_add`, `pc_pow`, `split2`, changed `pc_add_le` to take the sum first, and stated `tiles_ge_pc` with `tsum`. They had kept building only against a stale Popcount.olean of 11-08. Five bridge lemmas are added at the end of Popcount.lean (`pc_two_mul_add`, `pc_pow`, `split2`, `tsum_map`, `tiles_ge_pc'`), and Minimal.lean calls `pc_add_le _ (2 ^ a) _ rfl` and `tiles_ge_pc'`. The statements of the three files are unchanged.

### Lemma 152: a full board with no two equal neighbours is dead, so a buried afterstate dies on the tile its hole cannot merge (Burial.lean `full_dead`, `burial_corner`, `burial`; Lean agent, 2026-11-27)

Statement. A board whose 16 cells hold a tile and where no two neighbours of a row or a column are equal does not change under any of the four moves. Hence an afterstate with one empty cell and no two equal neighbours dies on the spawn of a tile t that no neighbour of the hole holds.

Proof. `row_lock_sym` of Drag.lean gives, for a line of four tiles with no two equal neighbours, that the line is its own slide read from both ends. Applied to the four rows and the four columns this is `full_dead`. `burial_corner` states it for the hole in a corner with the conditions on the old tiles and on the new one kept apart; `burial` is the general form. Standard axioms only (propext, Quot.sound). Build: `LEAN_PATH=. lean -o Burial.olean Burial.lean` in $M after Drag.

What it certifies. THEORY 11.36 point 2: the certain-death class of the last squeeze (one hole, no equal neighbours, no 4 beside the hole) has exact value 0.9 V(board with the 2) in any table and in the real game; the measured 3.95% of the end-2 feed spawns and 3.50 of the 6.70 points are this class. It also certifies the 798 zero-valued alternatives of point 4 (neither a 2 nor a 4 beside the hole): value 0 without a table.
