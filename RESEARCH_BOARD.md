# Research board (2048)

Standing orders of the user (2026-11-12 and 13, repeated three times). The hook `runs/research_pulse.sh` prints
this head on a timer and when a turn is about to end. Keep the head short and true.

1. Research never stops and never narrows. A new priority is ADDED to the others. It never replaces them.
2. Token budget (user, 2026-11-13 05:10): no big subagent fanout. At most one subagent at a time, only for a task
   that saves more tokens than it costs. The fronts are kept alive by planner jobs and my own hands instead.
3. Every front below has live work (an agent, a job, or my own hands) at all times:
   - A. Main line: the current best path to a higher win rate.
   - B. Extreme hardware optimisation, in the spirit of 1980s games that fit in a few kilobytes: count bytes, bits
     and cycles. Assembly, SIMD, cache and TLB, GPU kernels, table and network compression, build flags.
   - C. Mathematics: proofs, bounds, exact small models with known truth (wind tunnels).
   - D. Other fields: other games, operations research, physics, coding theory, compilers, storage systems.
   - E. New ideas nobody tried: at least one speculative experiment running.
   - F. Step back: fresh look at all data and at the plan. Search for the measurement that could kill the plan.
   - G. Literature, repositories and patents beyond the game.
   - H. Machine use: every core, the GPU and the disk have a job. One thread per core, through `runs/q.py`.
4. Each result gets: what it changes, the next experiment, a journal entry, a short progress message to the user.
5. Before a turn ends: every front has live work, the journal and the memory are current, the board below is
   updated, then `touch runs/research_pulse`. The stop hook refuses a quiet stop when that file is stale.
6. Write the prediction before the result. Test ideas first where the truth is known. Close a line only on a
   measurement, and write the kill criterion before the run.

<!-- END OF HEAD: the hook prints up to this line -->

## Main line since 2026-11-15 00:10: the real game on listed arrangements, solved exactly (blku)

Headline from an empty board: 73.75% plain, 73.82% +- 0.55 luck-adjusted since 2026-11-15 09:50 (paired +2.08 +- 0.70
against the 71.68 / 71.76% run of 11-12). Player: f94 at 3-ply, unified tables uni8q and uni6b, the 55 frames behind.
On the arrival pool at 31744: 81.93% with uni8q alone (80.20% for the frames, 75.39% for f94).
The user's rule: solve the game and study its techniques, read games before statistics, own the storage, prove
only what reduces the problem. IDEAS.md (100 ideas), THEORY.md (how the game is won and lost).

Established on 2026-11-15 (journal):
- The end of the game is near optimal already (0.875 against an optimum of 0.884 to 0.888 from the 128 just made).
  The avoidable loss is in the rungs of the 512, 256, 128 (14.5% of the games, 6.7% with the frames) and at the
  large merges before 31744 (about 8 points from the 16384 pool).
- Anonymous tables are upper bounds and do not convert (-0.19): the chain order is lost.
- Stage tables with an invented win rule are sound only as the last table of the game. For earlier stages they
  wreck the play (75% to 24 - 67% from the 16384 pool). Closed. Do not rebuild.
- The right object is blku: the real game on listed arrangements across stages, families by chain values, layers
  by total tile sum, two 1024s = win. Validated on the last 256 (0.8505 against our 0.8318).

HEADLINE 75.1% luck-adjusted from an empty board (2026-11-16: 75.12% at 06:55, 75.16% +- 0.54 at 14:05 with the player
   NOW (2026-11-17 10:00): HEADLINE 75.6% luck-adjusted from an empty board on two seeds (75.26 and 75.98, 8,192 games), against 74.9% for the 2026-11-16 configuration on the same seeds (75.16 and 74.68); paired win +0.63 +- 0.31, reach 30720 +0.55 +- 0.15. Player: sq8y, uni8q, st11k, uni6x, st13c, st12i, st11j relabelled (UMASKRELTOP=14), frames, envelope. Running: anon8h (anonymous free table of the last 256 with a home condition). Findings THEORY 9.32 to 9.37.
program, plain 74.98%). The player is runs/player.sh with runs/player.conf (PLAYER.md): f94 at 3-ply, tables uni8q, st11j,
uni6b, st13c, st12i, the 55 frames with --tbx, the envelope table.

HEADLINE since 2026-11-16 06:55: 75.27% plain, 75.12% +- 0.54 luck-adjusted from an empty board (paired +1.51 +- 0.50
against the 73.75 / 73.82% of 2026-11-15). Player: f94 at 3-ply, uni8q, st11h, uni6b, st13c, st12a, then the 55 frames.

State at 06:36 on 2026-11-16: player = f94 at 3-ply with uni8q, st11h, uni6b, st13c, st12a, then the 55 frames. The three
squeeze tables together: +1.14 +- 0.26 on the win over 16,224 paired games from the boards at 23552 (st11h is the
table before the 2048 with the home condition of THEORY 9.26). Measured headline from an empty board 73.82% until
empty_sq3 (running, 74.32% at half way) is read. Queue: empty_sq3, then st14h alone (x14h seeds 31 to 36).

State at 03:43 on 2026-11-16: theory section 9.1 to 9.24 and section 10 of THEORY.md; player = f94 at 3-ply with uni8q,
uni6b and st13c (squeeze before the 8192: +0.43 +- 0.19 on the win over 16,224 paired games from the boards at
23552), then the 55 frames. Headline from an empty board still the measured 73.82% (expected +0.4 with st13c, not
re-measured). Closed: hand rules, "tile made" tables in front of the frames except st13c, st11a, st14a.
Running: the paired test of st12a (squeeze before the 4096).

State at 18:16 on 2026-11-15: the work is game theory from exact small models (user, 16:40; THEORY.md section 9).
- Not kept in the player: the four squeeze tables stacked (-0.42 +- 0.76 from an empty board), the softer list.
- Found: the 4 is the whole difficulty; spare-cell law; three-move game and the one-way valve (register and feeder);
  large tiles must move: in the rungs of the 128 and 256 perfect play loses 12.8% / 6.1% if they never move, 3.5% /
  1.9% with the second-row slide, 0.39% / 0.47% with the two end drops of the top row; the network loses 4.95% / 3.92%.
- Proved in Lean: drag, row_lock, valve ($M/Drag.lean).
- Next: the same ladder for the rung of the 512 and for the squeezes before the last stage; how best play prepares
  the two end drops and what happens after them; what the network needs to play them.

State at 13:28 on 2026-11-15 (chess-engine reading, THEORY.md section 7):
- Gambits (second-row slide, 2048 drop, corner drop) are already played right by the network: 0.72 of its 13.07 lost
  wins per 100 games in the last stage. Hand rules and priced technique terms as code all lose. Closed.
- Split formations (two pairs) are dead with a frozen top (0.006 against 0.41 for a row). The snake row is the mirror
  of ours. Reference for our row with free top tiles: 0.7596 from clean starts.
- The table extended backward on our list does not gain: uni6c from 28672 in play -0.52 +- 0.76 (not in the player).
  Its own values say list-perfect play still loses 1.7% between 28672 and 30720. The limit in the squeezes is the
  list of arrangements of the 64s to 1024s, as in the endgame.
- Where f94 dies from an empty board: 2.1% before the 16384, 2.15% to 24064, 2.05% at the squeeze before the 8192,
  1.57% to 29696, 1.76% to 30720, 3.22% to 31744. The record's player loses 0.1% before 30720.
- blku --target V (V under 15) ends a solve when that tile is made, the larger tiles are walls: one solve per squeeze.

Queue: st13a (squeeze before the 8192, G = 6, our list; its exact value against 98.32% real says how much the list
costs) -> the same squeeze with a wider list (ring) or a higher G, whichever the sizes allow -> play tests from the
16384 pool -> the squeezes before the 16384 and the 4096.

## Fronts and live work (state of 2026-11-27 18:10; six new agents since 17:20)

Headline from an empty board: 76.15 +- 0.23% luck-adjusted, 75.92 +- 0.30% plain (stack5, live since 2026-11-27 09:45, 20,000 games, +0.25 +- 0.07 paired over the old live conf). Record 87.67%. Six agents resumed at 16:12 on the user's order (techniques, networks, architecture, scheduling, data, Lean).

| front | live work | last result |
|---|---|---|
| A main line | THE CARRY LEDGER (THEORY 11.42, 2026-11-27 18:06): all 11.5 points to the record sit before the final squeeze: 7.21 points in the eight carry windows (all-free exact bound 1.57) and 6.86 before a window. Mathematics solves late-carry windows (31744, 30720, 32256) with the escape family, then masks and paired play. In flight beside it: u8x pair (about 21:37), the plain 16384-carry table, stack6 = stack5 + sqX | the record loses 12.7% in the final squeeze and nothing at the carries; our squeeze is as good (11.55% of entrants); our play is at the exact bound at the early carries and worse than fully frozen at the late ones; square = row from 31744 (0.823 against 0.824) |
| B hardware | architecture: luck_v43d (exact hash sizing, one card client at most 930 MiB) whole-seed proof, then the time of the from-empty headline protocol (13 hours for 20,000 games). Data: store pipeline in bounded memory | v43d equal through chunk 3250 of seed 1, card peak 582 MiB. blku_mm: sq8y re-solve from 22 to 12 GB, same bytes |
| C mathematics | Lean: exact description of the boards in sqX's domain where a feed-cell 4 with chain end 2 kills, and a move rule before them; exact checks for the techniques agent | lab 11.33 (mixing plans costs about 10 points), 11.35 (cascade: every move right, deaths follow 4 spawns), lab33f (the block is no more 4-robust than the optimum) |
| D other fields | data: the record's tables through reach-restricted solves (status asked 16:12); storage: spill-file layers | policy iteration (operations research) on 30720 to 31744: 0.047 points proven, closed. Record source read (11.32): anonymous free blocks, greedy per stage |
| E new ideas | networks: whole-frame player that reaches the cascade with the 16384-8192 corner pair, built from the 16384 arrival (12+ ideas first). Techniques: the feed-cell 4 in the squeeze (12+ ideas first); cascade-now gate rollouts requeued (250 boards, K 96) | two-branch feed +0.003 closed; plan variants from snake entries not testable |
| F step back | the record's loss after 31744 is unmeasured and would decide where the 11.5 points sit; data's second store from the 53,427 real arrivals measures entry coverage | 4-spawn map: our losses follow 4s in the last 2560 of sum (32256 to 32768: 28.5% of losses, +0.697 points per extra 4, feed cell 3x); d8's edge is its layout at the cascade |
| G literature | every agent logs its searches in RESEARCH.md | record program read from source, no logs on disk |
| H machine | 16:13: 7 of 8 cores, 10 GB free, card 63% with room for one 930 MiB client; techniques and networks queue into the free core and the card. Scheduling checks the evening order. Disk / 85 GB, data 72 GB free | card cliff (1.95 GB a client) was the loose hash bound, fixed in v43d |

## Kept changes (user rule 2026-11-13: a measured gain is never thrown away)

| change | measured | in the player |
|---|---|---|
| 55 exact frames | +5.8 at the stage start | yes |
| --tbx | +0.12 +- 0.09 | stack1 |
| x14 tables for the middle game (hybrid) | +0.51 +- 0.43 at arrival at 31744 | stack1 |
| stack1b (hybrid + --tbx + envlast, with the frames) | +0.31 luck-adjusted, +1.32 plain (72.82% against 72.51%) | yes, new player. Ablations: hybrid +0.30, --tbx +0.28 inside the stack, envelope table 0.00 (20 games each way). From an empty board 71.75% against 71.76%: no change |
| envelope table after the frames (--envlast) | +0.17 +- 0.09 | stack1 |
| 4-ply outside the frames / in the middle game | +0.15 +- 0.21 / +0.45 +- 0.58; in stack2 +0.55 +- 0.45 adjusted, -0.56 plain (73.37%) | stack2, 12 times the time; empty-board run going |
| search kernel speed-up | 7% faster, same moves | yes |
| stack5: u8m_CD store, ENVUM veto, dvwin death veto, free12 store | +0.25 +- 0.07 luck-adjusted from empty, 20,000 pairs (2026-11-27) | yes, live |
| sqX asked before sq8y (wider domain at the death sums from 32740) | +0.033 +- 0.020 on 50,948 entries at 32640 (2026-11-27) | stack6 candidate, runs/player_stack6.conf |
| luck_v43b and luck_v43d card builds | same bytes as live; v43d bounds a client at 930 MiB | new arms; live BIN at the next promotion |

## Idea backlog (never empty; value and cost in a few words)

Ideas of 2026-11-14 19:05 (ranked by my estimate of gain per day of work):

1. CLOSED AGAIN on the count (19:10). free11-512 under the record's two prunings (small tiles summing to at most
   64, large tiles distinct except the smallest): 1.35e13 states, 1.7e12 up to symmetry, 1.7 TB at one byte and
   420 GB at 2 bits. free10-512: 565 GB at one byte. The disk has 305 GB. Frozen formations were closed on 11-13
   (T 0.129, layered 0.436). No disk request to the user.
2. Selective 4-ply in the stack player: 4-ply only where the 3-ply gap between the two best moves is small or the
   board is tight. Aim: the +0.55 of stack2 for 2 to 3 times the time, then 5-ply on the same boards. selsearch.rs
   has the rule for 1 to 4 plies without the frames (93% of moves stop early).
3. If x19x holds: its values are 1e6 times the win probability plus a score term, the same scale as the exact frame
   values times 1e6. Then frame values can sit at the search leaves, and at the frame entries in the trainer as
   exact targets. This was closed at 11:28 only because the score network has another scale.
4. Distil the 4-ply search: every board of a 4-ply game has a 4-ply value. Fit tables 6 to 10 on them, play 3-ply.
5. Death pool: train the last-stage tables on boards taken 20 to 200 moves before a death of the stack player.
   The last 1024 of tile sum holds most deaths (win fraction 0.787 on the boards at 31744, f94 alone).
6. Larger tuples paid by masking: in the last stage the tiles of 4096 and more are known, so one code for them
   leaves 13 values per cell. A 7-tuple then has 63 M entries (a 6-tuple with 16 values has 16.7 M).
7. Outcome classifier as a diagnostic: hand features (empty cells, order of the chain, stray middle tiles) fitted
   on the win flag per band. If it passes AUC 0.6 where the value gives 0.50, use it as a tie-break in the search.
8. Second-moment table: learn the variance of the score to go, rank by mean minus a multiple of the deviation in
   the last stage. Cheaper than a full distribution. Lower priority than the win objective.
9. Frame choice by loss mass: rank candidate frames by (probability of the visit) times (death rate of the stack
   player there), from a traced stack run. The 55 frames were chosen by visits only.
10. Ensemble at the leaves in the last stage: mean of f94 and the win-objective tables once x19x exists.
    22:35: runs/ensemble.py makes the mean as one weights file (the value is linear in the tables). f94 + x19x:
    75.58% plain, 74.36% adjusted against 75.39 / 74.61: level with f94 although x19x alone is 5.4 points lower.
    Next: f94 + x19s (independent tables) at 60 and 90 folds, weights 0.5 and 0.25.

11. Arrival quality (19:55): the lowest fifth of the arrivals at 31744 (by value) wins 0.64 against 0.76 for the rest.
    Worth 2.5 points at the stage if avoided. Find what they share; test 4-ply or a penalty in the 30720 band.
12. Per-move regret census (19:55): since the risk is uniform, measure where the 3-ply move differs from the exact
    move and what each difference costs, inside the frames, per rung. The rungs with the largest summed regret outside
    the frames name the next frames (joins idea 9).

    Result 20:45 (hand analysis): the bad boards are a tail of 15% (10% usual layouts with the lowest values at 0.60,
    5% unusual layouts at 0.58) against 0.76 for the rest. The value ranks nothing among the other 85%. Hand features
    add nothing to the value. Test running: 4-ply against 3-ply on the tail.
13. Second line order (20:45): 95% of f94's arrivals carry the second line parallel to the first (512 under the
    16384), so the new 2048 crosses the whole line at each cycle. The snake order is unknown to f94 (0.56 on 13
    boards). Joins the layout fact of the wind tunnel (frozen row 0.925 against 0.986). Test where the truth is known
    before any training: `mini` with the row frozen, count where the optimal policy builds the second line.
14. Low-value trigger for the selective search (20:45): search one or two plies deeper when the 1-ply value is in
    the lowest 15% for its tile sum. Costs 12 times on 15% of the moves. Decided by the 4-ply test on the tail.
    CLOSED 20:54: 4-ply gains +1.0 +- 0.5 adjusted (0.0 plain) on the tail, as on all boards.

Demoted at 19:55 by the step-back result: ideas 7 and 8 (the value already sees the risk there is to see).

- Tail tables with no ceilings for the last 64 of tile sum (2.9e12 states with 14 13 12 fixed): needs the envelope.
- Probability-mass envelope: store only states with visit probability above a threshold, fall back to the network.
- Track the smallest large tile in an anonymous table so that the stage goal can value where the new tile lands.
- Exit values between stages (Hauskrecht): solve a stage with the exit boards weighted by next-stage values.
- 65536: the author's optimum is 8.6%. Our frames and nets have never been measured on it.
- Online exact solve of a cascade (short horizon) at the hand-over between stages.
- u16 values and 2-bit moves on the GPU for the solver; the trainer's tables as u16.
- A rigorous upper bound: anonymous relaxation plus a sup over stage starts. Needs a two-stage window.
- Exceptions-only play table: a filter with a 16-bit fingerprint and the move for the states where the cheap player
  is wrong by more than a threshold. About 18.5 bits per exception, nothing per other state. Needs the exceptions rate
  that envit prints.
- Don't-care filling before compression (Syzygy): states that a 1-ply or 3-ply search resolves need no stored move.
- Win objective on the GPU with the existing G2048_WINK and a very large K (pure probability up to 1e-4), late tables
  from scratch on scrambled starts. Waits for the model experiments (fine-tune control, score against win objective).
- Envelope values as supervised targets, then the fitted network as guide and boundary value: fitted value iteration
  with an exact multi-step backup. Running (envfit).
- Information relaxation upper bound (Brown, Smith, Sun 2010): running in the exact model (inforelax).
- Hash tables with prefetch and huge pages in envit (29 times faster lookups), then partitioned external passes for
  sets above RAM.
- 16-bit trained tables on the GPU with stochastic rounding: twice the tables in the same 8 GB.
