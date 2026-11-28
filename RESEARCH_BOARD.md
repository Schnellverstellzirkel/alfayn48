# Research board (2048)

State of 2026-11-28 19:00. Repo at /home/amipo/workspace/alfayn48. Scripts and data of the day sit under /mnt/steamlibrary/g2048math/work_1128/.

Target: P(32768) from an empty board above the published record, 87.67% (game-difficulty/2048EndgameTablebase). macroxue d8 with its tables: about 78.4% in our measurements.

## Live player

stack5 (runs/player.conf, key 5ba50e4da816, live since 2026-11-27 09:45): 76.15 +- 0.23% luck-adjusted, 75.92 +- 0.30% plain, 20,000 games from an empty board. Paired +0.25 +- 0.07 over the previous live configuration (whose 20,000 games read 75.91%). The layers are listed in PLAYER.md.

Candidate stack6 (runs/player_stack6.conf): sqX asked before sq8y (+0.033 +- 0.020 on 50,948 entries at 32640) and without keep_env30656.pol (3,061 against 3,063 wins in 4,000 pairs, -0.05 +- 0.15 plain, 38 of 4,000 outcomes differ, which makes stack6 orientation-symmetric).

Candidate stack7 (runs/player_stack7.conf): stack6 with nwm_30720_g8h85 and nwm_31744_g8h85 asked first (G=8 carry-window tables from play, runs/nwtable.py): 3,106 wins against 3,063 in 4,000 paired games of seed 1 from tile sum 29696, plain +1.07 +- 0.46, luck-adjusted +0.89 +- 0.39. Alone: +0.55 +- 0.27 (30720) and +0.50 +- 0.38 (31744). The tables were built from the seed-1 control games and read on the same games. On seed 2 (control 3,018 wins) the same tables give 3,008 wins, plain -0.25 +- 0.44; seeds 1 and 2 together +0.41 +- 0.32. Window tables built from seed-2 boards and read on seed 1 are running. No from-empty headline for stack7.

Paired reads of two more tables against stack6 (same 4,000 games, from 31744): nwm_32256_g8h85 (target 9, home 9abcde) -1.40 +- 0.49; out/sqAB (Row A and Row B, true win from 32448, 7,462 arrangements) -1.50 +- 0.59 asked first, 780 against 780 wins on the first 1,000 games asked after uni8q (running).

## Changes measured

| change | measured | in the player |
|---|---|---|
| 55 exact frames | +5.8 at the stage start | yes |
| --tbx | +0.12 +- 0.09 | stack1 |
| x14 tables for the middle game (hybrid) | +0.51 +- 0.43 at arrival at 31744 | stack1 |
| stack1b (hybrid + --tbx + envlast, with the frames) | +0.31 luck-adjusted, +1.32 plain (72.82% against 72.51%). Ablations: hybrid +0.30, --tbx +0.28 inside the stack, envelope table 0.00 (20 games each way). From an empty board 71.75% against 71.76% | yes |
| envelope table after the frames (--envlast) | +0.17 +- 0.09 | stack1 |
| 4-ply outside the frames / in the middle game | +0.15 +- 0.21 / +0.45 +- 0.58; in stack2 +0.55 +- 0.45 adjusted, -0.56 plain (73.37%), 12 times the time | stack2 |
| search kernel speed-up | 7% faster, same moves | yes |
| stack5: u8m_CD store, ENVUM veto, dvwin death veto, free12 store | +0.25 +- 0.07 luck-adjusted from empty, 20,000 pairs (2026-11-27) | yes, live |
| sqX asked before sq8y | +0.033 +- 0.020 on 50,948 entries at 32640 | stack6 |
| luck_v43b and luck_v43d card builds | same bytes as live; v43d bounds a client at 930 MiB | arms |

## Where the games are lost

From the exact K=8 and K=9 rung ledger (math_rgv_K8, rungledger.py; 8,000 games of ours against 1,045 of d8): K=9 ours 10.613% (anonymous bound 10.694%) against d8 12.775%. K=8 ours 6.94 points (bound 1.85, 5.09 above the bound), d8 5.65 against 2.96. The rungs with the most points above the bound in ours: 32576-32640 1.428% (1.250 points, bound 0.360%), 32192-32256 1.218% (1.100, bound 0.176%), 31680-31744 1.130% (1.038, bound 0.201%), 30656-30720 0.957% (0.900, bound 0.157%), 32448-32512 0.858% (0.762, bound 0.225%).

Older loss map (8,192 games from empty, headline file at 75.66%): before 16384 1.6%; 16384 to 30720 4.2%; 30720 to 31744 2.3% (d8 0.35% on the same stretch); 31744 to 32640 4.0%; 32640 to 32768 4.0%; tile sum 32768 or more without a 32768 tile 8.2%.

## Results of 2026-11-27 and 2026-11-28

- Row B (1024 512 64 256) against Row A (1024 512 256 64) at 32512 to 32848, exact true-32768 win with symmetric 1-move excursions (math_sqA_r1c, math_sqB_r1c, 1.40e10 and 1.36e10 states, 18.3 and 19.0 min, 1.7 and 1.6 GB RAM). On the 5,777 real 32640 carry and squeeze boards: Row B 87.5685%, Row A 87.0159%, paired B - A = +0.5526 +- 0.0161 points (B above A on 5,754 of 5,777 boards, 5th percentile +1.06 points). On the 2,773 pure final-squeeze boards at 32704 and above ([10,9,8,7] against [10,9,7,8]): Row A 88.8233%, Row B 88.2514% (-0.5718). Row B cuts the 32640 to 32704 carry deaths from 2.02% to 0.77%.
- uni8q (956 arrangements), sq8y (5,271) and sqX (5,772) contain [10,9,.,.] and [10,9,8,.] and none of [10,9,.,8], so they hold Row A at 32512.
- tech_minirun2 (exact frozen whole step to 2^E on the slot, end cell 7 against one cell in cell 6): make 64 0.159% against 0.004%; make 128 2.192% against 0.600%; make 256 (32512 to 32768) 23.884% against 20.954% (-2.930 points).
- Tail rule in play (tech_tail1, paired swap in the live stack5, 4 seeds): 32256 with the tail at the end, 2,116 pairs: carry +0.95 +- 0.30 (98.49 to 99.43%), reach 32640 +0.90 +- 0.44, win +1.23 +- 0.69 (83.27 to 84.50%). 32256 with the tail one cell in, 4,780 pairs: carry -0.56 +- 0.18, win -0.98 +- 0.43. 32512 with the tail at the end, 2,232 pairs: carry -0.04 +- 0.30, win +0.49 +- 0.64. 32512 with the tail one cell in, 4,484 pairs: carry 98.97 to 98.33% (-0.65 +- 0.23), win 86.20 to 85.46% (-0.74 +- 0.46).
- tech_tail2 (31744 end, 3,600 pairs, 4 seeds, Row B without table advice against Row A played by uni6x): carry 99.17 to 99.19% (+0.03 +- 0.20), reach 32640 96.19 to 95.92%, win 83.94 to 83.25% (-0.69 +- 0.43).
- tech_subwin (7-tile sub-windows, 4,000 seed-1 games): 32128 end 4/2476 (0.16%) against inner 0/670; 32384 end 6/2297 (0.26%) against inner 1/705 (0.14%); 31616 10/3544 (0.28%); 30592 4/2474 (0.16%). At 32256, 73% of the games lift the 64 into cell 3 (Row B) and 25% into cell 2 (Row A).
- math_g7any (31744 carry, G=7, 64 free, 4,570 real boards): g7h0 0.97846 (2.154% fail), g7h85 0.98500 (1.500% fail), g7any 0.99225 (0.775% fail). f94 at rung 3 pinned on the 31744 winA and winB boards fails 6 of 2,163 (0.28%).
- tech_fw (table advice suppressed in five late carry windows, 4,000 paired games each against stack6, seed 1): 30592:30912 -0.22 +- 0.28, 31616:31936 -0.68 +- 0.47, 32128:32448 -5.15 +- 0.58, 32384:32704 -26.82 +- 0.83, 32576:32704 -1.43 +- 0.44.
- G=8 carry mask tables in play (4,000 paired games from the empty-board seed 1 against stack6, 3,063 control wins): nwm_31744_g8h85 from 30720: 3,083 wins, +0.50 +- 0.38 plain (236 outcomes differ, 128 up, 108 down); nwm_30720_g8h85 from 29696: 3,085 wins, +0.55 +- 0.27 plain (120 differ, 71 up, 49 down).
- speed_env1 (G2048_ENVSYM=1, 4,000 pairs of seed 1 from 29696): control 3,063 wins against 3,056, -0.18 +- 0.34. About 233k turned-image envelope moves per 1,000 games (19.75% of moves). noenv first 2,000 pairs: 1,529 against 1,530.
- Luck columns (MIVAT/AIVAT epoch, closure and 31744 columns) bring the 20,000-game standard error from 0.226 to 0.102.
- Record program (macroxue d8) Tuple11 unit XXX./XX.. = 0.9956 at 30720 and 0.9978 at 31744.
- c14 continuation: -0.16% at 10.4k games against a +0.12% stage gain.
- cand81 (planner): lend() did not set claimed or give back on non-None r, which stripped 50% of the cores from main-line solves for 6 s to 25 s. Fixed.

## Machine at 20:20

Running: net_d8 filler (macroxue d8, 3 cores), stack6 control traces for seeds 2 and 3 (out/fork/sSEED, 4,000 games each, byte-identical to the seed-1 generator on chunk 0), sqAB after uni8q (paired arm), sqAB re-solve with value probes of 54,547 real boards (probe_sqab_vals.txt). Tables built today are in /mnt/steamlibrary/g2048math/math2/nwm_*_g8h85 and out/sqAB. Scripts: /mnt/steamlibrary/g2048math/work_1128/*_run.sh, runs/nwtable.py. d8 games take about 660 s each (22.6 moves/s); 297 local d8 games win 78.1%, deaths by tile sum: below 28672 5.7%, 28672 to 32256 1.0%, 32256 to 32768 7.7%, above 32768 7.4%.

## Ideas

Ideas of 2026-11-14 19:05, with what was measured.

1. free11-512 under the record's two prunings (small tiles summing to at most 64, large tiles distinct except the smallest): 1.35e13 states, 1.7e12 up to symmetry, 1.7 TB at one byte and 420 GB at 2 bits. free10-512: 565 GB at one byte. Frozen formations measured on 11-13: T 0.129, layered 0.436.
2. Selective 4-ply in the stack player: 4-ply only where the 3-ply gap between the two best moves is small or the board is tight. Aim: the +0.55 of stack2 for 2 to 3 times the time, then 5-ply on the same boards. selsearch.rs has the rule for 1 to 4 plies without the frames (93% of moves stop early).
3. If x19x holds: its values are 1e6 times the win probability plus a score term, the same scale as the exact frame values times 1e6. Frame values could then sit at the search leaves, and at the frame entries in the trainer as exact targets. The score network has another scale.
4. Distil the 4-ply search: every board of a 4-ply game has a 4-ply value. Fit tables 6 to 10 on them, play 3-ply.
5. Death pool: train the last-stage tables on boards taken 20 to 200 moves before a death of the stack player. The last 1024 of tile sum holds most deaths (win fraction 0.787 on the boards at 31744, f94 alone).
6. Larger tuples paid by masking: in the last stage the tiles of 4096 and more are known, so one code for them leaves 13 values per cell. A 7-tuple then has 63 M entries (a 6-tuple with 16 values has 16.7 M).
7. Outcome classifier as a diagnostic: hand features (empty cells, order of the chain, stray middle tiles) fitted on the win flag per band. A pass above AUC 0.6 where the value gives 0.50 would give a tie-break in the search.
8. Second-moment table: learn the variance of the score to go, rank by mean minus a multiple of the deviation in the last stage.
9. Frame choice by loss mass: rank candidate frames by (probability of the visit) times (death rate of the stack player there), from a traced stack run. The 55 frames were chosen by visits only.
10. Ensemble at the leaves in the last stage: mean of f94 and the win-objective tables once x19x exists. runs/ensemble.py makes the mean as one weights file (the value is linear in the tables). f94 + x19x: 75.58% plain, 74.36% adjusted against 75.39 / 74.61 for f94, although x19x alone is 5.4 points lower. Candidate: f94 + x19s (independent tables) at 60 and 90 folds, weights 0.5 and 0.25.
11. Arrival quality: the lowest fifth of the arrivals at 31744 (by value) wins 0.64 against 0.76 for the rest, worth 2.5 points at the stage if avoided. Find what they share; 4-ply or a penalty in the 30720 band.
12. Per-move regret census: measure where the 3-ply move differs from the exact move and what each difference costs, inside the frames, per rung. The rungs with the largest summed regret outside the frames name the next frames (joins idea 9). Result 20:45 (hand analysis): the bad boards are a tail of 15% (10% usual layouts with the lowest values at 0.60, 5% unusual layouts at 0.58) against 0.76 for the rest. The value ranks nothing among the other 85%. Hand features add nothing to the value.
13. Second line order: 95% of f94's arrivals carry the second line parallel to the first (512 under the 16384), so the new 2048 crosses the whole line at each cycle. The snake order is unknown to f94 (0.56 on 13 boards). Joins the layout fact of the wind tunnel (frozen row 0.925 against 0.986). Test where the truth is known: `mini` with the row frozen, count where the optimal policy builds the second line.
14. Low-value trigger for the selective search: search one or two plies deeper when the 1-ply value is in the lowest 15% for its tile sum, 12 times the cost on 15% of the moves. Measured 20:54: 4-ply on the tail gains +1.0 +- 0.5 adjusted (0.0 plain), as on all boards.

More ideas:
- Tail tables with no ceilings for the last 64 of tile sum (2.9e12 states with 14 13 12 fixed), using the envelope.
- Probability-mass envelope: store only states with visit probability above a threshold, fall back to the network.
- Track the smallest large tile in an anonymous table so that the stage goal can value where the new tile lands.
- Exit values between stages (Hauskrecht): solve a stage with the exit boards weighted by next-stage values.
- 65536: the author's optimum is 8.6%. Our frames and nets have not been measured on it.
- Online exact solve of a cascade (short horizon) at the hand-over between stages.
- u16 values and 2-bit moves on the GPU for the solver; the trainer's tables as u16.
- A rigorous upper bound: anonymous relaxation plus a sup over stage starts, from a two-stage window.
- Exceptions-only play table: a filter with a 16-bit fingerprint and the move for the states where the cheap player is wrong by more than a threshold, about 18.5 bits per exception and nothing per other state, from the exceptions rate that envit prints.
- Don't-care filling before compression (Syzygy): states that a 1-ply or 3-ply search resolves need no stored move.
- Win objective on the GPU with the existing G2048_WINK and a very large K (pure probability up to 1e-4), late tables from scratch on scrambled starts.
- Envelope values as supervised targets, then the fitted network as guide and boundary value: fitted value iteration with an exact multi-step backup (envfit).
- Information relaxation upper bound (Brown, Smith, Sun 2010) in the exact model (inforelax).
- Hash tables with prefetch and huge pages in envit (29 times faster lookups), then partitioned external passes for sets above RAM.
- 16-bit trained tables on the GPU with stochastic rounding: twice the tables in the same 8 GB.
- Static retrieval and minimal perfect hashing (BuRR, ShockHash, PtrHash, SEA 2025) for reach-only policy store compression (RESEARCH.md).
