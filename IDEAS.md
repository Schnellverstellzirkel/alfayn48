# 100 ideas for the 2048 project (2026-11-14, written with every job stopped)

Level: 71.76% from an empty board, flat since 2026-11-12. Record: 87.67%.
Nothing here was tested tonight. The user asked for thinking only. Every size and gain below is an estimate
until a count or a run confirms it. Odds are my own.

## What I got wrong, in one page

1. I closed the free-tile tables on a byte count that assumed every layer stays on disk. It does not.
   A move adds 2 or 4 to the tile sum. So the values of one tile sum depend only on the next two tile sums.
   A solve can stream: three layers on disk at a time, and only the moves are kept.
   My 1.7 TB for free11-512 was 1.7e12 positions times one byte for all layers at once.
   Streamed, the estimate is 60 to 180 GB of working space and 5 to 70 GB kept. The disk has 288 GB free.
2. I never combined my own measurements. They were all in the journal:
   moves compress to 0.32 bits per position with filling (polstat, 11-13),
   the positions that carry the play are 0.13 to 1.35% of all positions (minimass, 11-13),
   a static function stores a move in 2.25 bits with no key (sf.rs, 11-12),
   the solver runs at 2.4e7 positions per second on 7 cores (tb.rs, 11-12).
   Together they say the record's most used table fits on this machine.
3. I left a 14-point contradiction open and closed the line on a guess. My frozen "layered" formation gives
   0.44 for the 512. The author's table of the same name gives 86%. I wrote "his tiles must be able to move"
   and stopped. Tonight's reading of the manual shows my "T" was the wrong shape as well. His T is "2422":
   the ten free cells form the T, and the six large tiles sit in the corners.
4. I chose the frames from the placements our network plays. The network plays the row of four, which the
   tablebase community calls hard to use. So the frames inherited the network's habit. The good formations
   never appeared in the traces, so no frame was built for them.
5. I measured how often we die and never read how. Tonight I read eight lost games board by board.
   In six of them the two large lines were in perfect order at the death. The network dies with a perfect chain
   and a jammed working area of eight cells. It never spends the order of the large tiles to make room.
   The exact table does: it moves the 2048 down in 83% of its games. Eight games are a sample, a count over
   the 488 lost games is idea 61.
6. Where the 16 points to the record are (from numbers already measured):
   the record reaches tile sum 30720 in about 99.9% of its games and wins the stretch after it in 87.6%.
   We reach 30720 in about 92.3% and win the stretch after it in about 77%.
   So about 6 points are lost before 30720, at the crossings, where perfect play almost never dies.
   About 10 points are lost after it.

## The plan these ideas lead to (ranked first)

Two exact tables with free large tiles, solved by streaming on this machine, plus a small hand-over table.

- T1 = free11-512: five anonymous large tiles, eleven cells, build a 512. 1.7e12 positions up to symmetry.
  It covers the last 512 of tile sum before the crossings 16384, 24576, 28672, 30720, 31744 and the first
  rung after 31744. Our deaths inside its domain are about 7 points of games.
- T2 = free10-512: six anonymous large tiles, ten cells, build the last 512. 5.6e11 positions up to symmetry.
  It covers tile sums 32256 to 32768, where we lose about 19% of the games that get there and perfect play
  loses about 11%.
- T3 = hand-over tables: after a target is made, two labelled tiles must meet. A few 1e10 positions.

Odds, as estimates: T2 alone adds 2 points or more: 55%. T1 alone adds 3 points or more: 50%.
Both with T3 reach 78%: 45%. Reach 82%: 25%. Work: two to three weeks of code and machine time.
No new hardware. The first step costs minutes of CPU: exact counts per layer (idea 21) and the 2422 table
with its mirror images (idea 7).

## A. Exact tables: which ones, where they play (1 to 15)

1. T1 as above. One table serves six stretches of the game because large tiles are anonymous (Relabel.lean).
2. T2 as above. Smaller than T1 and aimed at the largest single loss. Build it first.
3. T3: label only the two tiles that must merge next and the partner after them. About 2.4e10 positions.
4. Dispatcher: use the least constrained table that holds the board. Outside every table the network plays.
5. Dry-run chain before the large solves: free7-32, free8-64, free9-128. Minutes each. They test the code
   and already play the last 128 of tile sum exactly.
6. free10-256 with the 512 as a sixth block: the rung 32256 to 32512 alone, as a check of T2's first half.
7. Solve the 2422 formation (the real T) and 442 with their mirror images joined by symmetry. 3.5e9 positions,
   nine minutes. If it gives 86 to 89% the contradiction is resolved, and a table of minutes plays the last 512.
8. Survey all 1,001 placements of six locked tiles by exact solve. It ranks formations without the network.
9. Frames rebuilt on the best formations of idea 8 in place of the network's habits.
10. Partly locked classes (the author's "f" suffix: one free large tile, the others fixed). Far smaller than free.
    Measure in the wind tunnel how much value one free tile keeps.
11. free12-512 for the crossings with four large tiles (8192 level). Count it first. Likely an envelope table.
12. free11-256: five tiles of 256 and more. A third the size of T1, and its domain is 16% of the game.
13. Rank every table class by (our deaths inside its domain) per position. Needs only the death logs.
14. Stage 30720 to 31744 (four large tiles, build a 1024) is too large to solve whole. Idea 44 covers it.
15. Tables that end on a tile-sum goal in place of a tile goal, so that two tables chain with no search.

## B. Storage and compression (16 to 40)

16. Stream the solve. Keep three layers. Delete a layer when the layer two below it is done.
17. Keep moves only. Two bits before compression.
18. Never write afterstate values. Compute them per placement when the max pass needs them.
19. Spawns do not move large tiles. So the afterstate pass of one placement reads only that placement.
    A placement of one layer is about 1e7 to 1e8 positions and fits in RAM.
20. Symmetry by placement: 546 placement classes for five tiles in place of 4,368.
21. Exact size of every layer and placement by polynomial multiplication (one generating function per cell).
    Seconds. It replaces my guess of the peak layer (3e10) by a number.
22. 16-bit values with unbiased rounding for the working layers. Error after 300 layers about 1e-4.
23. 12-bit packing if the peak layer is too large for three layers at 16 bits.
24. Order the digits of the index so that cells far from the chain are the low digits. Neighbours in the file
    then have close values and the layer compresses in transit (zstd on deltas). Estimate: 2 to 3 times.
25. Drop positions of value 0 from a layer and keep a bitmap. Large saving in T2 where most positions are lost.
26. Don't-care filling before compression: one legal move, all moves within 1e-4, value under a floor,
    or never reached from a stage start. These positions cost nothing.
27. Predict the move with a fixed rule and code only the misses. The rule agreed on 67% and a tree on 73%.
28. Predict the move with the network at 1-ply. It agreed on 85% of positions. Entropy about 0.7 bits.
29. Exceptions-only table: store a position only where the predictor's move loses more than 1e-3.
    On 11-13 that was 13% of positions and 3% of the mass.
30. Mass envelope: after the solve, one forward pass with the optimal moves gives the visit mass of every
    position. Keep positions above 1e-8. The wind tunnel says 0.13 to 1.35% of all positions.
31. Static function for the kept moves: 2.25 bits per position, no key. Add a 4-bit fingerprint to know when
    the board has left the set.
32. Compressed static function: the cost falls to the entropy of the move given the predictor.
33. Placements that carry no mass under optimal play are not stored at all. Likely most of the 546.
34. Solve first with a tight limit on the sum of small tiles (ten times fewer positions). The certificate of
    idea 54 says what the limit costs. Enlarge it only if the cost shows.
35. Value floor during the solve: positions under a floor count as 0 and leave the layer. The author uses
    80% for 16384-level tables and 40% for 32768-level tables.
36. One table file per placement and per band of tile sum, memory mapped. Play reads one position per move.
    No RAM needed at play time.
37. Checkpoint every 32nd value layer in compressed form. A killed solve restarts from there.
38. The working layers can sit on the system disk if the data disk is short. That is the user's decision.
39. Large tiles as one code in the stored board. Their order is stored only when a merge can reach them.
40. Total writes of one T1 solve: about 3.4 TB at 16 bits. The disk is rated for 600 TB. Fine, and to be logged.

## C. The solver (41 to 55)

41. Two passes per layer: afterstate values inside a placement, then the maximum over four moves across
    placements. The second pass loads the few placements that a move can reach.
42. Rank a content inside its layer with two half tables (meet in the middle on the tile sum). No keys, no search.
43. Row move tables with one code for a large tile, as in the play kernel.
44. Classes too large for a whole solve (free11-1k, free12-2k): bounded real-time dynamic programming.
    Upper bound from a smaller exact class, lower bound from the chained tables T1, T2. It visits only what counts.
45. Order the placements so that the max pass reuses what is in RAM (the transition graph is small).
46. The solver checks a pause file between placements and sleeps with its memory released.
    The user takes the machine back at once and nothing is lost.
47. Low priority and a core limit by default, full speed only when asked.
48. GPU kernel for the afterstate pass, used only when the user does not need the GPU. The CPU plan stands alone.
49. Verification as before: random positions against a direct recursion, and small classes against blk and minifree.
50. Huge pages and batched prefetch for the half tables and the loaded placements.
51. The forward pass (idea 30) also prints which placements optimal play uses at which tile sum.
    That is the optimal formation cycle, read from the table.
52. A probe mode: exact value of any real board from a table. The value of a table on our arrival boards predicts
    its win rate before a single game (this held for every frame so far).
53. Solve T2 in probability mode only. Score mode doubled the work for nothing in the frames.
54. Two certificates per solve: outside worth 0 and outside worth 1. Their difference bounds every pruning.
55. If one layer exceeds the disk, split it by placement halves and recompute afterstates twice. Time for space.

## D. How the game is won and lost: reading play (56 to 72)

56. A written theory of the game in one page, kept current: squeezes, formations, mobility, hand-overs.
57. The game is a row of squeezes. Before each new large tile the board must hold the whole chain in order
    with one to three spare cells. 1.7% of the boards, 66% of the deaths.
58. Mobility: count the moves that displace no large tile. Hypothesis: a death is mobility falling from 1 to 0.
59. Working area: with two lines kept rigid the network works in 8 cells. The 2422 formation works in 10.
60. Spending order: how often a player moves a large tile by choice. Expected: network near 0, table 83% of games.
61. Census of the 488 lost traced games by mechanism: chain intact and area jammed, forced displacement in the
    last four moves, chain broken earlier, overdue with a full chain, small tile locked between larger ones.
62. Blunder album: for 50 deaths, the last board where the exact value was above one half, the move played,
    the best move. Read by eye, then name the patterns.
63. Table against network on the same boards: classify each difference by what the table's move does.
64. The conditions of the 2048-down move in the level 9 frame, as a small decision tree.
65. Locked small tile (a 16 between two 8s in a full row): frequency 20 moves before a death, in wins and losses.
66. The 4-spawn: share of deaths where a 4 fell in the last three moves where a 2 would have lived.
67. Death by rung and by mechanism together (512, 256, 128, 64, last 32 moves).
68. The same census for the crossing at 30720 (runs/entrydeaths.py has the boards).
69. What the bad 15% of arrivals at 31744 did wrong 100 moves earlier, by reading 20 of them.
70. A glossary of the named formations (L3, 442, t, LL, 4431, 444) with their free cells and what each is for.
71. One endgame of the record program read move by move from its published replays (reading only).
72. Distil the optimal moves of T2 into rules. Where the rules fail is the technique that needs a table.

## E. Teaching the network the technique (73 to 84)

73. Fit the late tables on exact table values of the positions optimal play visits. Supervised, exact targets.
74. Restart pool made of boards sampled from optimal play (forward pass of T2), in place of scrambled boards.
75. Tables chosen by formation class of the large tiles as well as by tile sum.
76. One code for all tiles of 4096 and more inside the late tuples. The technique then carries across stages.
77. A 7-tuple with 13 values per cell in the last stage (63 M entries).
78. Imitation on disagreement: play the network, label the visited boards with the table's move, train on those.
79. Give back the tables of the bands that exact tables now play to the middle game and its crossings.
80. Exact frame values as targets at frame entries, in win-probability units (needs the win objective).
81. Distil the 4-ply search into the tables (every board of a 4-ply game has a 4-ply value).
82. Late tables from scratch on formations of optimal play. The small model reached 0.92 to 0.95 of the
    optimum from scratch and stayed locked when fine-tuned.
83. Mean of two independent late networks at the leaves (first test level with one network).
84. A network only for hand-over boards (cascade phase), if T3 proves too large.

## F. Search (85 to 90)

85. Inside a table no search: one read per move. Search only between tables.
86. Hand-over search with the goal "these two tiles merge", depth 6 to 8, on a nearly empty board.
87. Anonymous table value first, network value as the tie-break among moves within 1e-3. The table gives the
    odds and the network keeps the chain order.
88. Deeper search only where mobility is 0 or 1.
89. Star2 pruning with bounds 0 and 1 in win-probability units.
90. Deeper merge chains when the goal tile is pending and few cells are empty (the author's rule).

## G. Mathematics that reduces the problem (91 to 97)

91. Streaming lemma: the game graph is graded by tile sum and a spawn keeps the placement. This is the
    theorem behind ideas 16 and 19, and it sets the memory bound of the solver.
92. Anonymity with its exact domain: until which event a table with anonymous tiles gives the true value.
93. Pruning sandwich: the solve with the outside worth 0 is a lower bound, with the outside worth 1 an upper
    bound. A pruned table then carries a proved error.
94. Hand-over inequality: real value at least the sum over exits of (exit probability times cascade value).
    One forward pass turns a chain of tables into a proved lower bound of the win rate.
95. Exact layer sizes by generating functions, with the stabilisers of symmetric placements (Burnside).
96. Squeeze values of small regions: exact chance to build 2^k in a region with j spare cells, for all regions
    of up to ten cells. It says why 2422 beats 442 and which formation to aim for.
97. Classification of formations by the number of directions that never displace a large tile.

## H. Method (98 to 100)

98. A line is closed only with the assumption that closed it written down, and one cheaper design that would
    reopen it. The 1.7 TB count failed this rule.
99. A contradiction with a published number is an open problem. It is never closed by a guess.
100. Before any statistic on a stage, read 20 of its lost games board by board and write what happened.

## Added on 2026-11-15 (after the first night of exact solving)

101. Variable chain threshold in one solve: G as a function of the total tile sum (6 while the 512 is built, 8
     after). The family 14 13 12 11 10 with 11 free cells then has 6^11 contents in place of 8^11, and it is
     85% of the states of the last stage. Regime changes happen only at spawns, so only pass A needs a slow path.
102. "The anonymous optimum proposes, the labelled solve disposes": add to the list every arrangement seen in
     games guided by an anonymous table, let the exact labelled values decide which ones are sound.
103. Judge a list by the exact value of the arrival boards (calibrated on 2026-11-15), and keep play tests for
     the final check.
104. One solve from 24576 at G = 6 (6.6e11 states) covers three large merges and the whole endgame with no
     hand-over. From 28672: 1.2e11.
105. A certified bracket of the optimum on given boards: the labelled solve from below, the anonymous
     relaxation from above. On the last 128 it is 0.884 to 0.888.
106. Entry values of a G = 8 last-stage table as the terminal of a G = 6 solve of the earlier stages.
107. Lists by rule: every arrangement in which the chain follows a self-avoiding path, or two parallel lines.
     Affordable at G = 6 where the contents are small.
