# The player

One program plays: `runs/player.sh GAMES SEED OUT [POOL]`, configured by `runs/player.conf`. It is a hybrid.
Each layer answers only on the boards it knows; the next layer is asked otherwise; the search always answers.

| order | layer | what it is | where it acts | measured |
|---|---|---|---|---|
| 0 | sq8y | exact table of the final squeeze: tiles under 256 free, larger tiles on listed cells or one move out of them (excursion) | from tile sum 32640 | +0.23 +- 0.13 on the win from the arrival boards (11,058 paired games, 2026-11-17) |
| 1 | uni8q | exact table of the real game, last stage, on 956 arrangements | from tile sum 31744 | 81.93% against 80.20% on the arrival boards |
| 2 | st11j | exact table of the squeeze before the 2048, with the home condition | 28928 to 31232, no 2048 yet | +0.83 +- 0.19 on the win |
| 3 | uni6b | exact table of the real game from 30720 | from 30720 | with uni8q +2.08 +- 0.70 from an empty board |
| 4 | st13c | exact table of the squeeze before the 8192 | 23552 to 25088, no 8192 yet | +0.43 +- 0.19 on the win |
| 5 | st12i | exact table of the squeeze before the 4096 | 26880 to 29184, no 4096 yet | +0.16 +- 0.07 over the table from 27648, which was +0.63 +- 0.19 |
| 5b | st11j relabelled | the same table read on any board with three different parked tiles of 2048 and more, renamed 16384 8192 4096 | from 16384, where no table above answers | +0.54 +- 0.18 on the win from the boards at 22784 (4,058 paired games, 2026-11-16) |
| 6 | 55 frames | older exact tables with fixed large tiles | ends of the squeezes and the last stage | +5.8 at the stage start |
| 6b | --tbx | a frame move that leaves every frame goes to the search | with the frames | with the envelope table +0.26 +- 0.17 on the win (8,192 paired games, 2026-11-16) |
| 7 | envelope table | exact table after the frames | 0.5% of the moves | see 6b |
| 8 | search | 3-ply search with the evaluation below | everywhere else | |
| | evaluation | the network f94 | | |

A table gives the set of moves within 2e-4 of its best one. The search then chooses among them with the network.

Who decides, on 64 games from the 16384 pool (463,000 moves): the five exact tables advise on 35% of the moves,
the frames on 290 moves per game, the envelope table on 0.34%, the search alone on the rest.

Left out, with the measurement: the two-network evaluation (x14 tables for the middle game joined to f94: +0.30 on 2026-11-14 before the exact tables, -0.33 +- 0.56 on the win and -0.28 +- 0.18 on reaching 24064 with them; PLAYER_NET selects it); 4-ply search (+0.15 to +0.55 at 12 times the time; set PLAYER_PLY=4); the table
before the 16384 (-0.87 +- 0.57 plain, -1.65 +- 0.59 with a wrong home condition); the "tile made" table before
the 2048 (-4 points, THEORY 9.25); hand rules and priced technique terms (five rules lost, THEORY 9.8, 9.14); a
softer list (-0.49 +- 0.24, THEORY 9.4 note); the anonymous table (-0.19); stage tables with invented win rules.

Changed on 2026-11-17 05:45 (the user's rule: keep every measured positive change and test the stack): st11k replaces
st11j in the 2048 stage and uni6x replaces uni6b, both tables with one-move excursions. Measured as a stack against
the player from the 16384 pool, 8,192 paired games: reach 30720 +0.17 +- 0.11, reach 31744 +0.38 +- 0.22, win +0.22
+- 0.28. Each alone: st11k win +0.21 +- 0.19, uni6x win +0.07 +- 0.24. The win is positive in all three tests and
under 1.5 errors in each; the reach measures are at 1.5 to 1.9 errors. st11j stays as the relabelled layer.

Headline of this player (2026-11-17): 75.26% and 75.98% luck-adjusted from an empty board on seeds 20261113 and 20261114
(8,192 games). Paired against the configuration of 2026-11-16 14:05 (runs/player_1116.conf) on the same seeds: win
+0.63 +- 0.31, reach 30720 +0.55 +- 0.15. A bug of the first hours (the relabelled layer answered before the 16384
existed, -1.68 +- 0.21 on reaching 16896) is fixed by UMASKRELTOP=14.

Also left out on 2026-11-16: the relabelled st11j before the 16384 (-0.96 +- 0.20 on reaching the 16384: the 7 frames
there are better); the relabelled st11j in place of st13c and st12i (-0.94 +- 0.47: it loses the 4096 stage, where
the new 2048 may merge with the parked one anywhere); the chain of six "tile in its place" units in the last stage
(-6.62 +- 0.78: a unit that counts "made elsewhere" as lost takes deadly risks).

Ablations: `PLAYER_DROP="tbx env"`, `PLAYER_DROP="st13c"`, `PLAYER_DROP="rel_st11j"` and so on; `PLAYER_NET=file` for another network.

History: from 2026-11-15 to 2026-11-16 10:30 the measured runs used f94 alone with the tables and the frames. The
hybrid network, --tbx and the envelope table, kept since 2026-11-14, were not in those runs. player.sh puts every
kept layer in one place so that this cannot happen again.

Search depth and line proposers (networks agent, 2026-11-17 evening; not in player.conf, the test in the whole player
is running). Measured on the network alone from the 31744 arrival boards, three seeds, 11,058 pairs, base 74.59%:
the merging-line proposer `--combo 3 --cwhen 2` +0.44 +- 0.10 at 3.3 times the search time; a 4-ply search only on
full boards (`--plyempty 0:4`) +0.36 +- 0.07 at 1.3 times; at one or no empty cell (`--plyempty 0:4,1:4`) +0.84 +- 0.09
at 2.8 times; at two or fewer +1.10 +- 0.10 at 5.8 times. The proposer on top of the 4-ply search loses 0.36 +- 0.10,
and the drop combination as a fixed line (`--lines abA`) is flat (+0.01 +- 0.08). Depth on jammed boards supersedes the
proposer for now. The proposer code and `--lines` stay in luck.rs: they are positive next to a 3-ply search, and a line
longer than the deeper search sees has not been tried. `PLAYER_BIN=file` runs player.sh with another build of luck, so
that a paired test keeps one binary while the source changes.

Candidate for the search depth (networks agent, 2026-11-18 00:40; not in player.conf): `--plyempty 0:5,1:5 --cprob 0.2`,
a 5-ply search on boards with one or no empty cell, pruned under a path probability of 0.2. Network alone from the 31744
arrival boards, three seeds, 11,058 pairs: +1.14 +- 0.10 (74.59% to 75.73%) for 2.5 times the network values of the base
(3.2 times its CPU). The 4-ply rule `--plyempty 0:4,1:4` gives +0.84 +- 0.09 for 2.2 times the values (2.7 times the CPU).
In the whole player the 4-ply rule is being measured (seed 21: -0.75 +- 0.57, three more seeds running); the pruned
5-ply rule runs on the CPU only until --gpuflight takes pruned searches.
Update 01:22: two stronger candidates on the same test: `--plyempty 0:6,1:6 --cprob 0.2` +1.30 +- 0.10 for 3.0 times the
values of the base (3.8 times its CPU), and `--plyempty 0:5,1:5,2:5 --cprob 0.2` +1.52 +- 0.10 for 4.0 times the values
(5.5 times the CPU). Pruned arms with no empty-cell gate are running.
Update 02:22: the sweep is flat beyond `--plyempty 0:5,1:5,2:5 --cprob 0.2` (+1.52 +- 0.10 at 4.0 times the values): 6-ply at
two or fewer +1.56 +- 0.11 at 4.7 times, 5-ply on every board at 0.2 +1.52 +- 0.11 at 5.2 times. Cheaper points:
`--plyempty 0:6,1:6 --cprob 0.2` +1.30 at 3.0 times, `--plyempty 0:5,1:5 --cprob 0.2` +1.14 at 2.5 times. A pruned search is
not reproducible byte for byte across thread counts and does not run through --gpuflight yet. In the whole player the
4-ply rule stands at -0.61 +- 0.41 after two seeds (21 and 22); nothing goes into player.conf.
Decision 04:06 (2026-11-18): the depth rule `--plyempty 0:4,1:4` is NOT in the player. Whole player from the 16384 boards, four
seeds, 14,400 pairs, both luck columns: 77.12% +- 0.23 unchanged against 76.84% +- 0.22 with the rule, paired -0.27 +- 0.29.
The pruned rules (candidates above) were measured on the network alone only; the pruning was made reproducible by the speed
agent at 03:30 (runs/speed_apply_cprobkey.py) and their gains are being measured again with it.
