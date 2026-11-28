# Research board (2048)

Goal: beat the published 2048 32768-tile win rate record (87.67%).
Current live player (`stack5`, `runs/player.conf`): **76.15 ± 0.23%** luck-adjusted, **75.92 ± 0.30%** plain over 20,000 games from an empty board.
Scheduler: `runs/q.py` manages CPU cores, RAM caps, and shared GPU (`f94`) clients across active runs.

## Main line since 2026-11-15 00:10: the real game on listed arrangements, solved exactly (blku)

Headline from an empty board: 73.75% plain, 73.82% +- 0.55 luck-adjusted since 2026-11-15 09:50 (paired +2.08 +- 0.70
against the 71.68 / 71.76% run of 11-12). Player: f94 at 3-ply, unified tables uni8q and uni6b, the 55 frames behind.
On the arrival pool at 31744: 81.93% with uni8q alone (80.20% for the frames, 75.39% for f94).
References: IDEAS.md (100 ideas), IDEAS_1125.md, THEORY.md (how the game is won and lost), MATH.md.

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

## Fronts and live work (state of 2026-11-28 09:12; repo at /home/amipo/workspace/alfayn48, 8/8 cores + GPU live)

Headline from an empty board: 76.15 +- 0.23% luck-adjusted, 75.92 +- 0.30% plain (stack5, live since 2026-11-27 09:45, 20,000 games, +0.25 +- 0.07 paired over the old live conf). Record 87.67%.

| front | live work | last result |
|---|---|---|
| A main line | THE TAIL RULE + ROW B ENDGAME (THEORY 11.43): math_nw31744_g8 (94%) & math_nw30720_g8 (84%) finishing G=8 carry mask tables; preparing sqAB (Row A + Row B + 1-move ring from 32384/32512) + GPU paired fork tests | math_sqA_r1c vs math_sqB_r1c COMPLETE (target=15 true 32768 win, 1-move ring): on 5,777 real 32640 carry+squeeze boards Row B beats Row A by +0.553 +- 0.016 pts (87.57% vs 87.02%, B>A on 99.6% of boards, p05 +1.06 pts) while Row A wins pure 32704+ squeeze by +0.572 pts -> combined sqAB picks optimal branch per board |
| B hardware | repo moved to /home/amipo/workspace/alfayn48 with scripts persisted in M/work_1128; ready to run GPU paired fork tests as carry/Row-B solves finish | speed_noenv COMPLETE (4,000 pairs, seed 1): stack6 without keep_env30656.pol is dead flat (-0.05 +- 0.15 plain, 3,061 vs 3,063 wins, only 38 games differ), making stack6 100% orientation-symmetric for free |
| C mathematics | math_sqB_r1 & math_sqA_r1b (exact 32512->32768 true-win Row A vs B); math_rgv_K7 queued (exact K=7 rung ledger) | math_rgv_K8 + rungledger: K=9 ours 10.613% (bound 10.694%) beats d8 12.775%; K=8 ours 6.94 pts (bound 1.85, 5.09 avoidable pts), top gap 32576-32640 (1.250 pts vs 0.360%) |
| D other fields | data_t11_row queued (macroxue Tuple11 unit in our row frame XXXX/X..., 3.14e10 states, 1.2 GB); data_val6x queued (uni6x 30720 closure luck, MIVAT/AIVAT) | d8's Tuple11 (XXX./XX..) = 0.9956 at 30720, 0.9978 at 31744; AIVAT/MIVAT epoch+closure+31744 columns cut 20k SE from 0.226 to 0.102 |
| E new ideas | net_chainT running (fan_v5 trained with Row B starts + f94 objective); net_chain3 queued (safe row-only f94 objective); tech_fw & tech_run5 queued on GPU (merge-back fork layoff arms across 5 late windows + 28928:30912) | f94 at rung 3 pinned on 31744 winA/winB fails only 0.28% (6/2163); tech_subwin 7-tile sub-windows confirm end-vs-inner tail effect even one level down |
| F step back | testing whether Row B (32512->32768) + G=8 carry tables (30720, 31744) + row-frame Tuple11 (XXXX/X... --near 1,0) close the 5.1 avoidable K=8 pts + 32640/squeeze gap without abandoning the row frame | uni8q/sq8y/sqX all have 0 [10,9,.,8] arrangements, actively forbidding Row B at 32512; c14 continuation parked (was -0.16% at 10.4k games, wiping out +0.12% stage gain) |
| G literature | RESEARCH.md updated with 2025-2026 static retrieval / MPHF (BuRR, ShockHash, PtrHash SEA 2025) for reach-only policy store compression | MIVAT/AIVAT (AAAI 2018), Peak Oracle overcommit (EuroSys 2021), BuRR/PtrHash (2022-2025) |
| H machine | 8/8 cores busy, 3 shared f94 GPU clients active, 12.6 GB RAM avail, disk / 109 GB, /mnt/steamlibrary 53 GB free; cand80 & cand81 deployed | cand81 fixed loan-thrashing bug (lend() not setting claimed or giving back on non-None r, which stripped 50% of cores from main-line solves 6 s / 25 s) |

## Kept changes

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

## Idea backlog

Ideas of 2026-11-14 19:05 (ranked by estimated gain per day of work):

1. CLOSED AGAIN on the count (19:10). free11-512 under the record's two prunings (small tiles summing to at most
   64, large tiles distinct except the smallest): 1.35e13 states, 1.7e12 up to symmetry, 1.7 TB at one byte and
   420 GB at 2 bits. free10-512: 565 GB at one byte. The disk has 305 GB. Frozen formations were closed on 11-13
   (T 0.129, layered 0.436).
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
