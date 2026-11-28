# How the game is won and lost (working theory, kept current)

Started 2026-11-15. Every number here is measured and has a journal entry of that date unless marked as a guess.
Tile values are written as exponents: 14 is the 16384, 9 is the 512, 1 is the 2.

## 1. The shape of the game

A move adds one tile, a 2 or a 4. Merges keep the tile sum. So the tile sum counts the moves, and a board with tile
sum s holds at least as many tiles as s has binary digits set.

Making a new large tile needs the whole chain below it on the board at once. To make the 32768 the board must hold
14 13 12 ... 2 1 and one more 1: 15 tiles in 16 cells. That is the squeeze. Every large merge is such a squeeze, and
the later ones are tighter because the large tiles already made take cells.

The last stage starts at tile sum 31744 with 14 13 12 11 10 on the board. It is a ladder of rungs: build the 512 in
11 cells, the 256 in 10, the 128 in 9, the 64 in 8, and so on. Each rung ends with its own small squeeze.

## 2. Where games are lost (f94 at 3-ply, 1,848 traced games from the arrival boards at 31744)

| tile being built at the death | deaths | share of the games alive then |
|---|---|---|
| 1024 (arrived late) | 46 | 2.5% |
| 512 | 84 | 4.7% |
| 256 | 83 | 4.8% |
| 128 | 82 | 5.0% |
| 64 | 17 | 1.1% |
| 32 | 10 | 0.7% |
| 16, 8, 4, 2 (the last squeeze) | 166 | 11.3% |

About 60% of the deaths in a rung happen overdue: the tile sum has passed the point where the tile should exist.

The last squeeze costs 11% for any player. Exact solves put the best possible result from the 128 just made between
0.884 and 0.888 on our boards. We win 0.875 from there. So the end is not where we lose.

The rungs of the 512, 256 and 128 cost 14.5% of the games (6.7% with the 55 frames). The exact tables say most of
that is avoidable.

From the 16384 pool the same player also loses 9.8% of the games before tile sum 31744, at the large merges
(1.8%, 2.4%, 2.4%, 3.2% in the four bands).

## 3. Order of the large tiles: the label problem

A table that treats the large tiles as blocks without names (anonymous) is an upper bound. Played, it gains 2.1 points
up to tile sum 32766 and loses them in the last step (87.25% against 89.65%). It moves large tiles for a small gain in
the chance to build the next tile, and the final cascade then finds the chain out of order.

A table that keeps the names of the chain tiles and allows only a listed set of arrangements is a lower bound of the
real game. Played, it converts (+0.60 +- 0.58 for the last 128 alone).

Our player uses about 60 arrangements of the chain tiles at any level. Perfect play with names needs a few dozen more.
With 1,595 arrangements allowed the table visited 109, and 34 of them were new.

A third fact, learned the hard way at 03:00: a table for a stage that is not the last one must also protect the
tiles that survive its cascade. Two tables whose win was "the second 256 next to the first, in any arrangement seen
in play" took the win rate from the 16384 pool from 75% to 40% and 24%. They walked into the scattered
arrangements of dying games, because nothing in their goal said that the 16384 should stay in its corner. The
rule now: the survivors of the cascade must stand as in one of the home arrangements, and the winning move must
leave them in place. At the very end of the game there are no survivors and any finish is good: real play finishes
with slides and broken lines, and a rule that asks for a clean cascade there loses 35 points of exact value.

So the order of the large tiles has a price and a use. Mid-game it is capital to protect. In the last cascade it is
capital to spend.

## 4. Techniques, named from exact tables and from reading games

- **No single lesson inside the last 256.** Judged by the exact table, our player's moves while it builds the 128
  cost 13.4 wins over 76,588 moves. Only 48 moves cost more than 0.03 each. The last move before a death costs
  nothing: the board was lost before. The loss is many slightly wrong moves, which is what an exact table removes.
- **Finish toward the chain.** When the last pair of a rung merges, the move must put the new tile next to its twin.
  `14 13 12 11 / 10 9 8 7 / 1 3 6 6 / . 2 1 2`: right puts the 128 under the 128, left puts it one cell away. Our
  player goes the wrong way in about 1% of the games.
- **The entry cell.** The next chain tile can only go on one cell, the free neighbour of the small end of the chain.
  A small tile that lands there blocks the cascade until it is merged away.
- **Forced move.** When only one or two moves are legal, the working tiles are pushed away from the entry cell and
  a spawn takes it. Seen in three of the four rung deaths read on 2026-11-15.
- **Locked small tile.** Two equal tiles with a larger one between them (`4 5 4` in a full line).
- **Wrong end.** One game merged its two 32s at the far end of the second line, three cells from the 64.
- **Freedom as insurance.** In the exact tables the gain of a larger arrangement list sits on boards where the best
  move itself moves no chain tile (2,608 of 2,685 boards with a gain above 0.02). The extra arrangements are used
  later, after a bad spawn.
- **Breaking the line at the end.** Our player breaks the line of the four largest tiles on purpose in 945 of 1,848
  games, at a median tile sum of 32770, as the finishing move. Those games are lost in 14% against 39% for the others.
- **The 2048 two rows down.** The most used new arrangement of the table player: `14 13 12 . / 10 9 8 . / 7 . 11 .`.

## 5. The exact object: the real game on a list of arrangements (blku)

Stage tables with an invented goal ("the second 256 next to the first") are sound only as the last table of the
game. For earlier stages they wreck the play: their strict world forbids what real play does next, their values
fall far under the real ones, and their best move is a desperate one.

What works is the real game itself, restricted to a list of arrangements of the chain (every tile of 2^G and
more, with its real merges, doubled tiles included). A move out of the list is worth 0, two 1024s in the final
cascade are worth 1 (99.96% of real games win from there). The value is the exact chance to make the 32768 for a
player who stays in the list. It is calibrated: boards valued 0.61, 0.79, 0.83 are won in 64.6%, 78.9%, 83.3%.

| solve | arrangements | states | time (7 cores) | exact value of the arrival boards at 31744 | played |
|---|---|---|---|---|---|
| G = 8, from 31744, our own play | 302 | 2.2e11 | 54 min | 0.8062 | 81.20% |
| G = 7, from 31744, our own play | 475 | 5.9e10 | 19 min | 0.7983 | |
| G = 6, from 30720, our own play | 1,475 | 4.6e10 | 16 min | 0.7873 (0.7685 at 30720) | 80.06% |
| f94 at 3-ply, no table | | | | | 75.39% |
| f94 with the 55 frames (97 GB, two days) | | | | | 80.20% |

The table player leaves its list in 0.6% of the games. So the limit of 0.806 is the optimum on our own
arrangements. The record's free tables give about 0.876 for the same stretch from 30720: the 7 points between are
arrangements our play never visits. The search for them is the open work (rings of neighbours, the arrangements of
the anonymous optimum, judged by the exact value on the arrival boards).

Where our player's moves lose value in the last stage, in the exact model (regret per 100 games): building the
512: 6.1, the 256: 7.0, the late 1024: 1.9, the 128: 1.1, everything after: 2.3. Most large errors are quiet moves
where both our move and the best one leave the large tiles in place.

## 6. Earlier table families (kept for the record)


A table (G, K): the K tiles of 2^G and more are the chain, with names. The other cells hold smaller tiles. A win is
the next tile 2^G made next to the chain, with the survivors of the cascade at home. The survivors are relabelled in
order above the gap where the cascade stops, so one table serves every stage with the same K and the same number of
consumed tiles.

| table | free cells | contents | what it covers |
|---|---|---|---|
| (7, 8) | 8 | 5.8e6 | last 128 of the game |
| (8, 7) | 9 | 1.3e8 | last 256 of the game |
| (7, 7) | 9 | 4.0e7 | rung ends of the last stage, last 128 before each large merge |
| (8, 6) | 10 | 1.1e9 | the 256 rung, the end of the 512 rung, last 256 before each large merge |
| (9, 6) | 10 | 3.5e9 | the last 512 of the game |
| (9, 5) | 11 | 3.1e10 | the 512 rung, last 512 before each large merge |

Thirty moves before a death the board is in the domain of (8, 6) or (8, 7) in 88% of the lost games from the
16384 pool, and in the domain of (9, 5) or (9, 6) in 93%.

## 7. Technique and gambit book, on the model of a chess engine (2026-11-15)

The parts of a chess engine and what they are here:

| chess engine | here | state |
|---|---|---|
| endgame tablebase | the real game solved exactly on listed arrangements (blku): uni8q from 31744, uni6b from 30720 | in the player, +2.08 +- 0.70 from an empty board |
| tablebase extended backward | the same solve started earlier: uni6c from 28672, uni6e from 26624 | uni6c solved (0.7551 at 28672), play test queued; uni6e queued |
| gambits (a large tile leaves its cell for a gain) | three, below | the network already plays them; the table plays them where it reaches |
| evaluation terms (priced technique) | 14 terms priced on exact move values | fail as a blunder check, not in the player |
| hand rules | four, below | all lose against the network, not in the player |
| opening book | the formation to aim for at the start of a stage | laboratory running |

Boards are written in the frame with the 16384 in the top left corner and the 8192 next to it.

### Gambits (measured on 1,848 network games against the exact table, tile sum under 32764)

**Second-row slide.** `14 13 12 11 / 10 9 8 . / 1 3 2 . / 1 . . .`, move right: `14 13 12 11 / . 10 9 8 / . 1 3 2 / . . . 1`.
The 1024 leaves its cell under the 16384 and the whole work zone moves one column right. Worth 0.859 against 0.831
for the best quiet move. The network plays it 958 times where the table agrees, declines it 63 times (0.12 wins
per 100 games), plays it wrongly 16 times (0.01).

**2048 drop.** `14 13 12 11 / 10 9 8 7 / 4 5 4 1 / 1 3 2 1`: the board is full and the only merge is the two 2s at
the bottom of the right column. Down: `14 13 12 . / 10 9 8 11 / 4 5 4 7 / 1 3 2 2`, worth 0.284. Up keeps the
formation and is worth 0.059. Reason: after up the new tile lands in the one free cell, the bottom corner, and the
board is full with no pair. After down the bottom row holds a pair and the new tile lands in the top corner. The
network plays it 96 times where the table agrees and declines it 88 times (0.27 wins per 100 games).

**Corner drop.** `14 13 12 11 / 10 9 8 7 / 2 4 5 2 / 2 3 2 1`: the same on the left column. Down:
`. 13 12 11 / 14 9 8 7 / 10 4 5 2 / 3 3 2 1`, worth 0.416. Up is worth 0: the new tile fills the last cell and the
board is dead. The network plays it 110 times where the table agrees, declines it 6 times (0.03), and plays it 95
times where a quiet move was better, at a mean cost of 0.011 (0.06).

**Row drop (forced, not a choice).** `14 13 12 11 / 10 9 8 7 / 1 2 3 1 / . . . .`: three full rows with no pair
over an empty row. Down is the only legal move and the board is worth 0.22.

All gambit decisions together cost the network 0.72 of the 13.07 wins per 100 games it loses in the last stage.
12.35 are lost on quiet moves, where both the network's move and the best move leave the large tiles in place.

### Quiet moves: where the loss is

Largest classes of disagreement (wins per 100 games): network left and table right, both merging a small pair,
1.66; network right and table left 0.91; network left and table up 0.67; network up and table right 0.56; network
right and table up 0.52. The two moves usually make the same small merge and differ in which side of the work zone
the free cells open.

Example: `14 13 12 11 / 10 9 7 6 / 4 4 5 2 / 1 3 2 1`. Both moves merge the 16s. Right gives `. 5 5 2` in the
third row (0.284), left gives `5 5 2 .` (0.174).

### Hand rules tested as code against the exact values (all fail)

| rule | boards where it fires | times the network breaks it | effect of overruling the network, wins per 100 games |
|---|---|---|---|
| never leave the only free cell next to the small end of the chain | 8,714 | 3,356 | -34.1 |
| a merge that makes a twin must put it next to its twin | 37,126 | 3,105 | -0.95 |
| a move that leaves the board full must leave a pair | 16,518 | 1,152 | -1.25 |
| the 14 priced terms as a blunder check, any margin | | | negative |

The effect is counted with the best move the rule allows, so the real effect would be worse. The table does not
follow rules of this kind. It calculates. The executable form of the technique is the table, so the work is to
make the table cover more of the game.

### Sizes of the solve by starting tile sum (G = 6, our arrangements seen 10 times or more)

| start | arrangements | states | largest layer of one family |
|---|---|---|---|
| 28672 (uni6c) | 1,961 | 1.18e11 | 3.4 GB |
| 28160 | 2,117 | 1.21e11 | 3.4 GB |
| 27648 | 2,227 | 1.30e11 | 3.4 GB |
| 26624 (uni6e) | 2,386 | 1.71e11 | 3.4 GB |
| 24576 | 3,094 | 7.17e11 | 35 GB |
| 16384 | 5,459 | 2.73e12 | 35 GB |

The cost is in the boards just after a large merge (few large tiles, many free cells), where nobody dies. The
squeeze before each large merge is cheap. So the plan is one solve per squeeze, with the boards just after the
merge as the end of the solve.

## 8. The squeezes before the large merges (2026-11-15 afternoon)

Before each large merge the board must hold the whole chain under the large tiles: 13 or 14 tiles in 16 cells.
The network's games die there. From an empty board, f94 alone at 3-ply loses 2.1% of the games before the 16384,
2.05% at the squeeze before the 8192, about 2% before the 4096, 3.1% before the 2048 and 3.2% before the 1024.
The record's player loses 0.1% before 30720 in total.

The solver can end when a chosen large tile is made (`blku --target V`, the larger tiles are walls). One solve per
squeeze is cheap, because the costly boards are the near-empty ones just after a merge and nobody dies there.
The cascade shortcut (`--dup`: two tiles of the same value with every larger one of the stage present once count
as won) is sound: in real games the 8192 is then made in 99.95%.

| squeeze | exact value on our list, clean start | average over the real starts | the network alone |
|---|---|---|---|
| before the 16384 (from 15360) | 0.9933 | 0.9851 | 98.03% |
| before the 8192 (from 23552) | 0.9938 | 0.9883 | 98.32% |
| before the 4096 (from 27648) | 0.9932 | 0.9870 | 97.98% |
| before the 2048 (from 30208) | 0.9906 | 0.9859 | 96.86% |

How a squeeze is lost, read on the board:

- **Merging up into the second row.** `14 12 11 10 / 4 7 5 3 / 2 4 3 3 / . . . 1`: left and right are worth 0.987,
  up is worth 0.904. Up merges the two 8s into the second row, which becomes `4 7 5 4`: a 16 at each end of the
  row that carries the chain. The network played up and the value fell to 0.58 in three moves.
- **The loss is spread.** Along a clean game the value stays between 0.990 and 0.995 and reaches 1 only in the last
  20 moves. Each rung of the squeeze costs 0.1 to 0.3%.
- **Leaving the list is not death.** The same game left the list (value 0 in the model) and made the 8192 in
  reality. Real play has escapes that a list of usual arrangements forbids.
- **The cap on small tiles.** A solve cuts the boards whose tiles under 64 sum to more than twice `--hcap`. With
  the cap at 56, 58% of the real games pass above it during this squeeze (22% in the last stage, 12% for the cap of
  160 at G = 8). With the cap at 80 the clean board is worth 0.9938 against 0.9922.

- **The loose board.** Read on 970,000 boards of each player through the squeeze before the 8192 (same starts):
  the table keeps half a cell more free at every tile sum (2.3 empty cells on average against 1.8). Its board is
  full on 7.3% of the moves against 15.4% for the network, and has three free cells or more on 42.6% against
  28.7%. The count of tiles of 8 or less is the same (6.1 against 6.3), so the difference is in the middle tiles:
  the table merges its 16s to 256s sooner. Its second row is full and out of order on 15.0% of the boards against
  19.8%.
- **A softer list plays worse.** Counting a move out of the list as worth 0.85 (real games that leave the list
  still make the large tile in 86 to 92%) lifts the model's value to 0.9964 and loses 0.49 +- 0.24 in play against
  the strict table. The strict table's fear of the exit is what makes it careful.

In play (three tests, 7,128 paired games): the table of the squeeze before the 8192 brings 0.58 +- 0.19 more games
through the squeeze, and alone it shows nothing on the win (-0.07 +- 0.28): in the runs without tables for the
next squeezes the gain is gone by 30720. First test, 3,072 games from the 16384 pool: 0.65 +- 0.29
more games through the squeeze and the win rate does not follow (-0.13 +- 0.43). Open: noise of the last stage,
or a table that stops caring once the 8192 is certain leaves a worse board behind.

## 9. Theory from exact small models (2026-11-15 evening)

Method: solve a small model of the game exactly, then ask it questions about positions, one feature changed at a
time. Two models. (a) `ministrip`: a small board with a chosen set of moves. An area under full rows of large tiles
is such a board with up pressing against the large tiles and down forbidden, because down drags them. (b) `blku`
with the tile to build as the threshold: every smaller tile is free, only the large tiles are restricted to a
chosen set of arrangements. Boards of the strip are written as two rows, the first row is the one against the
large tiles.

### 9.1 The 4 is the whole difficulty

| board, target | 10% of 4s (the game) | no 4s | only 4s | 30% of 4s |
|---|---|---|---|---|
| 2 by 4 strip, build the 128 (one spare cell) | 79.47% | 99.999% | 99.999% | 56.6% |
| 2 by 4 strip, build the 64 (two spare cells) | 99.31% | 99.999% | 99.999% | 95.8% |
| 3 by 3, three moves, build the 256 | 91.97% | 99.85% | 99.85% | 77.3% |

With one kind of new tile the board is a clean binary counter and nothing goes wrong. The mix is what kills. In
best play a 4 costs 4 points of win chance when two or more loose 2s stand on the board, and 1 point or less when
one or none does. A 4 landing in the feeder row costs 2.0 points on average, in the register row 0.4.
Tactic: the number of loose 2s on the board is the exposure to the next 4. Merge the 2s first.

### 9.2 The spare-cell law

With three moves, an area of n cells builds 2^(n-2) safely, 2^(n-1) with a real loss, and 2^n almost never.

| area | 2^(n-2) | 2^(n-1) | 2^n |
|---|---|---|---|
| 2 by 4 (n = 8) | 64: 0.69% lost | 128: 20.5% lost | 256: 87.5% lost |
| 3 by 3 (n = 9) | 128: 0.38% lost | 256: 8.0% lost | |
| 2 by 3 (n = 6) | | 32: 4.7% lost | 64: 49.9% lost |
| 1 by 4 (n = 4) | | 8: 8.2% lost | 16: 59.3% lost |

The whole game is this law at n = 16: the 16384 is safe, the 32768 is the fight, the 65536 is rare. Every large
merge before the last has two spare cells, the last has one.

### 9.3 Three moves, and what a fourth would be worth

| board, target | left right up | all four | left up only |
|---|---|---|---|
| 3 by 3, build the 256 | 8.0% lost | 0.43% lost | 100% lost |
| 3 by 3, build the 128 | 0.38% lost | 0.00001% lost | 100% lost |
| 2 by 4, build the 128 | 20.5% lost | 0.27% lost | 100% lost |
| 2 by 3, build the 64 | 49.9% lost | 6.1% lost | 100% lost |

A fourth direction cuts the failures 10 to 20 times and more. Two directions cannot play. In the real game the
working area never has four: the move away from the large tiles drags them into the area.

### 9.4 The one-way valve: register and feeder

With three moves the row against the large tiles only receives. A tile that enters it never comes back. Best
play therefore keeps that row as a sorted register and uses the other row as a feeder. It slides the feeder left
and right until a tile sits under its twin and then presses up: 74% of the up moves only merge twins, 13% only
lift tiles into holes. Carries then run along the register toward its large end and free a cell at its small end.
Best play uses left 41%, right 32%, up 27%, and declines a possible merge on 11% of the moves where one exists.

Order in the register is everything. The same three tiles 64, 32, 16 alone on the strip: `. . . . / 6 5 . 4` is
worth 0.86 and `4 6 5 . / . . . .` (the 16 on the wrong side of the 64) is worth 0.22.

One game of best play, a few boards: `2 3 4 5 / 1 3 2 1` up `2 4 4 5 / 1 1 2 1` right `1 2 5 5 / . 2 2 1` up
`1 3 5 5 / . 1 2 1` right `1 1 3 6 / . 1 2 1`.

### 9.5 How the strip is lost

Of 625 lost games of best play (build the 128), 622 end on a full board with no pair, the feeder row alternating
2s and 4s: `6 5 4 3 / 1 2 1 2`. Three end on the row lock: the register full of different tiles over an empty
feeder, no legal move. The row lock alone puts a floor of 0.077% under any build, even a 16 in 8 cells.

### 9.6 Large tiles must move: the ladder of the rung of the 128

Seven large tiles `14 13 12 11 / 10 9 8 .`, nine free cells, build the 128. Exact optimum on the 1,454 boards
where real games enter this rung in that arrangement:

| what the large tiles may do | games lost in the rung |
|---|---|
| never move | 12.79% |
| the second row slides as a block (`10 9 8 .` to `. 10 9 8`) | 3.48% |
| every arrangement of our own play (80), with the drops that break the top row | 0.39% |
| a wider list (264) | 0.35% |
| the network in the same games | 4.95% |

Strict formation play loses one game in eight in this rung alone. The second-row slide is the load-bearing move
of the stage, and the two end drops take the rest.

Correction of 19:40. These optima are for the task "make the 128 somewhere". The real task also keeps the board
fit for the rest of the game, and that has a price. The same count (games that enter the rung in the standard
arrangement and never make its tile) for the players of the real game:

| rung | "make it somewhere" optimum | exact table of the real game (uni8q) | exact table (uni8a) | network |
|---|---|---|---|---|
| 256 | 0.47% | 0.91% | 1.23% | 3.92% |
| 128 | 0.39% | 2.06% | 2.94% | 4.95% |
| 64 (the strip) | | 0.41% | 0.44% | 0.76% |

So the network is 2 to 3 points behind exact play in each of the two rungs where the second row is not full, and
0.35 point behind in the strip. That part of the earlier reading stands. The sentence "the network collects almost
none of the insurance of the drops" does not: on the 184 boards where an end drop is the only move that does not
leave a dead board, the network plays it 179 times. Its loss comes from quiet moves earlier in the rung.

When the table plays an end drop (227 boards in 1,848 games where it beats every other move by 0.02 or more): the
board is full on 76% of them and has one free cell on 19%; no row holds a pair on 73%; the drop gains 0.42 on
average; the network plays it on 80%. A full board whose only pair stands in an end column is not enough to drop:
on 3,067 such boards the merge upward is right and the drop is worth 0. The drop is right when the upward merge
leaves a board that is dead once the new tile lands.

### 9.7 The 2048 drop is a conversion, not a detour

In 442 of 3,657 games of the exact table player a tile leaves the top row before the last squeeze (the 2048 in
354, the 16384 in 75, the whole row in 10). The top row never comes back in any of them. The new tile lands in the
vacated corner and stays: ten moves later the top row is `14 13 12 1` or `14 13 12 2`. The corner then grows. One
game: `14 13 12 1 / 9 8 7 11`, later `14 13 12 4 / 10 11 1 3`, later `14 13 12 7 / 10 11 2 3`, at the end
`14 13 12 9 / 7 10 11 8 / 6 5 4 3`. The 2048 has become the turn of a snake and the corner holds the 512.
These games are won in 54% against 87% for the others: the drop is played from trouble.

### 9.8 Checked and refuted

- "The rungs where games die are the rungs with fewer moves that leave the large tiles in place." On real boards
  three such moves exist on 50% of the boards of the rungs of the 512, 256, 128 (5% of the games die in each) and
  on 43% and 20% in the rungs of the 64 and 32 (1%).
- Values "from the empty area with one tile" for formations with a partial row are an artefact: the lone tile in
  the hole of the partial row has no legal move. Formations must be compared from the same harmless start.

### 9.9 Two drops carry the whole insurance, and they are one idea

Rung of the 128, same 1,454 real boards. Start from "top row fixed, the second row slides" (3.48% lost) and add one
class of real arrangements at a time:

| added to the slides | games lost |
|---|---|
| nothing | 3.48% |
| the 2048 off the top row (`14 13 12 . / . 10 9 11`, 6 arrangements) | 0.81% |
| the 16384 or 8192 off the corner pair (`. 13 12 11 / 14 10 9 8`, 49 arrangements) | 0.65% |
| both | 0.39% |
| any other class (the 4096 off the top row, tiles of the second row dropped lower, second row out of order) | 3.45 to 3.48% |

Only the two end tiles of the top row matter, and each alone does most of the work. Both drops do the same thing:
an end tile of the top row comes down into the second row, and the new tile lands in the corner it left. Dropping a
middle tile of the top row is worth nothing.

The same ladder for the rung of the 256 (`14 13 12 11 / 10 9 . .`, 1,634 real boards): large tiles never move
6.08% lost, the second row slides 1.89%, every arrangement of our own play (33) 0.47%, the network 3.92%.

After a 2048 drop in the rung of the 128 (94 games of the table player) the 2048 keeps travelling: it is in the
second row on a third of the next 40 boards and lower on the others. The vacated corner grows to a 16 or a 32 in
53 of the 94 games.

### 9.10 Formations compared from the same harmless start

Seven large tiles that never move, a 2 and a 4 in the bottom right cells, build the 128, exact optimum:

| formation | lost |
|---|---|
| full row and a second row packed against one side (`14 13 12 11 / 10 9 8 .`) | 2.2% |
| stair (`14 13 12 11 / 10 9 . . / 8 . . .`) | 80% |
| row and column (`14 13 12 11 / 10 . . . / 9 . . . / 8 . . .`) | 100% |
| second row filled with the 2048, corner free (`14 13 12 . / 10 9 8 11`), frozen | 59% |

A large tile at the head of a row that is not full makes the move toward the open side of that row a move of
large tiles. One such row costs one direction part of the time. The row and column formation has three such rows
and is left with two directions, which cannot play (9.3). So the chain must grow along the row, never down the
side. The 59% of the last line says that the drop only works because the 2048 keeps moving afterwards.

### 9.11 Proved in Lean (`$M/Drag.lean`, checked for every line of four cells with tiles up to 2^17)

- `drag`: if the far cell of a line holds a tile and a move changes the line, the far cell is empty after the move.
  So on a board with a full top row, every move down that changes a column takes that column's tile out of the top
  row. This is why the area under a full row of large tiles is a game with three moves.
- `row_lock`: four tiles with no two equal neighbours do not change under a move to either side.
- `valve`: after a move the tiles stand against the wall with no gap. Nothing travels away from the wall.

### 9.12 A squeeze is lost at the carry, not while building

The squeeze before the 8192, f94 alone. Building each tile is easy: from the boards where real games enter the
rungs of the 64, the 32 and the 16, the network fails to make the tile in 0.10%, 0.00% and 0.13% of the games, and
the exact optimum is 0.03 to 0.05%.

The 33 deaths are elsewhere. 17 happen at tile sum 24576 or just after, with every tile for the 8192 on the board.
Example at 24584: `14 12 11 10 / 9 8 7 6 / 3 5 4 3 / . 1 2 1`. Every tile from the 4096 down to the 8 is there,
and the second 8, but the two 8s stand at the two ends of the third row. The largest doubled tile at the death is
the 8 in 13 games, the 16 in 6, the 4 in 5, the 32 in 4, the 64 in 3.

The counter view explains it. Write surplus = tiles on the board minus the fewest tiles that can hold the tile
sum (the number of 1 bits of the sum, proved in Pop.lean). Just before the boundary the fewest tiles are 12 and
the board is normal: surplus 2 to 5, five moves before the death. At the boundary the fewest tiles fall to 2. If
the carry cannot run because two equal tiles do not touch, the surplus jumps to 11 to 14 and the board is dead in
a few moves. A move removes a tile only when two equal tiles of a line have nothing but empty cells between them
(`carry` in Drag.lean).

So before a large merge the thing to watch is whether the tiles that must merge in sequence can meet, not how
many cells are free. Exact values of the distinct real boards in the last 16 moves before the boundary, by which
pair of the chain does not touch:

| the only pair that does not touch | boards | chance to make the 8192 |
|---|---|---|
| none | 10,533 | 0.989 |
| the 64 and the 32 (the turn from the second row to the third) | 1,607 | 0.987 |
| the 256 and the 128 (inside the second row) | 452 | 0.928 |
| the 128 and the 64 (inside the second row) | 175 | 0.784 |
| two pairs or more | 419 | 0.903 |

The turn between two rows costs nothing: a third row laid parallel to the second (the 32 under the 512) is worth
0.997 against 0.998 for the snake (the 32 under the 64), because the row slides when it holds one tile. What
costs is a second row whose large tiles are out of order, as in `4 9 8 7 / 6 4 3 2` (0.47), where a 16 sits at the
head of the row and the 64 has been pushed into the third row. This is 9.4 on real boards.

Small tiles in the second row are routine and free. The second row goes "out of order" 5,459 times in 2,026
games (a small tile lifted into it, or the new tile landing in its hole) at a mean cost under 0.0003. The one
case with a price is the new tile landing in the hole left by a slide of the second row: 1,934 times, 0.2 points
each.

Two moves of the network read there. Tile sum 24566, `14 12 11 10 / 6 7 9 8 / 1 5 3 2 / 2 1 1 .`: the two 2s of
the bottom row must merge to the right, under the 4 (0.49). The network merged them to the left (0.14). Tile sum
24578, `14 12 11 10 / 9 8 7 6 / 3 4 5 . / 2 2 1 .`: left on the bottom row makes the 8 under the 8 and the carry
runs (0.996). The network pressed down and took the 1024 and the 64 out of their rows.

The network's moves that cost 0.10 or more in this squeeze, by place (games per 100, against the exact table on
our arrangements; a move out of the list counts as lost, which overstates the first line): before 24476, small
tiles only 2.13; from 24476 to 24574, small tiles only 0.33; at the boundary and after, small tiles only 0.38;
at the boundary and after, a large tile moved against the table 0.48.

### 9.13 The feeder is the end of the snake, and the strip model is the real endgame

Last cells of the game. The 16384 down to the 128 stand in two rows, the third row is `8 16 32 64` (the 8 on the
left, so the next 8 must be delivered to the bottom left cell). Exact chance to make the 32768 on the real boards
of our games (unified table of the real game), by the order of the bottom row:

| bottom row holds two 4s and a 2 | value | boards |
|---|---|---|
| `4 4 2 .` or `4 4 . 2` or `. 4 4 2` (the 4s on the delivery side, the 2 outside) | 1.000 | 451 |
| `2 4 4 .` (the 2 on the delivery cell) | 0.459 | 4 |
| `4 2 4 .`, `4 2 . 4`, `4 . 2 4` (the 2 between the 4s) | 0.100 | 45 |
| `. 4 2 4` | 0.010 | 5 |

| bottom row holds a 4 and two 2s | value | boards |
|---|---|---|
| the 2s together, or the 4 on the delivery side | 1.000 | 489 |
| `2 4 2 .`, `2 4 . 2`, `2 . 4 2` (the 4 between the 2s) | 0.900 | 43 |
| `. 2 4 2` | 0.418 | 2 |

The 2 by 4 strip model gives the same numbers for the same boards (1.000, 0.459, 0.100, 0.010 and 1.000, 0.900,
0.418). So the last phase of the real game is exactly the strip game with three moves.

Tactic: the feeder row is the last stretch of the snake. Its largest tile belongs under the small end of the
row above and the tiles get smaller away from it. A smaller tile on the delivery cell halves the chance. A tile
between two equal tiles nearly ends the game. With one cell free, which of these boards arises depends on where
the last new tiles land: this is what the 11% of the last squeeze is made of.

### 9.14 Where the network loses in the rung of the 256: lifts into the second row

Exact loss of the network's moves in the rung of the 256 (unified table of the real game, 1,678 games, 191,207
moves): 4.77 wins per 100 games of the rung. Sorted by what the move does to the second row, the row that only
receives:

| network's move | table's move | wins lost per 100 games |
|---|---|---|
| left or right under the second row | left or right under the second row | 1.43 |
| lift into the second row | left or right under the second row | 1.31 |
| left or right under the second row | up, under the second row | 0.94 |
| up, under the second row | left or right under the second row | 0.68 |

The network lifts into the second row on 9.5% of its moves, the table on 7.2%. A lift cannot be undone (9.4).
The clearest case: `14 13 12 11 / 5 10 9 6 / 5 2 1 . / 1 1 . .`. A 32 sits at the head of the second row and a
64 at its end. Up merges the lower 32 into the head: a 64 at each end of the second row, worth 0.13. Moving the
feeder instead is worth 0.63. The network plays such a lift 119 times in 1,678 games.

In the rung of the 128 the network's exact loss is 0.71 wins per 100 games, spread evenly.

As a rule this does not work either. "No up move that makes in the second row a tile whose twin stands in that
row without touching it" gains at most 0.90 wins per 100 games in the rung of the 256 (with the best other move,
-0.16 with an average one), loses 2.4 in the rung of the 512 and 7.6 in the squeeze before the 8192, where small
twins at a distance in the second row are normal. The concept describes the error. It does not replace the
calculation.

### 9.15 What the fourth move is for, in the game without large tiles

3 by 3 board, build the 256, exact best play (ministrip, oracle.py, 1,500 games each):

| | four moves | three moves |
|---|---|---|
| games won | 99.6% | 92.4% |
| moves used | left 43.9%, up 28.6%, right 14.4%, down 13.1% | up 36.1%, left 34.3%, right 29.6% |
| largest tile (32 or more) alone in a corner | 89.0% of the moves | 95.5% |
| times it leaves its corner | 1,057 in 1,500 games (687 games) | 51 (48 games) |

The fourth move is a tool for crowded boards. Best play uses it on under 1% of the moves with five tiles or fewer
on the nine cells, on 5.5% with six, and on 14 to 15% with seven, eight or nine. With it the largest tile leaves
its corner in almost half of the games and comes back: the corner is a preference, not a law. Example:
`6 2 3 / 6 2 1 / 1 2 1`, down gives `. . 1 / 7 2 3 / 1 3 2`.

In the full game this is exactly what the large tiles take away. They never merge back, so a cell they leave
is taken by the new tile for good (9.7), and the working area plays with three moves on the boards where the
fourth is worth most.

### 9.16 The price of fitness: a tile made with a broken top row is a bad trade

Two players from the same 1,454 real boards at the start of the rung of the 128. The first plays the exact optimum
of "make the 128 somewhere" (every arrangement of our own play allowed), then the exact table of the real game.
The second plays the exact table of the real game all along.

| | make the 128 somewhere, then exact play | exact play of the real game |
|---|---|---|
| makes the 128 | 98.90% | 97.11% |
| wins the game | 71.73% | 86.31% |
| top row whole when the 128 appears | 68.2% | 97.3% |
| the 128 touches the 256 | 66.4% | 88.7% |
| stands as `14 13 12 11 / 10 9 8 7` | 60.3% | 88.2% |

The first player gains 1.8 points on the tile and loses 14.6 on the game. It breaks the top row in a third of
the games because a drop makes the next tile a little surer. The exact player of the real game keeps the top
row whole in 97% and accepts to fail the rung in 2.9%. So the end drop is insurance with a high premium: it is
right only when the other moves lose the game outright (9.6), and the ladder of 9.6 measures a task that the real
game does not reward.

### 9.17 The rung of the 512 and the arrival of the 1024: the loss is the side the lower rows work on

Exact loss of the network (same sorting as 9.14). Rung of the 512: 2.49 wins per 100 games of the rung (402,115
moves): both players move left or right under the second row but to different sides 0.80; network up under the
second row, table left or right 0.48; the reverse 0.45; network lifts into the second row, table does not 0.41.
Arrival of the 1024: 1.74 (25,207 moves): different sides under the second row 0.82; up against left or right
0.39 and 0.34; the table presses down where the network does not 0.15.

The largest class is the same in both: the two players make the same small merge and send it to opposite sides.
Three boards. `14 13 12 11 / 9 8 7 6 / 6 4 3 2 / 1 1 . .`: the table merges the 2s to the right, under the 4
(worth 0.17 more); the network merges them to the left, under the second 64. `14 13 12 11 / 10 8 7 6 /
3 4 5 2 / 3 1 1 .`: the table goes right and puts a 4 under the 4 (0.175 more); the network goes left and keeps
its 8 under the 8. `14 13 12 11 / 10 7 6 5 / 2 6 3 2 / 1 1 . 1`: a 4 at each end of the third row; the table
feeds the right one (0.25 more), the network the left one.

In all three the table feeds the side under the small end of the second row, where the next tile of the chain
has to arrive, and the network feeds the side under its large end. This is 9.4 one row lower: the feeder serves
the small end of the register.

### 9.18 Every squeeze is lost at the carry in the same way

The network alone (f94, 3-ply), deaths at each squeeze, read with the counter view of 9.12:

| squeeze before the | games lost there | of them at the boundary or after | surplus at the death | five moves earlier | largest doubled tile, most often |
|---|---|---|---|---|---|
| 16384 | 1.95% | 9 of 20 | 13 | 3 | the 8 (5 games) |
| 8192 | 1.66% | 18 of 34 | 12 | 3 | the 8 (10) |
| 4096 | 1.95% | 17 of 40 | 11 | 3 | the 8 (7), the 4 (6) |
| 2048 | 2.98% | 31 of 61 | 10 | 7 | the 64 (12), the 8 (7) |
| 1024 | 3.91% | 46 of 80 | 9 | 6 | the 8 (13), the 4 (10), the 16 (9) |

About half of the deaths of every squeeze come at the boundary or just after, with all the material on the board
and one small pair that cannot meet. The same picture returns: `11 12 13 14 / 6 7 8 9 / 3 4 5 3 / 1 2 1 .` at
31752, an 8 at each end of the third row, as in the squeeze before the 8192.

Correction of 22:40 to 9.12 and 9.18: the deaths at the boundary are not blunders. For the 17 games that die at
the boundary of the squeeze before the 8192, the exact table gives the board ten moves before the death 0.97 to
1.00 in 13 games, and the costliest move of the last 80 moves costs under 0.12 in 15 of the 17 (0.001 to 0.04 in
most). The two moves shown in 9.12 are real but rare. These games are the 1% tail of boards that are worth 0.99:
one new tile lands where the last small pair cannot meet. Perfect play on our arrangements dies the same way,
which is why the squeeze table gained so little. What would have to change is how the tiles of 64 and more stand
during the squeeze, which this table does not let move.

The 64s free (st13g7h: the squeeze before the 8192 with the tiles of 128 and more on our arrangements and
everything under free, 1.5e11 states, 58 minutes): the clean board is worth 0.9955 against 0.9938 with the 64s on
our arrangements, the average over the real starts 0.9900 against 0.9883. Freeing one level of tiles removes 0.17
of the 0.62 point that perfect play on our arrangements loses in this squeeze. So the remaining loss is not one
technique. It is a small tax on each level of middle tiles that must stand where our play usually puts it.

### 9.19 How the hard level scales with the board (true optimum, four moves, no restriction)

| board | cells n | 2^(n-1) | 2^n | 2^(n+1) |
|---|---|---|---|---|
| 2 by 2 | 4 | 8: 100% | 16: 96.3% | 32: 8.3% |
| 2 by 3 | 6 | 32: 99.99% | 64: 93.9% | 128: 5.7% |
| 2 by 4 | 8 | 128: 99.73% | 256: 87.0% | 512: 2.5% |
| 3 by 3 | 9 | 256: 99.57% | 512: 73.7% | |

With all four moves the safe level is 2^(n-1) and the fight is 2^n, one level higher than with three moves (9.2).
Both get harder as the board grows: the failure at 2^(n-1) goes 0%, 0.01%, 0.27%, 0.43%, and the success at 2^n
goes 96%, 94%, 87%, 74%. On 16 cells the tile 2^(n-1) is the 32768. The trend says its true optimum is well
under 100% and the 65536 is far lower. This is an extrapolation from four boards, not a result, but it puts the
record of 87.67% for the 32768 in the range where the ceiling of the game itself can be.

### 9.20 Why the stacked squeeze tables lost: the table before the 2048 replaced better play

From the 1,943 real boards at tile sum 30208, same seed, traced. With the table that only wants to make the 2048
(st11a) asked before the older frames: the 2048 is made in 95.99% of the games, the top row is `14 13 12 11` when
it appears in 95.8%, the game is won in 77.05%. Without it (older frames, which know the rest of the game): 97.32%,
98.7%, 78.90%. The table is worse even at its own task in play, because where it is silent or its list ends the
game goes on in a board the other tables did not choose. This is 9.16 again: a table that ends at "the tile is
made" plays worse than one that knows what comes after, and it must never be asked before one that does.

### 9.21 What fitness is: a price list at the moment the 128 is made

Real games of the network, the board on which the 128 has just appeared (1,498 games), exact chance to make the
32768 from there (unified table of the real game), mean 0.884:

| feature of the board | yes | no |
|---|---|---|
| the top row is `14 13 12 11` | 0.891 (1,474 boards) | 0.446 (24) |
| the 128 touches the 256 | 0.893 (1,337) | 0.808 (161) |
| the board stands as `14 13 12 11 / 10 9 8 7` | 0.894 (1,318) | 0.815 (180) |

Inside the standard boards almost nothing else matters: 4 to 7 small tiles on the board give 0.862 to 0.895, the
largest small tile being a 4, an 8 or a 16 gives 0.895, 0.894, 0.880, and where the largest tile of the third
row stands gives 0.893 to 0.895. The one exception is the row lock of 9.5 on a real board:
`14 13 12 11 / 10 9 8 7 / 1 2 4 1 / . . . .` is worth 0.21.

So fitness at the end of a rung is three things, in this order: the top row whole (45 points), the new tile
next to its neighbour in the chain (9 points), and no full row of different tiles over an empty row. The small
tiles are free at that moment.

### 9.22 One row higher: the third row must be anchored under the 128

Real boards with the two rows `14 13 12 11 / 10 9 8 7`, the third row holding the 64, the 32, the 16 and one
more cell, nothing of 16 or more in the bottom row. Exact chance to make the 32768:

| third row | value | boards |
|---|---|---|
| `. 16 32 64` (the 64 under the 128, smaller tiles away from it) | 0.954 | 4,017 |
| `64 32 16 .` (parallel: the 64 under the 1024) | 0.924 | 298 |
| `. 64 32 16` (parallel, pushed to the right) | 0.791 | 15 |
| `16 32 64 .` (the right order, one cell off: the 64 not under the 128) | 0.691 | 44 |
| `. 32 64 16` (out of order) | 0.515 | 40 |

The order rule of 9.13 holds one row higher, and position counts as much as order: the same sorted row one cell
to the left is worth 26 points less. Late in the game the turn between rows is no longer free (3 points for the
parallel row), because the row has no room left to slide (compare 9.12, where it is free in a squeeze).

### 9.23 Where the 512 and the 256 are made: no difference between the network and exact play

At the moment the 512 is made the board stands as `14 13 12 11 / 10 9 . .` in 95.1% of the network's games and
92.8% of the exact table player's. At the moment the 256 is made it stands as `14 13 12 11 / 10 9 8 .` in 88.9%
and 86.8%. The second arrangements are the same for both (the second row slid to the right, 7.4% and 4.7%).
Exact values of the real game by arrangement, on the network's boards: with the 512 just made, standard 0.842,
second row slid to the middle 0.786, to the right 0.822, the 2048 down in the second row and the 512 in the
corner (`14 13 12 9 / . 10 11 .`) 0.722. With the 256 just made, standard 0.861, slid right 0.852, the 2048 at the
end of the second row (`14 13 12 . / 10 9 8 11`) 0.322. There is no technique hidden in where these tiles are
built. The network's loss in these rungs is in the quiet moves of 9.14 and 9.17.

## 10. What the theory says about the next work (2026-11-16)

- The last phase (two full rows) is the strip game, solved, and our player is near its optimum there. The 11% of
  the last squeeze is the 4 landing in a row with one free cell (9.1, 9.13).
- In the rungs with a second row that is not full, exact play is 2 to 3 points ahead of the network per rung
  (9.6). The unified table already plays these rungs in our player. The network's errors there are lifts into
  the second row and the side the lower rows feed (9.14, 9.17), and they do not reduce to rules.
- Before 30720, where 8% of our games die, half of the deaths are the 1% tail at the carry of each squeeze
  (9.18). Perfect play on our arrangements is only 0.5 point better per squeeze than the network, and each level
  of middle tiles that is freed adds about 0.17 (end of 9.18). A table there must carry the real continuation:
  tables that end at "the tile is made" sell the game (9.16, 9.20).
- On the size of what is left: small boards put the true optimum of the 32768 well under 100% (9.19). The record
  of 87.67% may be close to the ceiling. Our 73.82% is 14 points under it: about 8 before 30720 and about 6 in
  the last stage.

### 9.24 Which landing kills (the strip, the most frequent late boards of best play)

`4 16 32 64 / 4 4 . .` (worth 0.902 before the new tile lands): a 2 on either free cell gives 0.905 or 0.955; a 4
next to the two 4s gives 0.757, a 4 on the far cell gives 0.545. `8 16 32 64 / 8 4 . .`: 1.000 whatever lands
(the 8 stands under the 8). `4 16 32 64 / . . 2 4`: 0.900; a 4 next to the 2 gives 0.856, everything else 0.90.
The loss of the last phase is carried by the one landing in ten that is a 4, and its cost depends on the cell:
15 to 36 points on the first board, nothing on the second.

Note of 2026-11-16 04:50 on 9.20: the older frames stand behind every squeeze (7 frames before the 16384, 7
before the 8192, 6 before the 4096, 5 before the 2048, 9 before the 1024), and the tables before the 8192 and the
4096 gain although they are asked before those frames (+0.43 +- 0.19 and +0.63 +- 0.19 on the win, +0.78 +- 0.22
together). So "it overrules the frames" does not explain why the table before the 2048 loses. That cause is open.
What differs there: the solve is short (tile sums 30208 to 31232, 5.8e9 states) and the table from 30720 of the
real game (uni6b) already covers its late boards.

### 9.25 The table before the 2048 answered: it makes the 2048 off the top row

Same 1,943 boards at tile sum 30208, same seed:

| | makes the 2048 | top row `14 13 12 11` when it appears | wins the game |
|---|---|---|---|
| table "make the 2048" asked before every other table | 99.02% | 76.4% | 74.78% |
| the same table asked after the table of the real game from 30720 | 95.99% | 95.8% | 77.05% |
| no such table | 97.32% | 98.7% | 78.90% |

Left to follow its own plan, the table does what it was solved for (99.0%, its exact value is 0.986) and it
leaves the 2048 out of the top row in a quarter of the games. That costs 4 points of the game: the price of
fitness of 9.16 and 9.21, in a squeeze. Before the 8192 and the 4096 the large merge ends in the top row by
itself, so those two tables are sound as they are. The right goal for this one is "the 2048 made in its place in
the top row", not "the 2048 made".

### 9.26 The home condition: the price of fitness put into the goal of the solve

The solve before the 2048 again, with one change: the win counts only when the top row is `14 13 12 11` at the
moment the 2048 appears (and `14 13 12 10` when the cascade shortcut fires); otherwise the move is worth 0.5.
Same 1,943 boards and seed, the table asked before every other table:

| | makes the 2048 | top row whole when it appears | wins the game |
|---|---|---|---|
| goal "the 2048 made" | 99.02% | 76.4% | 74.78% |
| goal "the 2048 made in its place" | 98.40% | 99.0% | 79.57% |
| no table | 97.32% | 98.7% | 78.90% |

The table gives up 0.6 point on the tile and gains 4.8 on the game. Against no table it is +0.67 +- 0.40 on the
win on this one seed (37 games gained, 24 lost). More seeds are running.

### 9.27 The squeeze tables in play (2026-11-16 morning)

Each table alone, paired games from the real boards at the start of its squeeze, effect on making the 32768:
before the 8192 (goal "tile made") +0.43 +- 0.19; before the 4096 (goal "tile made") +0.63 +- 0.19; before the
2048 with the home condition +0.32 +- 0.15 (without it the table loses 4 points, 9.25); before the 16384 (goal
"tile made") -0.87 +- 0.57, not kept. The three kept tables together: +1.14 +- 0.26 over 16,224 games from the
boards at 23552. The gains add.
From an empty board (4,096 games, same seed as the previous headline run, paired): 75.27% against 73.75%, +1.51 +-
0.50; 93.31% of the games reach 30720 against 91.87%.

### 9.28 A home condition must describe how real play ends: the table before the 16384

The table before the 16384 with the condition "the 16384 appears in a corner" is worse than no table: reach
16896 98.16% against 98.75% (-0.59 +- 0.22), win -1.65 +- 0.59 over 6,078 paired games. The condition was wrong.
In real games the 16384 appears in a corner in only 43.6% of the games (993 games): the two 8192s meet where the
cascade brings them, and the new tile is walked to its corner afterwards on a nearly empty board. A home
condition is a statement about the game. It has to be read on real boards before it is put into a solve: the top
row whole when the 2048 appears holds in 98.7% of real games, and that one works (9.26).

### 9.29 A squeeze table must start before the rows of the carry are laid

The table before the 2048 with the home condition, started 1,024 of tile sum earlier (29184 instead of 30208),
from the 1,945 real boards at 29184, 11,670 paired games: against the shorter table, reach 30720 99.19% against
98.28% and the win +0.73 +- 0.13; against no table +0.83 +- 0.19. The shorter table, seen from these earlier
boards, is worth only +0.10 +- 0.17. The games that die at the boundary of 30720 die of a third row laid long
before (9.18: the two 64s at opposite ends); a table that starts at 30208 arrives after the layout is decided.

### 9.30 The first stretch (16384 to 23552, no table): half of the deaths have the 16384 off its corner

Current player, 3,072 games from the 16384 pool: 25 games (0.81%) die between 16384 and 23552, spread over the
whole stretch. The 16384 stands in a corner at the death in only 48% of them, against 71 to 90% at the later
squeezes. Three of them show the same accident: `512 1024 16384 1024` in the top row, the 16384 between two
1024s that can never meet. The 16384 is made where the cascade ends (in a corner in 43.6% of the games, 9.28)
and has to be walked to its corner on the nearly empty board that follows. When that walk fails, the game is
played with a broken top row from then on.

### 9.31 The network's opening after the 16384: two wings, then the swap at 20480 (correction of 9.30)

Read on all the games of f94 from an empty board, and the same with the current player. From tile sum 16500 to
20480 the 16384 stands in a corner on 0.0 to 0.2% of the boards. From 20480 on it stands there on 95 to 99.9%.
The top row at four moments (share of the games):

| tile sum | top row and row under it | share |
|---|---|---|
| 17408 | `64 16384 512 256 / 4 16 32 128` | 99.9% have the 16384 second from the corner |
| 19456 | `1024 16384 1024 512 / 32 64 128 256` | 97.1% |
| 20400 | `2048 16384 1024 512 / 2 16 128 256` | 92.7% |
| 20500 | `2 16384 1024 512 / 2048 64 128 256` | 67.5% (the 2048 has come down, a new tile is in the corner) |
| 20700 | `16384 4096 32 4 / ...` | 92.6% have the 16384 in the corner with the 4096 beside it |

So the network does not build the 4096 as a chain beside the 16384. It parks one half in the corner on the left
of the 16384 (a 1024, then a 2048), builds the other half as a snake on the right, then brings the corner tile
down, joins the two 2048s and slides the 16384 into the corner. The row `1024 16384 1024 512` that I called an
accident in 9.30 is the normal position of 97% of the games at that tile sum. The deaths I showed there are
this manoeuvre failing, not a failed walk to the corner.

Does it cost? The two-wing stretch (16384 to 20992) loses 0.42% of the games of the current player, the
standard stretch after it (20992 to 23552, with no table either) 0.39% on half as much tile sum. Per unit of
tile sum the two wings lose less. There is no sign that this opening is where games are lost, and the lists of
our exact tables contain it as it is.

### 9.32 A unit must hand over a value, not a yes or no (2026-11-16 afternoon)

Six exact units for the last stage, each "build this tile in its place, everything smaller free" (the 512 beside the
1024, then the 256, 128, 64, 32, 16; the large tiles in two to four layouts; a tile made anywhere else counts 0).
Each unit is small (0.4 MB to 481 MB, the one for the 512 7.8 GB) and each reaches its own goal more often than the
stage table does: the 128 stands in its place in 97.6% of the games that make it, against 88.2%.

Played as a chain in front of the stage table, from the 3,686 arrival boards at 31744, they win 74.23% against
80.85% (paired -6.62 +- 0.78). Every rung loses more games than before (the 128: 4.18% against 2.77%; the 16:
4.72% against 2.33%). The reason is in the goal: "made elsewhere" and "dead" are both 0, so in a tight spot the
unit keeps the line that can still end at home and dies with it. On its own rung the unit of the 128 is level
with the table (-0.14 +- 0.66); the damage is the sum over six rungs.

So the price list of 9.21 cannot be replaced by a pass mark. A unit has to end on the value of the board it hands
over. For exact units this means solving them backward, the later unit first, and using its values at the end of
the earlier one.

### 9.33 The game is sixteen times the same problem, and we lose in the easy ones

Count every stage as "make a 2048 beside k parked larger tiles". Before the 16384: k = 0, 1, 1, 2, 1, 2, 2, 3. For
the 8192: 1, 2, 2, 3. For the 4096: 2, 3. For the 2048: 3. The last stage is k = 4.

Where the player's games die (headline run of 2026-11-16, 4,096 games from an empty board):

| stretch | games lost |
|---|---|
| before the 16384 | 1.44% |
| the 8192 stage | 1.81% |
| the 4096 stage | 1.56% |
| the 2048 stage | 1.20% |
| the 1024 | 2.00% |
| the 512, the 256, the 128 | 1.44%, 0.78%, 1.54% |
| after the 128 is made | 13.26% (15.0% of the games that get there) |

The record program loses under 1% in total before 30720 and 12.4% after it. On our own boards with the 128 just
made, the real optimum loses 11.2 to 11.6% (section 5). So the final squeeze is about 3 points of our gap, and
about 9 points are lost in stretches where best play almost never dies. Each stretch that ends with k = 3 costs
us 1.2 to 1.8%.

The exact table before the 2048 does not close this by itself: on its own entry boards at 30208 it reaches 0.9906
without the home condition and 0.9761 with it. A larger cap on the small tiles changes nothing (0.9906 with 112 in
place of 80). The restriction that costs is in the arrangements or in the fixed row of parked tiles (solves
running).

### 9.34 One table for several stages by renaming the parked tiles

A board with exactly three different tiles of 2048 and more is read as if they were 16384 8192 4096, and the table
before the 2048 (st11j) is asked. Measured:

- added after the stage tables, from the boards at 22784: reach 24576 +0.34 +- 0.13, win +0.54 +- 0.18. The gain
  is where the stage tables do not answer yet (the 8192 stage before 23552).
- in place of the tables of the 8192 and 4096 stages: equal in the 8192 stage (+0.05 +- 0.21), worse in the 4096
  stage (-1.06 +- 0.36). With 16384 8192 2048 parked, the new 2048 merges with the parked 2048 and can do it
  anywhere; with 16384 8192 4096 parked it has to stand beside the 4096. These are two problems.
- before the 16384, asked before the 7 frames: -0.96 +- 0.20 on reaching the 16384. The frames are better there.

So the renaming is sound when the parked tiles play the same part (the new tile does not merge with the last one
of them), and one table then serves the stages with k = 3 that end beside a larger tile.

### 9.35 The missing technique: the parked tiles step out and come back (2026-11-16 evening)

Small exact model (`minifree`: 3 by 4 board, anonymous large tiles that slide and never merge, the true optimum
over all ways of playing).

| stretch | large tiles free | large tiles frozen in a row |
|---|---|---|
| easy: four large tiles, goal a 64, two spare cells | 0.99989 (best layout), 0.99884 (from the row) | 0.99313 |
| easy: three large tiles, goal a 128, two spare cells | 0.99998, 0.99978 from the row | 0.712 (fourth cell of the row empty: two safe moves) |
| hard: four large tiles, goal a 128, one spare cell | 0.986 | 0.795 |

Freezing the row multiplies the losses of an easy stretch by 6 to 60. This is the difference between our exact
tables (0.9% lost on the entry boards of the table before the 2048) and the record program (about 0.1% per such
stretch).

Which layouts are worth allowing beside the frozen row (each step adds the one layout that raises the exact value
from the row the most, `lab/greedylay.py`):

| allowed | easy class | hard class |
|---|---|---|
| the row only | 0.99313 | 0.795 |
| + the right end tile one cell down | 0.99611 | 0.865 |
| + a second layout | 0.99704 (left end tile down) | 0.882 (third tile down) |
| + a third | 0.99740 | 0.888 |
| + a fifth | 0.99794 | 0.896 |
| eleven layouts | 0.99834 | |
| all | 0.99884 | 0.986 |

So the first technique is the end drop of 9.9, and the easy class is nearly closed by a handful of one-step
displacements. The hard class needs many layouts: there the large tiles really travel.

The real game. The exact table before the 2048 from 30208 (265 arrangements of the tiles of 64 and more, 5.8e9
states) gives 0.9906 on a standard entry board. A larger cap on the small tiles: 0.9906. A ring of neighbour
arrangements one move away in which at most two tiles move, around the 60 most seen: 0.9915. Every arrangement
one real move away from a listed arrangement of 7 chain tiles and more, with any number of tiles moving (9,087
arrangements, 6.2e10 states): **0.9962**. The loss falls from 0.94% to 0.38%.

The move that the small ring left out is the one where the whole board shifts (down, with every tile that has
room). The board steps out of the formation for one move and the tiles keep their order; the next move up brings
them back. A table that knows these boards uses them when the lower rows jam.

Sizes: listing the boards of longer excursions does not fit (two moves 1.8e12 states, three 2.5e13). Near the end
of the game the one-move excursions cost almost nothing (endgame from 30720: 8.1e10 states plain, 1.1e11 with
excursions from 8 chain tiles and more).

### 9.36 Excursions on the real board: what was measured in play (2026-11-16 night)

One-move excursions: every arrangement one real move away from a listed arrangement of the crowded families, with
any number of tiles moving (`blku --ring M 8 --ringk K`).

| where | exact value on entry boards | in play |
|---|---|---|
| last part before the 2048, no home condition (from 30208) | 0.9906 to 0.9962 | |
| table before the 2048, home condition (st11k against st11j, from 28928) | 0.9761 to 0.9808 | stretch +0.23 +- 0.12, win +0.21 +- 0.19 |
| endgame from 30720, G = 6 (uni6x against the same without) | 0.7782 to 0.7845 at 30720, 0.7956 to 0.8023 at 31744 | stretch +0.22 +- 0.09, win +0.21 +- 0.18 |
| final squeeze from the real boards at 32640 | 0.8544 to 0.8594 | |

How it looks in games (traces, table before the 2048): a parked tile leaves its cell in 28 games of 1,945 with
the excursion table against 14 without, on full boards close to the carry, and 24 of the 28 still make the 2048.
It is insurance on jammed boards, used about once in 70 games per stretch.

The small model says how much more there is. From a row, best free play is out of the row on 11% of the boards;
one-cell vertical excursions give 0.99313 to 0.99841 of the 0.99884 in the easy class, and 0.795 to 0.890 of the
0.924 in the hard class.

Two facts that bound the rest:

- In the final squeeze the table player wins exactly what its table says (85.4% played, 0.8544 exact on the same
  3,490 boards) and never leaves the listed arrangements. No playing error is left there. The gap is the set of
  boards the table allows.
- The off-home value of the home condition cannot be raised: 0.75 in place of 0.5 loses 0.46 +- 0.22 on the win.

Sizes: before the 2048 excursions of two moves need 1.8e12 states. In the final squeeze (from 32640) they need
3.6e10, and three moves 4.6e11.

### 9.37 Anatomy of the last stage: every carry is a squeeze, and the final squeeze is nearly exhausted (2026-11-17)

Table player from the arrival boards at 31744 (3,682 traced games, win 80.9%).

Where the top row first breaks and where games die, by tile sum:

| span | first breaks | deaths |
|---|---|---|
| 31744 to 31776 (carry of the 1024, inflated by the pool) | 4.5% of the games | 1.3% |
| 31840 to 32000 | 0 | 0.24% |
| 32240 to 32272 (carry of the 512) | 0.6% | 0.6% |
| 32496 to 32528 (carry of the 256) | 1.0% | 0.8% |
| 32624 to 32656 (carry of the 128) | 1.8% | 1.1% |

The board is full or has one empty cell just before a break in 90 to 100% of the cases. The break is forced:
`1 3 9 14 / 3 4 8 13 / 2 5 7 12 / 1 1 6 11`, the only merge is the pair of 2s in the line of the 2048; toward the
2048 the board dies on nine new tiles in ten, away from it the 2048 leaves its column.

What a break costs: the top row is never broken before 32700 in 89.2% of the games and they win 84.4%; it is
broken in 10.8% and they win 52.3%. That is 3.5 points of the stage.

Boards at tile sum 32640, exact value by formation (best clean board 0.896): second row 1024 512 256 in order
83.1% of the boards, 0.875; second row shifted 9.1%, 0.866; top row broken 7.4%, 0.701; wrecked 0.5%, 0.12.

The final squeeze from those boards, every table on the same 3,490 boards:

| table | exact value |
|---|---|
| tiles of 64 and more on listed cells | 0.8544 (the table player wins 85.4% there: play equals the table) |
| + one-move excursions | 0.8594 |
| + two-move excursions | 0.8602 |
| 64 and 128 free, larger tiles on listed cells | 0.8608 |
| + one-move excursions (at most 4 tiles moving) | 0.8633 (in play +0.23 +- 0.13 on the win, kept as sq8y) |

So after 32640 everything a table can do is within one point. The last stage is lost before, at the carries of
the 1024, the 512, the 256 and the 128: 5.3% of the games die there and one board in six reaches 32640 damaged.
A two-part table that names the 64 and the 128 from 32640 to gain excursions loses (0.8140 against 0.8167 on the
arrival boards): the freedom of the two small tiles is worth more than one step of the larger ones.

### 9.38 Freedom needs names, and a nameless table needs its end at a big merge (2026-11-17)

Three tables gave one rung its own goal and all three lost in play to the stage table behind them:

| table | goal | exact value on real boards | in play |
|---|---|---|---|
| chain of six units, large tiles on two to four layouts | each tile in its place, elsewhere 0 | 0.935 for the 128 | -6.62 +- 0.78 |
| nameless free table of the rung of the 128 | large tiles home (any turn), the 128 touching the 256, elsewhere 0.5 | 0.958 (0.9956 with no condition) | -2.50 +- 0.27 |
| named table, top row fixed, 1024 512 256 free | whole formation in order, elsewhere 0.3 | 0.946 | -0.98 +- 0.25 |

The nameless table makes the 128 more often (+0.17 +- 0.08) and hands over worse boards. At the moment the 128
is made: home in order with the 128 beside the 256 in 65.8% of its games against 79.7% for the player; the second
row on the other side with the 128 beside the 1024 in 26.7% against 12.4%; large tiles off their cells 3.9%
(those win 16%) against 5.7% (54%). True scrambles of the order are rare (0.7%). A table without names cannot
tell the second row slid across from the mirror image of home, and what it calls "elsewhere" is a wreck.
Asked on every board with seven large tiles it loses 30 points: the count of large tiles does not say which rung
the board is in.

So: the only sound goal of a table is the final win (the stage tables have it), and freedom has to be given
inside such a table. With names, freedom costs states: the three largest tiles fixed and the next four free in
the rung of the 128 is 4.9e11 states with layers of 18 GB.

Why the record program can leave its large tiles nameless: its tables end at a big merge (a second 2048, 1024 or
512 made anywhere). There the lower board has just collapsed and a search brings the large tiles together. A
table that ends inside the squeeze, on a board full of large tiles, has no such room.

The small model in the hard class (four large tiles in a row, goal a 128, best free play): after 12 moves the
row is whole in 34% of the games and the tiles form a 2 by 2 corner block in 20%; over all boards the row holds
24.5% and the corner block 17.2%. In the easy class the row stayed home on 89% of the boards. Best play of the
last stage re-forms the large tiles. With the tiles frozen the row is the best layout, which is why every
player without that freedom uses it.

When best play moves a large tile (small model, share of the moves made from a board with that many empty cells):
easy class 7.4% on a full board, 4.9% with one empty cell, 1.6% with two; hard class 5 to 7% at every count.
The real player before the 2048 is on a full board before 8% of its moves and moves a tile of 64 or more there
without a merge in 0.6% of them.

### 9.39 The cost of a rigid rule shows in the plan, not in the forbidden moves (Lean agent, 2026-11-21)

Wind tunnel: 3x3 to 512, the smallest board with a 4x4-like end (one free cell when every chain tile is held). It has 15.8 M states and an optimal P of 73.677%. Tools: solver/src/bin/hazard2.rs (deaths by build step) and solver/src/bin/tunnel.rs (decisions), on /mnt/steamlibrary/g2048math.

1. **The decision identity.** P_opt - P_rule = the sum, over the states the rule player visits, of its visit mass times V*(s) - Q*(s, its move). Each term is one decision, weighted by how often it is reached and by its exact value gap. This is the right way to say where a player loses. A table of deaths by build step says where games end, not where they were lost.
2. **The corner lock** keeps the largest tile in a corner whenever it can. It costs 0.090 points. Its deaths sit in the build of the 32 (+0.21, with the 256, 128 and 64 held, the place of the 2048 build on 4x4), and it gives 0.18 back at the end. By the identity, the 32 build's own decisions carry only 0.0076. The cost is made earlier: 0.042 in the stage where the 64 is the largest tile, 0.015 in the build of the 128, 0.012 in the stage of the 128 and 0.009 in the build of the 64.
3. **The forbidden moves carry about 0.004 points of the 0.090.** The rest is the rule player changing its plan before the rule binds. In the top stage-64 boards the 64 is not even in a corner yet.
4. **The step-off.** A chain tile below the head (the 64 or the 128 under the 256) steps one cell off the wall in a row shift. The head stays, and a tile lands next to its twin. It is 91% of the 32 build's share (0.0070 points) and 59% of the stage-64 share. Example: 256 128 4 / 64 2 2 / 4 2 4, right gives 256 128 4 / . 64 4 / 4 2 4 (Q* 0.0995 against 0.0751). It needs block formation, so on 4x4 it is parked with b20.
5. **Smaller boards.**
   - 3x3 to 256: the corner lock costs 0.072 points and shaping the arrival board for the next stage 0.0023.
   - 2x4 to 128: the same costs are 0.22 and 0.044.
   - A stage-greedy player, which plays each stage for its own goal, loses 0.002 points on 3x3 to 512.
   So the hand-over between stages is worth almost nothing on these boards.

Reading for 4x4. A rule measured by where games die will point at the wrong build. A rule that looks harmless in the late builds can cost its whole price in the early ones, through the plan it forces. Price rules with the identity on the rule player's own visits.

### 9.40 Each ply pays where a death is that many moves away; what depth leaves is in the mid builds (Lean agent, 2026-11-21)

Wind tunnel 3x3 to 512, optimum 73.68%. The players are depth-k expectimax with one fixed evaluation: empty cells + 2 x monotone lines + 1 x a corner snake gradient, win +1000, dead -1000. Their values are exact (solver/src/bin/depth.rs). With V* as the evaluation, depth 1 is exactly optimal, which checks the code.

| Depth | 1 | 2 | 3 | 4 | 6 | 8 |
|---|---|---|---|---|---|---|
| P (%) | 0.016 | 2.40 | 4.47 | 10.48 | 31.23 | 36.69 |

Decision cost (identity of 9.39) per 100 games entering each segment:

| Segment | k=1 | k=2 | k=3 | k=4 | k=6 | k=8 |
|---|---|---|---|---|---|---|
| stage 128 (building the 256) | 59.4 | 29.7 | 24.2 | 18.9 | 8.4 | 2.5 |
| build 128 | 48.7 | 20.9 | 16.4 | 10.7 | 5.5 | 3.2 |
| build 64 | 42.4 | 32.0 | 29.8 | 25.1 | 17.4 | 16.1 |
| build 32 | 20.5 | 16.3 | 14.2 | 13.5 | 8.3 | 9.2 |
| build 16 | 22.4 | 20.6 | 22.4 | 19.8 | 7.1 | 5.8 |
| build 8 | 12.1 | 9.5 | 7.7 | 3.8 | 2.2 | 1.5 |
| end | 18.4 | 5.8 | 0.5 | 0.25 | 0.18 | 0.05 |

1. Each ply pays where a death is about that many moves away. Plies 2 and 3 clear the end. Ply 4 clears the build of the 8. Plies 5 and 6 clear the builds of the 16 and 32. Plies 7 and 8 clear the stage and the build of the 128.
2. At depth 8 the residue (37 points) sits in the builds of the 64 and the 32: 15.5 and 8.4 points. These are the second and third tiles below the head, the places of the 4096 and 2048 builds on 4x4. Their cost per entering game falls slowly or stops falling with depth (build 64: 25.1 at k=4, 16.1 at k=8; build 32: 8.3 at k=6, 9.2 at k=8).
3. Fixed simple evaluations are far from the optimum on this board. Empty cells with monotone lines alone never pass 0.015% at depth 1 or 7.2% at depth 3. So the levels say little about 4x4 players. The order of where plies pay is the transferable part.

Reading for 4x4. The record player's d4 to d8 gain sits in the 8192 to 1024 builds, and our gap to d8 in the 2048 and 1024 builds. The tunnel agrees that the mid builds are the last thing depth fixes, and that past a point they need more than depth with a fixed evaluation.

### 9.41 The mid-build loss is the evaluation's plan, not the horizon: exact values there recover 82 to 84% at depth 4 (Lean agent, 2026-11-21)

Wind tunnel 3x3 to 512 with the depth-k players of 9.40. V* is mapped to 1000 (2V* - 1) at the leaves, on the scale of the terminal values.
- Arm a uses V* only at leaves in the builds of the 64 and 32.
- Arm b uses V* everywhere except there.

| Player | P (%) | Build 64 cost | Build 32 cost |
|---|---|---|---|
| Depth 4, heuristic | 10.48 | 17.87 | 7.83 |
| Depth 4, arm a | 26.51 | 0.00 | 4.18 |
| Depth 4, arm b | 40.24 | 24.18 | 6.93 |
| Depth 8, heuristic | 36.69 | 15.52 | 8.37 |
| Depth 8, arm a | 60.05 | 0.00 | 4.29 |
| Depth 8, arm b | 53.98 | 15.39 | 3.98 |

1. Exact values at the leaves of the two builds remove their loss at a fixed depth. The 4.2 points left in the build of the 32 come from leaves that cross into the build of the 16, where the heuristic stays. Exact values everywhere else leave the build of the 64 as bad as before (15.4 against 15.5). So the loss is the evaluation's plan for those builds. More depth does not repair it.
2. **What the exact plan does there.** I took the depth-8 decisions in the two builds by mass times gap, 23.9 points in all.
   - V* seals the chain. It leaves fewer empty cells next to the chain tiles: 0.36 against 0.72 in the build of the 64, and 0.25 against 0.85 in the build of the 32. It also leaves a few fewer empty cells overall (1.67 against 1.83) and merges a little later.
   - That class carries 8.65 of the 23.9 points. Example: 256 128 32 / 16 8 8 / 2 2 2. V* plays left, giving 16 16 . under the 256 128 with the hole under the 32. The heuristic plays right, leaving the hole under the 256.
   - On another 15 to 18% of the cost, the heuristic moves the 256 out of its corner where V* keeps it.
   - The rest is spread over which small tiles merge where, with no feature that stands out.
3. **For 4x4.** The 2048 and 1024 build gap is a question of the evaluation, the network or the tables, not of search depth. This agrees with the closed --plysum and rung 5 lines (11.19). The sealing preference is the opposite of the record player's packing in 11.21. Their d8 packs the second row toward the tail, and ours already packs toward the 16384. So sealing is not a new 4x4 lever by itself. The lever is an evaluation trained or solved for those builds.
   Measured on 4x4 (techniques agent, 2026-11-21, tech_seal/seal.py, ours r4_s30009-17 against the record player's d8 traces). Both players already seal the chain. With the chain taken as 2048 and up, empty cells next to it per board are 0.10 (ours) against 0.08 (d8) in the build of the 2048, and 0.06 against 0.07 in the build of the 1024. With the chain from 512 and up they are 0.14 against 0.10. Won and lost games differ by 0.01 at most. The d8 boards hold 0.9 fewer empty cells (1.27 against 2.17 in the build of the 2048), and all of that difference sits away from the chain. Its top 4 tiles form the 2x2 corner block on 97% of boards, against 0% for ours. So on 4x4 the 3x3 sealing gap (0.36 against 0.72) does not exist, and the difference is the block shape. Steering our player into the block fails (same day, tech_blk/). No single legal move forms the block from our boards, so a root tie-break never acts. A search-leaf bonus for the block forms it only once the bonus outweighs the network: at 25% of the mean score the block is on 12% of the 2048-build boards and survival to +3072 drops 7.9 +- 2.7 points. At a bonus of 1e6 it is on 87% and survival drops from 85% to 20%. The block needs an evaluation that values it, not a push from outside.

### 9.42 A learned evaluation for the mid builds: exact labels recover 81%, rollout labels 40% at a million labels (Lean agent, 2026-11-21)

Wind tunnel 3x3 to 512, arm a of 9.41. The evaluation in the builds of the 64 and 32 is now a fitted n-tuple instead of V*: a bias plus, over the 8 symmetries, an edge line, a middle line and a 2x2 square, 12,001 weights. It is fitted by ridge least squares.
- Training states are drawn from the depth-8 heuristic player's visits to those builds: 995 k distinct states, very uneven. 1e6 draws give 61.8 k distinct states, 1e5 give 19.8 k and 1e4 give 4.9 k.
- Rollout labels are drawn exactly as Binomial(r, V^pi(s)) / r. V^pi is the heuristic player's exact value from s, so these have the same distribution as r real rollouts.

Share recovered of the exact arm's gain in P. At depth 4 the gain is from 10.48 to 26.51%, at depth 8 from 36.69 to 60.05%.

| Labels | Depth 4 | Depth 8 | P at depth 8 |
|---|---|---|---|
| V*, 1e4 | -9% | 3% | 37.31% |
| V*, 1e5 | 38% | 65% | 51.77% |
| V*, 1e6 | 56% | 81% | 55.69% |
| 1 rollout, 1e4 | -64% | -119% | 8.96% |
| 1 rollout, 1e5 | -23% | -41% | 27.05% |
| 1 rollout, 1e6 | 42% | 40% | 46.03% |
| 8 rollouts, 1e5 states | 29% | 16% | 40.36% |

1. A small linear n-tuple fitted on exact values carries most of the plan. It recovers 81% at depth 8 with 1e6 labels, and its error against V* is 0.055.
2. Rollout labels from the weak player teach that player's own value V^pi. Its mean is 0.405 against 0.638 for V*, and its error against V* is 0.26. Even so, search over it improves on the heuristic at 1e6 labels, by 9.3 points of P at depth 8 and 40% of the gap. This is policy improvement through search on V^pi.
3. With fewer labels the rollout fit is worse than the hand-made evaluation it replaces, down to -119% at 1e4. The break-even is near 3e5 labels.
4. At an equal number of rollouts, more states beat more rollouts per state: 1e6 states with 1 rollout recover 40% at depth 8, and 1e5 states with 8 rollouts recover 16%.

Reading for 4x4. A rollout fine-tune of the networks agent's evaluation on the 2048 and 1024 builds can work in principle, but only with enough distinct boards. On this 9-cell board that means about 1e6 rollouts on as many distinct states. It gets half of what exact labels get, because it learns the rollout player's value, not the best value. Iterating should help: the improved player gives better rollouts. That was not tested here.

### 9.43 Which labels are cheapest: TD(0) on played games and many cheap rollouts beat expensive rollouts; fitted search values fail (Lean agent, 2026-11-21)

Same tunnel, fit and arm as 9.42. Recovery is again the share of the exact arm's gain: 10.48 to 26.51% at depth 4, 36.69 to 60.05% at depth 8. Every P is exact. Each fit is one draw of labels, so differences under about 5 points of recovery are noise.

CPU is measured on a real player: memoised expectimax with the heuristic at the leaves, one thread, a fresh table per move, timed over 3 games and 136 states in these builds. The figures are good to about 30%.
- A depth-8 move takes 0.69 s on average. A whole depth-8 game is 239 moves and 165 s.
- One depth-8 rollout from a state in these builds takes 5.4 s. One depth-2 rollout takes 1.0 ms.
- One search-value label takes 54 us at depth 2, 1.9 ms at depth 4 and 0.29 s at depth 8.
- Fitting takes seconds to 5 minutes. That is nothing next to the labels.

| Labels | Labels used | Depth 4 | Depth 8 | P at depth 8 | CPU for the labels |
|---|---|---|---|---|---|
| depth-8 rollout, 1 per state | 1e5 | -23% | -41% | 27.05% | 6 days |
| | 3.9e5 | 21% | 2% | 37.10% | 25 days |
| | 1e6 | 42% | 40% | 46.03% | 63 days |
| | 3.9e6 | 62% | 57% | 49.98% | 248 days |
| depth-2 rollout, 1 per state | 1e6 | 13% | -16% | 33.06% | 0.3 h |
| | 1e7 | 46% | 46% | 47.46% | 2.7 h |
| | 1e8 | 48% | 64% | 51.71% | 27 h |
| TD(1), Monte Carlo returns of whole games | 1e4 games, 3.9e5 labels | 3% | -11% | 34.19% | 19 days, 0 if the games exist |
| | 1e5 games, 3.9e6 labels | 58% | 54% | 49.38% | 191 days, 0 if the games exist |
| TD(0) on the same games, bootstrapped from the fit | 1e4 games | 58% | 55% | 49.63% | 19 days, 0 if the games exist |
| | 1e5 games | 58% | 64% | 51.55% | 191 days, 0 if the games exist |
| one round: fit (1e6 rollouts), play, relabel (1e6 rollouts), fit | 2e6 | 39% | 5% | 37.79% | 126 days |
| fitted depth-2 search value | 1e6 | -64% | -146% | 2.66% | 54 s |
| fitted depth-4 search value | 1e6 | -63% | -140% | 3.91% | 32 min |
| fitted depth-8 search value | 1e6 | -61% | -133% | 5.56% | 81 h |
| control: exact depth-2 search value, no fit | all states | 18% | 27% | 43.07% | |
| control: exact depth-8 search value, no fit | all states | 33% | 46% | 47.47% | |
| V* (9.42) | 1e6 | 56% | 81% | 55.69% | |

1. TD(0) is the cheapest label source when the games already exist. 1e4 games recover 55 to 58%. That equals Monte Carlo returns from 10 times as many games, and independent depth-8 rollouts at 10 times the label count. Bootstrapping removes the outcome noise that the 39 labels of one game share.
2. Labels inside one game are correlated, so Monte Carlo returns count as games, not as labels. 1e4 games give 3.9e5 labels and recover -11%, the same as 3.9e5 independent rollouts (2%). At 1e5 games the two again match (54% and 57%). So on these boards whole-game returns are worth as much as independent rollouts at equal label count, and they come free with the games.
3. When games must be played, rollouts of a weak fast player win by a wide margin. The depth-2 player wins only 8% from these states, and its value is far from V^pi (error 0.35). Even so, 1e8 of its rollouts recover 64% at depth 8 for 27 CPU hours. Depth-8 rollouts need about 4e6 labels and 248 CPU days for 57%. Only the ranking of sibling boards matters at the leaves, and the weak player's survival ranks them well enough. My prediction said under 15%. It was wrong.
4. Fitted search values collapse the player to 3 to 6%. The labels are sound: the exact depth-8 search values recover 46% when put at the leaves without a fit. The fit fails because the labels are on the heuristic scale. Deaths inside the horizon put -1000 terms into them, the fit error is 65 to 79, and the evaluation differences between sibling boards are a few units. A fitted search value needs a bounded target, such as a win or survival probability, before an n-tuple or a network can carry it.
5. Exact depth-8 values at the leaves (in effect a search 8 plies deeper in these builds) recover 46%. TD(0), depth-2 rollouts and V* fits do better (64%, 64% and 81%). So a learned value of the outcome is worth more than more depth on the heuristic. This agrees with 9.41: the loss is the plan.
6. One round of fit, play, relabel, fit lost ground: 40% after the first fit, 5% after the second at depth 8. The second fit learns V^pi1 on the boards that pi1 visits. The player that uses it then visits other boards, where that fit is poor. A second round needs the old labels kept, or a mixture of the two distributions.

Prediction check (journal 17:49 and 17:53). TD(0) was predicted the cheapest, and it was, by far more than predicted: 55% at 1e4 games against a predicted 0 to 20% at 1e5. The iteration was predicted at 55 to 65% and gave 5%. Search labels were predicted at 10 to 20% and gave a collapse, for the scale reason in point 4. Monte Carlo returns were predicted near independent rollouts at equal games. In fact they match independent rollouts at equal labels.

Reading for 4x4. On 4x4 the traces hold about 8,500 games of the player and millions of window boards in the 2048 and 1024 builds. TD(0) over those games, bootstrapped from the current network, is the first thing to run, and it costs no new play. Next is many cheap rollouts from a fast player (1-ply or 2-ply) on as many distinct boards as possible. Search-value labels on the GPU need a bounded target first, a win or survival probability, not the raw heuristic with its -1000 terms. Iterating needs the earlier labels kept.

### 9.44 A master's games teach the plan only with enough of them; with fewer, the boards off its path look too good (Lean agent, 2026-11-21)

Same tunnel, fit and arm as 9.43, with TD(0) on whole games. This tests the networks agent's block-state TD, which trains f94 on the record player's traces and ours.
- Four sources of games, each with 1e3, 1e4 and 1e5 games: the V* player (the master, like d8), the depth-4 heuristic player (like d4), our depth-8 heuristic player, and an even mix of depth 4 and depth 8.
- Each fit goes in arm a of the depth-8 heuristic player.
- The plan-switch rate is the overlap of the player's visit distribution in the builds of the 64 and 32 with the master's: the sum of the smaller of the two shares over all boards. The heuristic player has 0.147. With V* at the leaves (arm a) it is 0.794.
- The share of the player's visits that fall on any board the master visits is 0.92 for every player, so it does not separate them.

Recovery at depth 8 (depth 4), with the plan-switch rate at depth 8.

| Games | V* player | depth 4 | depth 8 (ours) | mix of 4 and 8 |
|---|---|---|---|---|
| 1e3 | -118% (-56%), 0.070 | -5% (11%), 0.249 | -103% (-38%), 0.073 | -19% (10%), 0.200 |
| 1e4 | -130% (-56%), 0.098 | 69% (31%), 0.356 | 26% (20%), 0.274 | 50% (16%), 0.324 |
| 1e5 | 87% (49%), 0.536 | 75% (51%), 0.331 | 66% (59%), 0.325 | 73% (58%), 0.340 |

P at depth 8 with 1e5 games: 56.95% from the master, 54.13% from depth 4, 52.08% from ours and 53.72% from the mix. The heuristic player alone has 36.69%, and V* at the leaves gives 60.05%.

Fit bias against V* on the depth-8 player's boards, weighted by visits. The bad boards are those with V* under 0.3, 9% of the visits.

| Fit | All boards | Bad boards | Other boards |
|---|---|---|---|
| master 1e3 | +0.099 | +0.562 | +0.051 |
| master 1e4 | +0.070 | +0.360 | +0.040 |
| master 1e5 | +0.018 | +0.217 | -0.003 |
| ours 1e4 | -0.215 | +0.013 | -0.239 |
| ours 1e5 | -0.221 | +0.010 | -0.245 |
| depth 4 1e5 | -0.450 | -0.034 | -0.494 |

1. A master's games do teach a weaker searcher a plan it can hold, but only with enough of them. At 1e5 games the master's TD fit is the best source of all: 87% at depth 8, above V* labels on our own boards at 1e6 (81%, 9.42). The player's plan-switch rate rises from 0.147 to 0.536, two thirds of the way to V*'s 0.794. The other sources give 0.33.
2. With 1e3 or 1e4 master games the player collapses to 6 to 9%, far below the heuristic alone. The cause is the boards off the master's path. The master never shows a bad board, so the fit has no weights that mark one. It overvalues the bad boards by 0.36 to 0.56, and the search steers into them because they look good. The plan-switch rate falls below the baseline (0.07 to 0.10).
3. Our own games and the depth-4 games are the reverse. They contain the bad boards and value them right (bias +0.01 to -0.03). But they value everything else too low, because they learn a weak player's value (-0.22 to -0.49). That costs less in play, because a search over a pessimistic fit stays safe. These sources help from 1e4 games on, and at 1e5 they recover 66 to 75%.
4. At 1e4 games one draw is noisy. Our own games recover 26% here and 55% in 9.43, with the same method and other games. At 1e5 the two draws agree (66% and 64%). The 1e4 column ranks nothing.
5. The answer to the question: the master's path teaches the plan, and the weaker searcher holds it once the fit has seen enough of the master's boards that the boards off the path stop looking better than they are. Below that the off-path boards are not just unlearned, they are learned wrong in the optimistic direction, and the search seeks them out.

My prediction said 20 to 35% from the master at 1e5 and "the off-path states stay unlearned". The first part was wrong (87%). The second part holds only below 1e5 games, and there the harm is larger than I said.

Reading for 4x4. The record player's traces are the master's path. Training f94 on them alone risks point 2: the boards f94's own search falls into are missing from the record games and will look too good. Mixing in our own traces supplies those boards with honest low values. So the networks agent's mix of record traces and ours is the right design. The thing to watch is the optimism on our player's losing boards: measure the fit's bias on boards from our lost games before the play test. In the tunnel the master's games paid at 32.8 k distinct boards (1e5 games) for 12,001 weights, and 15.6 k (1e4 games) was not enough. Below that the master's games need ours beside them.

### 9.45 Forced games do not cure the master fit's optimism; our own losing games do, and the three together are best (Lean agent, 2026-11-21)

Follow-up to 9.44 at 1e3 and 1e4 games.
- Forced games are our depth-8 player with V* at the leaves in the builds of the 64 and 32. It plays the master's plan with its own search and wins 60.05%.
- The mixes split the total games evenly between the sources.
- Two disjoint draws of games were taken at each size, because one 1e4 draw is noisy (9.44, point 4).
- Recovery is at depth 8. The bias is the fit's error against V* on bad boards (V* under 0.3) that our depth-8 player visits. The plan-switch rate is as in 9.44 (0.147 alone, 0.794 with V*).

1e4 games, the two draws:

| Source | Recovery | Bias on bad boards | Plan-switch |
|---|---|---|---|
| master alone | -130%, -115% | +0.36, +0.23 | 0.10, 0.11 |
| forced alone | -69%, -2% | +0.14, +0.12 | 0.17, 0.23 |
| master + forced | -30%, -70% | +0.15, +0.17 | 0.27, 0.18 |
| master + ours | 61%, 38% | +0.03, +0.03 | 0.36, 0.32 |
| master + forced + ours | 83%, 49% | +0.04, +0.03 | 0.39, 0.35 |
| ours alone (9.44, 9.43) | 26%, 55% | +0.01 | 0.27 |

At 1e3 games every source loses ground. The draws run as follows:
- master + forced + ours: -36% and -75%.
- master + ours: -110% and -77%.
- master alone: -118% and -74%.
- master + forced: -113% and -125%.
- forced alone: -130% and -106%.

At 1e3 the bad-board bias is +0.07 to +0.08 for the two mixes with our games, and +0.24 to +0.39 for the others.

1. Forced games do not fix the optimism. They carry it themselves (+0.12 to +0.29 on bad boards). V* at the leaves keeps the forced player on the plan, so it seldom reaches a bad board, and its games show few of them. Master + forced sits at +0.15 and still collapses.
2. Our own games fix it. Every mix that contains them brings the bad-board bias to +0.03 to +0.08. That is where play stops collapsing. At 1e3 and 1e4 games, every fit with a bad-board bias above +0.1 recovered under 0, and every fit with a bias under +0.04 recovered 26% or more. The rule does not hold at 1e5: the master fit there has +0.22 and recovers 87%, so the bias is a warning sign for small label sets, not a law.
3. With the bias fixed, the forced games add plan. Master + forced + ours beats master + ours in both draws, by 22 and 11 points, and has the higher plan-switch rate in both (0.39 and 0.35 against 0.36 and 0.32). It reaches 66% on average at 1e4 games, against 87% for the master alone at 1e5.
4. 1e3 games is too few for any source here (6,000 to 12,000 distinct boards for 12,001 weights).

The lesson for any label mix: the fit must see the boards the searcher itself falls into, with the values those boards really have. Only the searcher's own unforced games supply them. Plan games, master or forced, are worth adding only on top of that.

Prediction check (journal 20:3x). I said master + forced would recover 55 to 75% with the bias under +0.08. It gave -30% and -70%, with a bias of +0.15. Master + ours came in at 38 to 61% against a predicted 40 to 60%. The triple was predicted to sit between the two and was the best. "Every mix above the master alone at 1e3" was wrong for master + forced and forced alone.

Reading for 4x4. The block-state TD should keep our own unforced traces in the mix, at a share large enough that the bad-board bias on our lost games stays near 0. A's forcing arm (forced block play) adds value only next to those traces, not in place of them. The check before any play test is the fit's bias on boards from our lost games. In the tunnel, with 1e4 games or fewer, a bias above +0.1 meant collapse every time.

### 9.46 A prior makes small plan data safe: fine-tuned from our own fit, 1e3 master and forced games recover 70 to 90% (Lean agent, 2026-11-21)

The f94 case on 3x3. The prior is the TD(0) fit on 1e5 of our own depth-8 games. Alone it recovers 66% at depth 8, with plan-switch 0.325 and a bad-board bias of +0.01. The fine-tune works as follows:
- Online semi-gradient TD(0), 3 passes over the games, shuffled each pass. The target after the last state in the builds is the outcome.
- The step size is the move of V(s) per unit of TD error.
- Our own games in the mixes are fresh games (the 9.43 set), not the ones behind the prior.
- Recovery is at depth 8, in arm a as before. There are two disjoint draws per cell.

Part 1: triple mix (master, forced, ours in equal thirds).

| Games | Step 0.01 | Step 0.03 | Step 0.1 | From scratch (9.45) |
|---|---|---|---|---|
| 1e3 | 81%, 70% | 87%, 74% | 90%, 76% | -36%, -75% |
| 1e4 | 83%, 83% | 82%, 87% | 82%, 88% | 83%, 49% |

The plan-switch rate after the fine-tune is 0.35 to 0.45 in all 12 cells.

Part 2: share of our own games at step 0.03. The rest is split evenly between master and forced games.

| Share of ours | 1e4: recovery | plan-switch | bad-board bias | 1e3: recovery |
|---|---|---|---|---|
| 0 | 82%, 90% | 0.44, 0.39 | +0.14, +0.15 | 68%, 77% |
| 1/6 | 89%, 91% | 0.41, 0.42 | +0.07, +0.07 | |
| 1/3 | 82%, 87% | 0.38, 0.44 | +0.03, +0.04 | 87%, 74% |
| 1/2 | 82%, 83% | 0.37, 0.37 | +0.03, +0.06 | |
| 1 (ours only) | 66%, 69% | 0.32, 0.34 | +0.01, +0.00 | 46%, 67% |

1. A prior makes the small-data regime safe. From scratch, 1e3 triple-mix games lose ground (-36% and -75%). Fine-tuned from the prior, the same games recover 70 to 90%, at every step size tested. At 1e4 the fine-tune is also steadier than the fit from scratch (82 to 88% against 49 to 83%).
2. The prior keeps the plan switch and adds to it. The rate rises from 0.325 to 0.35 to 0.45. The master and forced games bring the plan. Fine-tuning on our own games alone leaves the player where the prior was (66% and 69%, plan-switch 0.33) and moves the values by only 0.01 to 0.04.
3. With a prior, the bad-board rule of 9.45 does not apply. Master and forced games alone (share 0) leave a bad-board bias of +0.14 and still recover 82 to 90%. The prior already holds the low values of the boards our search falls into, and a short fine-tune does not erase them.
4. The best share of our own games at 1e4 is 1/6: 89% and 91%, plan-switch 0.41 and 0.42. Shares from 0 to 1/2 all land at 82 to 91%, so the share matters little once the prior is in place, as long as it is below 1. These differences are near the draw noise.
5. The fine-tune at 1e4 games, step 0.03, gives 82% and 87%. The 1e5 master games from scratch gave 87% (9.44), so the fine-tune gets there with 10 times fewer plan games.

Prediction check (journal 21:2x and 21:4x). Safe at 1e3: right, and higher than the 60 to 75% I said. Step 0.1 at 1e3 leaking optimism: wrong, it was as good as the others. Share 0: predicted 60 to 80%, gave 68 to 90%. Ours only: predicted 66 to 75%, gave 46 to 69%. The plan games add 15 to 22 points on top of the prior, more than the 10 I predicted.

Reading for 4x4. Fine-tuning f94 from its weights on the record player's traces plus forced block games is the safe design even with few traces. The share of our own traces can be small (about 1/6). Our own traces alone teach nothing new, because f94 has already learned them. The step size is not critical in the range tested here. Watch that the fine-tune stays short: here it was 3 passes. I did not test long fine-tunes that could wash the prior out.

### 9.47 A mid-strength master moves the plan as well as V* or better; a master weaker than us dilutes it (Lean agent, 2026-11-21)

The 9.46 fine-tune (prior from our own games, step 0.03, 3 passes, two draws) with other players in the master slot. The mix is master 5/12, forced 5/12, ours 1/6. Recovery is at depth 8.

The 3x3 depth-4 heuristic player is not an analogue of the 4x4 d4. It wins 10.5% from the start, below our depth-8 player's 36.7%. The real d4 is stronger than ours. So I added a true mid-strength master: our depth-8 searcher with the share-1/6 fit of 9.46. It wins 57.8%, 78% of the optimum, close to d4's ratio to the record (70 to 74% against 87.67%). Like d4, it is a searcher with a learned evaluation.

| Master slot | 1e3 games | 1e4 games | Plan-switch at 1e4 |
|---|---|---|---|
| V* (9.46 and here) | 78%, 87% | 89%, 91% | 0.41, 0.42 |
| depth-4 heuristic (weaker than ours) | 90%, 79% | 84%, 75% | 0.34, 0.40 |
| depth-4 heuristic with 10% V* | 85%, 58% | 90%, 81% | 0.34, 0.35 |
| mid-strength master | 88%, 82% | 95%, 97% | 0.46, 0.40 |
| mid-strength master with 10% V* | 91%, 85% | 96%, 97% | 0.41, 0.39 |
| no master: forced 5/6, ours 1/6 | 73%, 78% | 92%, 94% | 0.42, 0.38 |
| mid master 5/6, ours 1/6, no forced games | 81%, 79% | 99%, 93% | 0.43, 0.42 |

1. A mid-strength master still moves the plan. At 1e4 games it gives 93 to 99% with or without forced games, above V* as master (89 to 91%). Its games come from a searcher like ours with a better evaluation. So they show the plan on the boards our searcher actually reaches, which the V* player's games do not.
2. A master weaker than our player teaches its own weaker plan. The depth-4 heuristic master gives 75 to 84% at 1e4, below the mix with no master at all (92 to 94%). Its games take the place of forced games and pull the fit toward its plan.
3. 10% V* data adds nothing that the noise shows: 96 and 97% against 95 and 97% with the mid master, and 90 and 81% against 84 and 75% with the depth-4 master.
4. At 1e3 games all sources land between 58 and 91%, and the draws differ by up to 27 points. The prior keeps every cell positive, but 1e3 ranks nothing.
5. The games that carry the plan come from a searcher like ours with a better evaluation. Our forced player (V* at the leaves) and the mid master (a learned fit) do equally well. The V* player itself does a little worse. A weaker searcher does worse still.

Prediction check (journal 22:3x and 22:5x). I predicted 78 to 88% for the mid master at 1e4, and it gave 95 to 97%. I predicted 60 to 75% for the depth-4 master, and it gave 75 to 90%. I predicted 0 to 5 points from 10% V*, and it gave 0 within noise. Two controls were predicted: forced plus ours with no master at 75 to 85% (it gave 92 to 94% at 1e4), and mid master with no forced games at 85 to 95% (it gave 93 to 99%).

Reading for 4x4. The d4 record-player traces are the right master data. d4 is stronger than our player and searches the way ours does, so it is the mid-strength master of this test. The tunnel says its traces alone, with about 1/6 of ours on top of f94, move the plan as far as forced games or further. A small share of d8 traces adds nothing measurable here. One caution: data from a player weaker than ours should stay out of the master slot.

### 9.48 Where the depth-8 player loses, and which conditional changes are safe: cornered boards hold 35 of the 37 points (Lean agent, 2026-11-22)

Same tunnel. The base is the depth-8 heuristic player (36.69%). For each class of boards I change only the moves on that class, in one of two ways:
- opt: the V*-optimal move.
- imp: the move that is best under Q^pi of the base, that is, best when the base plays on afterwards.

P is exact. The change always equals the identity sum over the new player's visits of mu'(s) A^pi(s, move), to every printed digit (34 of 34 cases). MATH.md Lemma 149 (Cond.lean) proves that imp cannot lower the value at any state, and that such changes stack.

| Class | Visits | opt | imp |
|---|---|---|---|
| stages 2 to 16 (codes 101 to 104) | 30 | -0.0001 | +0.0000 |
| stage 32 (building the 64) | 13.2 | +0.0008 | +0.0012 |
| stage 64 (building the 128) | 24.5 | +0.034 | +0.060 |
| stage 128 (building the 256) | 49.5 | +1.81 | +1.59 |
| build 128 (sum 256 to 383, 256 present) | 37.4 | +1.43 | +5.62 |
| build 64 | 27.0 | +19.04 | +17.35 |
| build 32 | 12.0 | +9.72 | +9.30 |
| build 16 | 5.4 | -1.92 | +4.05 |
| build 8 | 2.5 | +1.10 | +1.96 |
| build 4 | 1.2 | +1.66 | +1.66 |
| build 2 | 0.6 | +0.31 | +0.31 |
| end | 6.8 | +0.03 | +0.03 |
| cornered boards (largest tile alone in a corner) | 215 | +34.85 | +27.14 |
| loose boards | 31 | +4.23 | +3.62 |

Points of P. Visits are the expected number of decisions per game in the class.

1. The base loses its points on cornered boards. Optimal moves on them alone bring P from 36.7% to 71.5%, against 73.7% for the optimum. Loose boards account for 4.2 points. So the player's loss is the plan it follows while its corner holds, not the moment it loses the corner.
2. By build, the loss is in the builds of the 64 and 32 (19 and 10 points), as in 9.40 and 9.41. The stages before the 256 hardly matter: under 2 points together.
3. The V*-optimal move is not a safe local fix. In the build of the 16 it costs 1.92 points, because the optimal move there expects optimal play in the builds after it, and the base does not give that. The Q^pi-best move on the same boards gains 4.05. The same happens in a smaller way in the build of the 128 (opt +1.43, imp +5.62): imp is better there by a factor of 4.
4. In the builds of the 64 and 32, opt beats imp by 1.7 and 0.4 points. Where the base plays on well enough, the optimal move pays more than the best one-step fix.

Reading for 4x4. A conditional technique should be judged by its advantage under our own player's continuation, not against an ideal continuation. The identity measures that advantage per class, and Lemma 149 says changes judged this way stack safely. Measured against the best play, a fix for one build can lose points in the build after it.

### 9.49 A level jump at the arrival of the 256 does not rush the merge; the harm is at the next downward step, and a fitted value gains from an upward lift (Lean agent, 2026-11-22)

Same tunnel. The leaf is 1000(2v-1) on stage 128 and every segment after it, and the heuristic elsewhere. The jump adds +d to v on live boards with the 256 present. Won boards keep v = 1, so the jump makes an upward step at the arrival of the 256 and a downward step at the win. A second variant (JUMPWIN) also lifts won boards, so only the arrival step remains. The offset estimate is the mean TD change across the arrival minus the mean inside the stages, from 20,000 games of the depth-8 player.

Prediction (written first): the search rushes the 256 merge, P drops 2, 5 and 12 points, and the offset estimate removes the jump within 0.02. Only the last part held.

V* leaves, depth 4 / depth 8:

| Jump | P | 256 taken at once | 512 taken at once | sum at 512 arrival (d8) | decisions cost, stage 128 (d8) | decisions cost, end | plan overlap (d8) | estimate |
|---|---|---|---|---|---|---|---|---|
| 0 | 73.565 / 73.551 | 0.767 / 0.763 | 0.898 / 0.897 | 549.5 | 0.000 | 0.000 / 0.000 | 0.953 | +0.0000 |
| +0.05 | 73.392 / 73.407 | | | | 0.014 | 0.144 / 0.115 | 0.874 | +0.0502 |
| +0.1 | 72.226 / 73.107 | | | | 0.028 | 1.306 / 0.397 | 0.871 | +0.1004 |
| +0.2 | 70.071 / 71.052 | 0.804 / 0.758 | 0.415 / 0.591 | 577.7 | 0.205 | 3.432 / 2.256 | 0.861 | +0.2009 |
| +0.1, won lifted | 73.530 / 73.504 | 0.804 / 0.754 | 0.901 / 0.898 | 549.6 | 0.028 | 0.002 / 0.000 | 0.934 | +0.1004 |
| +0.2, won lifted | 73.501 / 73.307 | 0.804 / 0.758 | 0.901 / 0.898 | 549.6 | 0.205 | 0.002 / 0.000 | 0.930 | +0.2009 |
| +0.2, corrected by the estimate | 73.549 / 73.530 | 0.345 / 0.535 | 0.915 / 0.899 | 549.8 | 0.021 | 0.000 / 0.000 | 0.766 | -0.0009 |

The V* player itself takes the 256 merge at once 0.762 of the time (sum 277.4) and the 512 merge 0.897 (sum 549.6).

1. The search does not rush the 256. Its take-at-once rate moves by under 0.04 and the arrival sum by under 1. The loss sits at the other end. With a downward step at the win, the search delays the winning merge: taken at once falls from 0.90 to 0.59 at depth 8 and 0.42 at depth 4, and the 512 arrives 28 tile sum later. The end segment then costs 2.3 and 3.4 points of decisions, and its hazard rises from 14.1 to 17.4%.
2. A pure upward step at the arrival costs little: 0.04 and 0.24 points at depth 8 for +0.1 and +0.2, almost all in stage 128 (0.205 of the 0.244). So a step costs where the search must cross it downward. It avoids the crossing and pays for the wait.
3. The estimate finds the jump to 0.001, and one offset per stage brings P back within 0.02. The take-at-once rate of the 256 and the plan overlap still move a lot after the correction (0.535, 0.766). This is a tie effect: many moves have equal V* near the arrival, and a residual of 0.001 changes which one the search picks with no cost in P. So the timing and overlap measures are not damage measures by themselves. The decisions-cost column is.

Whole-game TD(0) fit (13.6 M labels from 1e5 games, rmse 0.248, bias -0.217), same depths:

| Offset | P | decisions cost: stage 128 / build 128 / end (d8) | hazard, build 128 | 512 taken at once (d8) | sum at 512 arrival |
|---|---|---|---|---|---|
| 0 (natural step -0.0233) | 1.995 / 17.086 | 20.73 / 7.45 / 0.005 | 6.99% | 0.784 | 546.8 |
| +0.0233 (estimate removed) | 2.052 / 17.561 | 20.55 / 7.30 / 0.013 | 6.71% | 0.548 | 567.5 |
| +0.1 | 1.924 / 18.109 | 20.23 / 7.07 / 0.25 | 5.83% | 0.602 | 571.9 |
| +0.2 | 1.881 / 18.254 | 19.79 / 6.97 / 0.99 | 5.10% | 0.610 | 578.6 |

4. The fit has a natural downward step of 0.023 at the arrival. Removing it gains 0.48 points at depth 8. Lifting further gains more: +1.02 at +0.1 and +1.17 at +0.2. The gain is in stage 128 and build 128 (hazard 6.99 to 5.10%). The end segment pays for it (0.005 to 0.99), as in the V* case.
5. Why a lift helps a fitted value. The fit is pessimistic (bias -0.217). Dead boards are anchored at 0 and won boards at 1, so a pessimistic fit sets live boards too close to death, and the search does not avoid death hard enough. A lift on live boards widens the gap to death and lowers the hazard. It also narrows the gap to the win and delays the winning merge. The TD change across a stage boundary does not see this error, because it compares fitted boards with fitted boards. The error that matters is against the terminal anchors. I have not yet tested this directly. The test is a lift on all live boards at once.
6. A fit made only from stage 128 onward, with the heuristic before it, has a downward step at the arrival of the 128 instead. That step cost 14.9 points in stage 64 and hid the jump effect. Mixed evaluations make the worst steps.

Reading for 4x4. f94's stage tables have level steps at their boundaries. A downward step stalls the search before the boundary. An upward one is cheap at the crossing and costs at the next downward step. Look first for downward steps at the later boundaries and at the win. A per-stage offset fitted to TD changes between stages removes the steps between stages, and on V* it restores P exactly. But it does not fix the level against death and the win. That needs a separate check, for example the hazard by build against a lifted copy.

### 9.50 A fitted value needs a death gap: dead leaves at -3.5 win-probability units add 10.7 points at depth 8 (Lean agent, 2026-11-22)

Same tunnel and the same whole-game TD(0) fit as 9.49 (rmse 0.248, bias -0.217). The leaf is 1000(2v-1) on every segment. A dead board is worth v = -c instead of 0 (env DEADC; inside the tree and at the leaves). Live and won boards keep their values. A uniform c is the same policy as lifting every live and won board by c, and DEADC=0.4,0.4 reproduces that lift to every digit. "c1 / c2" gives c1 to dead boards without the 256 and c2 to dead boards with it.

Prediction chain, all written first. The arrival lift of 9.49 was read as fit pessimism against the death anchor. Lifting all live boards (won boards at 1) then gave 18.70 and 19.51 at +0.1 and +0.2, and also lowered the deaths in stage 64 (12.21 to 9.44), which the arrival lift never touched. So the reading held. I predicted a peak near +0.2 to +0.3. With won boards lifted too, the gain kept rising far beyond that, so the bias is not the whole story.

| Death gap c | P, depth 4 / depth 8 | deaths in stages 32 / 64 / 128 (points) | hazard in builds 128 / 64 / 32 / 16 | end hazard |
|---|---|---|---|---|
| 0 | 2.00 / 17.09 | 4.05 / 12.21 / 27.15 | 7.0 / 16.2 / 12.6 / 12.7 | 39.8 |
| 0.2 | 2.46 / 20.56 | | | |
| 0.4 | 2.70 / 22.06 | 2.77 / 7.81 / 24.18 | 4.4 / 14.0 / 10.3 / 16.4 | 36.0 |
| 0.6 | 2.93 / 23.00 | | | |
| 0.8 | 2.92 / 25.15 | 1.54 / 4.34 / 22.34 | 3.6 / 12.4 / 8.9 / 16.3 | 36.9 |
| 1.6 | 2.96 / 26.93 | 0.96 / 3.44 / 20.58 | 2.9 / 12.0 / 8.8 / 17.1 | 35.1 |
| 2.5 | 2.75 / 27.26 | 0.62 / 2.91 / 18.30 | 3.2 / 12.7 / 9.2 / 17.2 | 35.4 |
| 3.5 | 2.54 / 27.82 | 0.50 / 2.65 / 17.14 | 3.1 / 12.7 / 9.3 / 16.8 | 35.5 |
| 5 | 2.60 / 26.32 | 0.44 / 2.27 / 11.08 | 5.6 / 16.9 / 10.5 / 17.0 | 36.8 |
| 100 | 1.54 / 19.01 | 0.04 / 1.23 / 11.10 | 4.9 / 23.0 / 13.6 / 14.8 | 50.1 |
| 3.5 / 0 | 3.21 / 22.41 | 0.50 / 2.65 / 16.68 | 8.6 / 18.3 / 12.8 / 13.4 | 41.2 |
| 3.5 / 0.8 | 3.18 / 26.00 | 0.50 / 2.65 / 16.75 | 4.7 / 14.6 / 9.3 / 17.5 | 38.0 |
| 3.5 / 1.6 | 3.07 / 27.01 | 0.50 / 2.65 / 16.84 | 3.7 / 14.0 / 9.2 / 17.9 | 35.9 |

Hazards in percent of the boards that arrive in the build.

1. A death gap of 3.5 raises the depth-8 player from 17.1% to 27.8%, and the depth-4 player from 2.0% to about 3.0% (best uniform gap near 1.6). The fit is unchanged. Only the value of death in the search changes.
2. The best gap is 16 times the fit's bias. So this is not a level correction. With a large gap, the search first ranks moves by the chance of dying inside its horizon, and the tree computes that chance exactly. The fit then only orders moves of equal risk. The tree's count of deaths is exact and the fit has an error of 0.25, so it pays to trust the count more. This matches 9.43, where the exact depth-8 search value without a fit recovered more than fitted search values.
3. By class, the early stages always gain. Deaths in stages 32, 64 and 128 fall from 43.4 points at c = 0 to 12.4 at c = 100. The late builds have an inner optimum. Hazards in builds 128, 64 and 32 are lowest between c = 1.6 and 3.5 and rise again after that. At c = 100 the build-64 hazard is 23% against 16% at c = 0. Build 16 is best at c = 0 (12.7% against 17%). Pure survival first keeps the game alive now and loses it in the plan stages later.
4. Splitting the gap by the arrival of the 256 loses. A smaller gap after the arrival raises the hazards in builds 128 and 64 much more than it helps build 16. My first per-stage reading used deaths by segment, and that reading was wrong: deaths in a segment grow when more games arrive there. Hazards are the right measure by class.
5. Part of the +0.2 arrival-lift gain in 9.49 is this same effect, because that lift also widened the gap to death after the arrival.

Reading for 4x4. In `src/search.rs`, a dead child counts as 0 (the `map_or(0.0, ...)` in `fchance` and `chance_raw`, and `unwrap_or(0.0)` in the last-ply path and in `fastgpu.rs`). The leaves are network values, and nothing sets the gap between death and a live leaf. The test is a dead value of -c in network units, at a few c, judged by hazard per build and not only by P. Odds are lower than on 3x3, because f94 is much closer to its optimum than this fit is (76% against 17% of a possible 74%). The depth-8 heuristic player here scores dead boards at -1000 against small heuristic values, and it reaches 36.7%, which fits the same reading, but I have not measured its gap. I give a gain above 0.3 points about 25%.

### 9.51 The death gap is a cure for leaf noise: V* plus random noise gains 2.5 to 7.5 points from it, and V* alone loses (Lean agent, 2026-11-22)

Same tunnel and death gap as 9.50. The leaf value is V* plus fixed noise per board (NOISE = sigma, mean 0, sd 1 times sigma, from a hash of the board) on live leaves. Dead and won boards stay exact. Sigma 0.25 matches the rmse of the TD fit of 9.50.

Prediction (written first): at sigma 0 every gap costs, about 3 points at 3.5. At sigma 0.25, P at c = 0 is 40 to 50%, the best gap is near 1 and gains about 3 points. At sigma 0.1 the best gap is 0.2 to 0.4 and gains under 1. The first two held. The size of the gains did not: they are 2.5 and 7.5 points, and the best gap is 1.6 at both noise levels.

| Leaves | c = 0 | c = 0.4 | c = 1.6 | c = 3.5 |
|---|---|---|---|---|
| V* | 73.68 / 73.68 (optimal by construction) | 73.57 / 73.60 | | 70.56 / 71.33 |
| V* + noise 0.1 | 40.84 / 63.84 | 44.22 / 65.83 | 45.34 / 66.31 | 41.36 / 65.28 |
| V* + noise 0.25 | 11.19 / 48.68 | 13.94 / 52.81 | 17.28 / 56.23 | 16.72 / 56.23 |
| TD fit (9.50, rmse 0.25) | 2.00 / 17.09 | 2.70 / 22.06 | 2.96 / 26.93 | 2.54 / 27.82 |

P in percent, depth 4 / depth 8.

Hazards in builds 128 / 64 / 32 / 16 at depth 8:
- noise 0.25: 3.6 / 6.5 / 6.6 / 3.7 at c = 0, and 1.9 / 5.2 / 3.7 / 2.9 at c = 1.6.
- noise 0.1: 1.4 / 3.2 / 3.3 / 2.7 at c = 0, and 0.8 / 2.5 / 2.4 / 2.0 at c = 1.6.
- Stage 128 deaths fall from 10.0 to 8.2 points (noise 0.25) and from 3.9 to 2.9 (noise 0.1).

1. With exact leaves, a death gap only costs: 0.07 points at c = 0.4 and 2.35 at c = 3.5. With noisy leaves it gains, and the gain grows with the noise: +2.5 points at noise 0.1, +7.5 at noise 0.25, and +10.7 for the fit. So the gap is a correction for leaf error, not for a level or a bias.
2. Why. The search takes a maximum over noisy leaves, so it favours leaves whose noise is high. Near-dead boards have true values near 0, so noise of the same size makes them look safe. Death inside the horizon is counted exactly by the tree. A larger gap puts more weight on that exact count and less on the noisy leaves.
3. With random noise, the gap helps every class: all the late-build hazards fall. With the fit, build 16 got worse (9.50, hazard 12.7 to 17%). So the fit's harm in the late builds is its structured error, not its noise. The noise model gives 48.7% at the fit's rmse, against 17.1% for the fit. The fit's error is mostly structured, and the death gap repairs only its noise part.
4. The best gap is about 1.6 at both noise levels and about 3.5 for the fit. It does not scale with sigma. On 3x3 this is about 1.6 to 3.5 times the full range of live values.

Reading for 4x4. The death gap should help any network leaf in proportion to its error near death. A first value to try is a dead child at minus 1.6 times the value range of live leaves at that stage. The cost with near-exact leaves is small at small gaps (0.07 points at 0.4) and large at large ones, so a sweep should start small. The structured error is the other half and needs its own repair, for example the TD fine-tune of 9.46 and 9.47 on the late builds.

### 9.52 Why the f94 stage offsets were flat: a step keyed on the tile sum cannot change a move, a step keyed on a tile can (Lean agent, 2026-11-22)

The networks agent found f94's stage offsets flat on 4x4: -0.02 +- 0.17 over 2,000 pairs, with 1,992 of 2,000 outcomes the same. My 3x3 jumps in 9.49 did change moves. The difference is the key of the step. A move does not change the tile sum, and the spawn adds 2 or 4 with a law that does not depend on the board. So at a fixed depth the leaves of every move have the same distribution of tile sums. MATH.md Lemma 150 (SumStep.lean) proves that a leaf offset keyed on the tile sum then shifts every move by the same amount. My 3x3 jump was keyed on the presence of the 256, and a merge creates that tile after one move and not after the others.

The lemma names the only ways out:
- A branch dies inside the horizon and gets no offset. This works like a change of the death gap.
- A won branch that is not lifted. This works like a drop at the win.
- A depth that differs by move. On 4x4 that means more plies on emptier boards and probability pruning.

Prediction (written first): +0.2 at tile sum S with V* leaves and won boards lifted costs under 0.05 points at depth 8. Without won boards lifted it costs about 2.5, like the tile-keyed jump. On the fit it gains 1 to 2 points, like a death gap of 0.2. All three held.

| Step +0.2 (whole game, depth 4 / depth 8) | P | where the cost or gain sits (decision cost, depth 8) |
|---|---|---|
| none, V* leaves | 73.677 / 73.677 | optimal |
| tile sum 256, won lifted, V* | 73.614 / 73.638 | builds 64 to 8, 0.037 together |
| tile sum 320, won lifted, V* | 73.615 / 73.639 | the same |
| tile sum 256, won not lifted, V* | 70.164 / 71.370 | end segment 2.27 |
| 256 tile, won lifted, V* (9.49, other segments) | 73.501 / 73.307 | stage 128, 0.205 |
| none, fit | 1.995 / 17.086 | |
| tile sum 256, won lifted, fit | 1.999 / 19.211 | build 128 hazard 6.99 to 5.26%, builds 64 and 32 hazards 16.2 and 12.6 to 14.8 and 11.1% |

1. With won boards lifted, the sum-keyed step costs 0.039 points, a sixth of the tile-keyed step. The small cost sits where the horizon holds a death (builds 64 to 8), as the lemma says.
2. Sums 256 and 320 give the same result. Every death those steps can reach sits at sums above 384, which both steps lift.
3. Without the win lifted, the step costs 2.31 points, all in the end segment. The drop at the win is move-dependent, because the winning merge happens after one move only.
4. On the fit, the sum-keyed step gains 2.1 points through the death gap after sum 256 alone. Stages before that do not move.

Reading for 4x4. f94's stage tables are keyed on the tile sum, so their offsets act only through deaths, the win and a depth that differs by move. That fits the 1,992 of 2,000 identical outcomes. Steps keyed on a tile can change moves. Examples are any table keyed on the largest tile, and the +42k jump at the 16384 arrival in the block-TD notes if its key is the tile and not the sum. I have not checked that key. Level work on 4x4 should look at those steps and at the death gap, not at sum-keyed offsets.

### 9.53 Shallower near the win: a small real gain on 3x3, and a larger separate lever, the delayed winning merge (Lean agent, 2026-11-22)

Question from the 4x4 UMPLY result. A 2-ply search on masked boards helps by stage from empty: +1.31 in the last band before 32768 and +0.60 in the band before it, but -0.74 one band earlier. Does the max over noisy leaves of 9.51 explain this?

Test 1, depth switches. The base is the depth-8 player with leaves V* + noise (9.51) or the TD fit. On one class at a time I play the depth-2, 4 or 6 move instead, and P is exact. The change equals its identity sum in all 108 cases.

| Class (base depth 8) | noise 0.1: d2 / d4 / d6 | noise 0.25: d2 / d4 / d6 | fit: d2 / d4 / d6 |
|---|---|---|---|
| stage 128 | -21.5 / -8.3 / -2.3 | -34.5 / -17.8 / -6.6 | -14.1 / -9.5 / -3.9 |
| build 128 | -20.6 / -6.8 / -1.7 | -36.0 / -17.4 / -5.7 | -5.9 / -3.7 / -2.1 |
| build 64 | -9.8 / -4.5 / -0.8 | -19.9 / -7.5 / -2.6 | -3.9 / +0.15 / +0.64 |
| build 32 | -7.0 / -2.8 / -0.9 | -7.1 / -3.5 / -0.25 | -4.9 / -3.0 / -1.1 |
| build 16 | -1.8 / -1.9 / -0.5 | -5.0 / -2.4 / -0.6 | -11.3 / -3.4 / -2.5 |
| build 8 | -1.6 / -0.03 / +0.003 | -1.3 / -0.18 / +0.06 | -6.0 / -2.5 / -0.3 |
| build 4 | -0.05 / +0.04 / +0.22 | -0.52 / -0.05 / +0.11 | -5.1 / -0.2 / -0.004 |
| build 2 | -0.03 / +0.22 / -0.00 | -0.08 / -0.10 / -0.01 | -0.87 / -0.03 / -0.006 |
| end | -0.47 / -0.64 / +0.06 | -1.08 / -0.63 / -0.10 | -0.32 / -0.04 / -0.02 |
| boards with 2 legal moves | -9.6 / -3.7 / -0.7 | -20.1 / -9.3 / -4.1 | -12.1 / -6.3 / -5.2 |
| boards with 3 legal moves | -15.2 / -5.7 / -1.4 | -26.5 / -13.0 / -3.6 | -10.5 / -6.2 / -2.2 |

Points of P. Build k has 512 - 2k to 512 - k of tile sum.

1. With random leaf noise, the 4x4 sign pattern appears. A slightly shallower search gains just before the win (depth 6 on build 4: +0.22 and +0.11, depth 4 on build 2: +0.22 at noise 0.1). It loses heavily one or two builds earlier. The gains are small, under a quarter of a point, and depth 2 never gains. Classes by number of legal moves show no gain at all.
2. The fit's structured error gives another pattern: the only gain is in build 64 (depth 6, +0.64), far from the win.

Test 2, the winning merge. Noise delays the merge that makes the 512. It is taken at once 0.57 of the time at depth 8 (noise 0.1) against 0.90 for the V* player, and the 512 arrives 20 tile sum later. This is the drop at the win of 9.49: the max over noisy live leaves lifts them above the exact value of a won board. I lifted only the won boards by w:

| Leaves | w = 0 | w = 0.1 | w = 0.2 | w = 0.4 | end decision cost (w = 0 to 0.4) |
|---|---|---|---|---|---|
| V* + noise 0.1 | 40.84 / 63.84 | 41.51 / 64.23 | 41.53 / 64.34 | 41.53 / 64.34 | 0.50 to 0.0001 |
| V* + noise 0.25 | 11.19 / 48.68 | 11.47 / 50.31 | 11.70 / 50.83 | 11.88 / 51.36 | 2.70 to 0.03 |

P at depth 4 / depth 8. At w = 0.4 the mean tile sum at the 512 arrival is 548 (V* player 550).

3. The won-board lift removes the end-segment loss completely: +0.50 points at noise 0.1 and +2.67 at noise 0.25. The decision costs in builds 4 and 2 do not move to four digits. So the shallow-search gain in builds 4 and 2 has another cause, which I have not found yet.

Prediction check. I predicted the switch gains in builds 4 and 2 and losses earlier at 65%. The sign held, but the size is far below 4x4. I also predicted that the won lift would gain 0.5 to 1 and 1 to 3 points: it gained 0.50 and 2.67. I predicted it would also remove the shallow gain, and it did not.

Reading for 4x4. The max-over-noise effect can explain a small part of the UMPLY pattern, not +1.31. A cheaper and larger check is the winning merge. Measure how often the 4x4 player makes the 32768 merge at once when it is available, against how often the search delays it. If it delays it, lift the won value in the search (a won leaf at 1 + w in win-probability units). On 3x3 that lift is free where the leaves are exact (w = 0.4 with V* leaves: 73.6774 at depth 8, the optimum 73.6774) and pays 0.5 to 2.7 points where they are noisy.

4x4 answer (networks agent, gate 3 traces, 2,000 games at rung 4). The 4x4 search has no win value either, and the 32768 merge is made at once in only 51.8% of games. But on 4x4 the wait is free: none of the 1,617 games with the merge available lost. All 383 losses came before any board offered a mergeable 8192 pair next to a 16384. On 3x3 the wait costs because the end segment is cramped (hazard 17 to 24% under noise). The 4x4 end is not. So the won lift has no target on 4x4, and the decisions that matter there come before the 8192 pair.

Correction, same day: the near-win gain is one board and one noise draw. In build 4, 0.170 of the 0.197 points come from a single board, 256 64 8 / 128 32 8 / 4 2 2 at sum 504, which 20% of games visit. Its two best moves are close in V* (0.9186 and 0.9101). The noisy depth-8 values (1.061 and 1.066) put them in the wrong order and the depth-6 values do not. The exact depth-8 search picks the right move, so depth is not the cause. With three more noise seeds (noise 0.1, base depth 8):

| Switch | seed 0 | seed 1 | seed 2 | seed 3 | mean |
|---|---|---|---|---|---|
| depth 6 on build 4 | +0.22 | -0.45 | +0.18 | -0.07 | -0.03 |
| depth 4 on build 4 | +0.04 | -0.20 | -0.10 | +0.32 | +0.01 |
| depth 4 on build 2 | +0.22 | +0.04 | +0.04 | -0.07 | +0.06 |
| depth 4 on build 128 | -6.8 | -7.9 | -8.1 | -8.1 | -7.7 |

So finding 1 does not stand. A shallower search gains nothing near the win on average, and its losses earlier are the same for every seed. The 3x3 end is a narrow funnel where a few boards carry most of the mass, so one fixed noise draw decides the sign. This fits the corrected 4x4 map, where the late-band gain was selection and the gated arm from 32256 is flat (+0.22 +- 0.60). A test on 3x3 near the win needs several noise draws.

### 9.54 The build steps after the big tile: V* holds a 2x2 corner block, and a block-keeping filter gains 3.5 and 7.0 points applied only after the arrival (Lean agent, 2026-11-22)

Question: the 3x3 analogue of the 4x4 steps before the 8192 pair. After the 256 arrives, the builds of the 128, 64, 32 and 16 hold most of the depth-8 heuristic player's loss (9.48). What does the optimal player do there that ours does not?

Method. For every board in builds 128 to 16 I dumped the visit mass of the V* player, of the depth-4 and depth-8 heuristic players and of the depth-8 fit player, and Q* of each move (DUMPQ). Shape of a cornered board: the cells of the second, third and fourth tiles. A and B are the two edge cells next to the corner, C is the centre, and a and b are the far cells of the two edges. A move is "into" if it pushes toward the corner of the big tile and "away" otherwise.

| Build | V*: block ABC / line (A then a) | depth-8 heuristic: ABC / line | depth-8 fit: ABC / big tile out of its corner |
|---|---|---|---|
| 64 | 0.27 / 0.04 | 0.19 / 0.30 | 0.10 / 0.51 |
| 32 | 0.48 / 0.00 | 0.15 / 0.37 | 0.26 / 0.43 |
| 16 | 0.64 / 0.00 | 0.21 / 0.34 | 0.33 / 0.39 |

Shares of each player's visits in the build.

1. The V* player builds a 2x2 block in the corner. The second and third tiles go on both edge cells next to the big tile, and the fourth tile goes in the centre. A line along one edge almost never appears. The heuristic plays lines a third of the time. The fit mostly loses the corner instead.
2. For the heuristic, 69 to 86% of the decision cost in these builds falls on moves where both its move and the V* move keep the big tile in the corner. The largest class is an away move where V* pushes into the corner: 6.7 of 15.5 points in build 64 and 4.8 of 8.4 in build 32. In the top cases the away move pulls the second tile off the cell next to the big tile, or skips the merge next to the block.
3. A hard ban on away moves is a disaster: -14 to -37 points on every class, for both players. V* itself pushes away on 31% of its cornered build-64 visits.

The filter k8: the depth-8 move among the moves after which the big tile is in a corner and a tile of the second-largest value is next to it on an edge. If no move qualifies, any move is allowed. Exact P, changed on one class at a time:

| Class | heuristic (base 36.69) | fit (base 17.09) |
|---|---|---|
| stage 64 (building the 128) | -0.55 | -1.30 |
| stage 128 (building the 256) | -2.90 | -3.21 |
| build 128 | +0.12 | +0.79 |
| build 64 | +1.08 | +4.66 |
| build 32 | +1.09 | -0.09 |
| build 16 | +0.73 | -0.26 |
| every board | -3.80 | +5.10 |
| builds 128 to 16 together | +3.54 | +6.85 |
| builds 128 and 64 together | | +7.00 |

4. The filter pays after the big tile arrives and costs while the big tile is being built. On every board together it loses 3.8 points for the heuristic. Applied only after the arrival, it gains 3.5. Judged on one average, the filter would have been dropped.
5. The gains stack better than additively: +3.54 against a sum of +3.02 for the heuristic, and +7.00 against +5.45 for the fit. Keeping the block in build 128 makes the later builds easier.
6. The two players gain in different places. For the heuristic, which keeps its corner but plays lines, the gain is in builds 64 to 16. For the fit, which loses the corner, almost all of it is in build 64.

Prediction check. I predicted that more than half of the cost sits on corner-keeping moves, and that V* holds the block more often. Both held. I predicted that the "into" rule would gain 3 to 6 points, and it lost everything. I gave the block filter 50% for +2 to +5 on the heuristic. It gave +3.5 stacked.

Reading for 4x4. The analogue is a root filter applied only after the 16384 arrives: keep the 16384 in its corner with the largest other tile next to it on an edge. On 4x4 the block is 2x2 or larger. Do not apply the filter while the 16384 is being built. Judge it by build after the arrival, and stack the builds where it pays. A strong player probably keeps its corner already, so the 4x4 gain should be much smaller than on 3x3. I give a gain above 0.3 points about 30%.

### 9.55 While the big tile is being built, V* puts the second tile in the far corner of the same edge, not next to the big tile (Lean agent, 2026-11-22)

Question: why does the block filter of 9.54 cost 2.9 points in stage 128 (building the 256), and what does V* do there? Same dump method, now for stages 64 and 128.

| Segment | V*: 2nd next to the big tile / 2nd in the far corner of the same edge / big tile out of its corner | depth-8 heuristic: same |
|---|---|---|
| stage 64 (building the 128) | 0.90 / about 0.08 / 0.01 | 0.98 / 0.01 / 0.01 |
| stage 128 (building the 256) | 0.15 / 0.77 / 0.06 | 0.94 / 0.01 / 0.03 |
| build 128 (after the 256) | 0.42 / 0.51 / 0.02 | 0.80 / 0.08 / 0.05 |
| build 64 | 0.78 / | 0.89 / |
| build 32 and 16 | 0.86, and 0.13 with the big tile on the edge next to the corner that holds the 2nd | about 0.80 |

Shares of visits. In stage 128, 57 of the 77% have the third tile in the cell between the two corners. The edge then reads big, third, second, for example 128 16 32. The second tile in the far corner grows toward the big tile.

1. While the 128 is being turned into a 256, the V* player builds the new tile in the other corner of the big tile's edge, three quarters of the time. The heuristic keeps a monotone edge (big, second, third) 94% of the time. This is a two-corner plan: the edge is not monotone, because the chain that makes the second 128 grows from the far end.
2. Once the 256 is made, V* goes back to the 2x2 corner block of 9.54 within one or two builds (build 64: second tile next to the big one 0.78; builds 32 and 16: 0.86).
3. The block filter demands a second tile next to the big one. That forbids the two-corner plan, so the filter can only cost in the stage where V* uses that plan. That fits its -2.9 and -3.2 points in stage 128. The direct check of which forbidden moves carry the cost is not done.
4. For the heuristic, the monotone plan in stage 128 costs little in exact terms. 9.48 measured only +1.8 points from optimal moves there with the heuristic playing on. So the two-corner plan is how V* builds the tile. The heuristic's failure is in the builds after the tile, as in 9.54.
5. Forcing the filter on the V* player itself would cost it 4.9 points in stage 128, 2.2 in build 128 and 7.5 in build 64, summed over its own decisions. A few boards carry this, under 6% of its moves. So the filter is a fix for weak players, not a rule of optimal play.

Reading for 4x4. A shape filter must match the phase. A rule that keeps the second tile next to the big one fits after the arrival and is wrong while the next big tile is being built. On 4x4 the edge is longer, and the analogue of the far-corner build is not settled. Check it in the traces: while the 32768-chain tile is being built, is the new chain started from the far end of the big tile's edge or next to the big tile? This matters for the techniques agent's --tkeep, which should stay off while the big tile is being built.

### 9.56 Leaving the corner after the arrival: on 3x3 the deeper search is usually right to leave, and the wrong exits come from the leaf (Lean agent, 2026-11-22)

Question, from 4x4. Right after the arrival of the 16384, our player moves it out of its corner, though the network leaf alone keeps it there 72.8% of the time. On 3x3, the same comparison can be scored against V*. I took cornered boards in the builds after the 256 where the depth-8 player's move takes the 256 out of its corner. For those boards I checked what a shallower player does and what V* does.

| Player, build | depth-8 exits / cornered visits | shallower player keeps | V* keeps | V* best keep minus the exit | exit cost (points) |
|---|---|---|---|---|---|
| fit, build 128 | 0.066 | depth 1: 0.44, depth 4: 0.26 | 0.38 | -0.087 | 0.70 |
| fit, build 64 | 0.053 | depth 1: 0.17, depth 4: 0.15 | 0.32 | -0.072 | 1.00 |
| fit, build 32 | 0.041 | depth 4: 0.37 | 0.57 | +0.089 | 1.91 |
| heuristic, build 128 | 0.006 | depth 4: 0.32 | 0.43 | -0.042 | 0.16 |
| heuristic, build 64 | 0.009 | depth 4: 0.33 | 0.57 | +0.015 | 2.37 |
| heuristic, build 32 | 0.012 | depth 4: 0.32 | 0.39 | +0.082 | 1.56 |

V* gaps are in win probability and averaged over the exit boards. Exit cost is the summed V* loss of the depth-8 move on those boards.

1. On 3x3 most exits just after the arrival are right. In build 128, V* also leaves the corner on 62% of these boards for the fit and 57% for the heuristic. On average the exit is worth more than the best corner-keeping move (-0.087 and -0.042). A shallower search keeps the corner more often and is wrong more often there.
2. The exits that cost points come one or two builds later: builds 64 and 32 for the heuristic, build 32 for the fit, 1.6 to 2.4 points each. In build 32, the fit overvalues the exit boards by +0.22 at depth 1 and +0.23 at depth 8, against +0.05 and 0.00 for the keeping move. So the wrong exits come from a leaf that overvalues boards with the big tile out of its corner, at every depth. They do not come from a search that overrules a correct leaf.
3. On the boards where depth 8 leaves, depth 1 keeps the corner 44% of the time and depth 4 26% (build 128, fit). Deeper search leaves more often, and its choice is closer to V*.

Reading for 4x4. "The leaf keeps, the search leaves" is not by itself a sign that the search is wrong. On 3x3 the search is usually the one that is right just after the arrival. The 4x4 test is the result of the exits, not who chose them. Restrict the exit on those boards (--tkeep from the arrival up to near 20480) and measure by build after the arrival. Judge it against a gate that starts at the exit boards. If the restriction loses, the exit is the plan, and the corner is retaken near 20480 on purpose.

Addendum (the 4x4 depth pattern). On 4x4 exit boards, the leaf leaves 27%, 3-ply 77%, 4-ply 100%, and d8 never leaves. On 3x3, starting from the boards where the depth-4 player leaves:

| Player, build | depth-4 exits / cornered visits | depth 8 keeps | V* keeps | V* loss: depth-4 move / depth-8 move (points) |
|---|---|---|---|---|
| fit, build 128 | 0.098 | 0.31 | 0.38 | 0.92 / 0.31 |
| fit, build 64 | 0.040 | 0.25 | 0.43 | 0.30 / 0.12 |
| heuristic, build 128 | 0.006 | 0.18 | 0.36 | 0.62 / 0.30 |
| heuristic, build 64 | 0.010 | 0.19 | 0.41 | 1.43 / 0.67 |
| heuristic, build 32 | 0.011 | 0.19 | 0.42 | 0.47 / 0.29 |

On 3x3, depth 8 mostly leaves with depth 4 and loses half as much on those boards. V* keeps the corner on 36 to 57%. So the 3x3 pattern runs from the leaf to depth 4 and stops there: depth 8 does not turn back to keeping. On 4x4, d8 is macroxue's player at depth 8 with its own evaluation, not f94 searched deeper. Its 0% shows that its evaluation can play cornered. It does not show that our 4-ply exits are wrong for f94's own continuation, which is the sense of Lemma 149. The test that forbids the exit decides that.

### 9.57 What a block fine-tune must change: on 3x3 it helps after the arrival and harms before it, own games beat filtered games, and the level step at the arrival decides the rest (Lean agent, 2026-11-22)

Question. Can a TD fine-tune on games of the block-filtered player move the filter's knowledge into the value? And which games, and which stages, should it touch? This is the 3x3 model of the 4x4 block TD line (f94 on d8 and forced games with 1/6 own games).

Setup. The prior is fw_all, the TD value of the depth-8 heuristic's games. Games: 2e4 each, seed 11, whole game. They come from the fit with k8 on builds 128 and 64 (P 24.1%), the fit alone (17.1%), and V* (73.7%). TD(0) fine-tune at 1e4 games, eta 0.03, 3 passes, on (i) filtered games, (ii) own games, (iii) filtered 5/6 and own 1/6, (iv) V* 5/6 and own 1/6. Every eval is depth 8 with no filter. Stage columns are deaths in points. Build columns are hazards in percent.

Whole-game fine-tunes:

| Fit | P | stage 64 deaths | stage 128 deaths | build 128 | build 64 | build 32 | build 16 | end | k8 filter on top |
|---|---|---|---|---|---|---|---|---|---|
| prior | 17.09 | 12.21 | 27.15 | 6.99 | 16.17 | 12.64 | 12.72 | 39.83 | +7.00 |
| (i) filtered | 14.71 | 15.19 | 52.26 | 2.16 | 22.82 | 3.15 | 2.65 | 28.19 | -0.40 |
| (ii) own | 14.66 | 18.24 | 51.51 | 3.86 | 12.88 | 2.91 | 2.61 | 29.99 | -2.47 |
| (iii) mix | 12.20 | 19.86 | 49.52 | 2.78 | 31.00 | 2.78 | 2.67 | 29.06 | -0.52 |
| (iv) V* | 45.20 | 1.36 | 14.02 | 1.09 | 7.04 | 5.32 | 3.37 | 27.25 | +0.71 |

Split fits: the prior before the 256, the fine-tune after it (FIT2 on builds 128 to end). Two draws of (i) and (ii).

| Fit after the arrival | P (draw 0 / draw 1) | build 128 | build 64 | build 32 | build 16 | end |
|---|---|---|---|---|---|---|
| (i) filtered | 24.66 / 26.65 | 3.81 / 3.59 | 24.89 / 19.77 | 3.73 / 3.07 | 2.86 / 2.76 | 28.51 / 27.97 |
| (ii) own | 29.90 / 30.26 | 3.38 / 3.51 | 8.22 / 13.06 | 3.01 / 2.96 | 2.65 / 2.38 | 29.47 / 25.43 |
| (iii) mix | 22.87 | 4.16 | 29.42 | 3.23 | 2.82 | 29.23 |
| (iv) V* | 29.43 | 3.09 | 10.76 | 4.81 | 3.48 | 27.38 |

Stack: (iv) before the 256, (ii) after it, with a lift J on live boards that hold the 256.

| J | P | stage 128 deaths | build 128 | build 64 | end deaths (points) |
|---|---|---|---|---|---|
| 0 | 20.57 | 50.26 | 7.95 | 17.10 | 9.09 |
| 0.1 | 26.19 | 42.22 | 6.17 | 12.04 | 12.06 |
| 0.2 | 35.79 | 26.31 | 3.29 | 8.38 | 17.72 |
| 0.3 | 39.04 | 17.75 | 2.06 | 8.45 | 22.05 |
| 0.3, won board lifted | 44.27 | 17.75 | 2.06 | 8.45 | 16.83 |
| 0.4, won board lifted | 49.57 | 8.58 | 1.79 | 8.61 | 18.77 |
| 0.5, won board lifted | 51.52 | 8.40 | 1.83 | 8.25 | 17.64 |
| 0.6, won board lifted | 52.03 | 8.47 | 1.77 | 8.05 | 17.30 |

Controls, all with the won board lifted. The end hazard is 27.5 at J = 0.4 with the lifted won board, against 36.1 at J = 0.3 without it.

| Fit | J | P | stage 128 deaths | build 128 | build 64 | build 32 | build 16 | end |
|---|---|---|---|---|---|---|---|---|
| (iv) alone | 0 | 45.20 | 14.02 | 1.09 | 7.04 | 5.32 | 3.37 | 27.25 |
| (iv) alone | 0.2 | 48.80 | 8.48 | 0.75 | 6.51 | 5.10 | 3.47 | 28.23 |
| (iv) alone | 0.4 | 51.98 | 8.55 | 0.56 | 5.26 | 4.31 | 3.27 | 26.00 |
| stack, (ii) from build 128 | 0.4 | 49.57 | 8.58 | 1.79 | 8.61 | 2.67 | 2.38 | 27.46 |
| (iv), then (ii) from build 32 | 0.4 | 49.88 | 8.55 | 0.56 | 5.32 | 4.34 | 2.86 | 28.48 |
| (iv), then (ii) from build 16 | 0.4 | 49.28 | 8.55 | 0.56 | 5.26 | 4.32 | 3.24 | 29.00 |

1. A fine-tune on games of a weaker player moves two stages in opposite directions. In (i) to (iii) the late-build hazards fall (build 32 from 12.6 to about 3%, build 16 from 12.7 to about 2.6%), and stage-128 deaths double (27 to 50 points). The whole-game P falls, and it hides both moves. The split fits keep the gain and drop the harm: (ii) goes from 14.66 to about 30.
2. After the arrival, own games beat filtered games. Split (ii) is 29.90 and 30.26 against 24.66 and 26.65 for (i), and the order held in both draws. The gap sits in build 64: hazard 8.2 and 13.1 for (ii) against 24.9 and 19.8 for (i). The filtered player never reaches many boards the unfiltered search reaches, so TD on its games leaves those boards untrained. The mix (iii) is worse than either. After the arrival, own games are as good as V* games (29.9 and 30.3 against 29.4).
3. Before the arrival, V* games help and own games do not. (iv) cuts stage-64 deaths from 12.2 to 1.4 and stage-128 deaths from 27 to 14 points.
4. The draw spread is large. The build-64 hazard of one arm moved 5 points between two draws. One draw ranks arms only when they differ by more than that.
5. Two fits joined at a tile boundary need a level match. The own-tuned fit is pessimistic (mean bias -0.21 against V*), and the V*-tuned fit is not (+0.002). Joined at the 256, they make a downward step at the arrival. The search then stalls before the step (9.49), and stage-128 deaths go from 14 to 50 points. A lift on boards with the 256 removes most of that harm (50 to 17.7 at J = 0.3). Without a lifted won board, the lift moves the step to the win and end deaths rise from 9 to 22 points. With the won board lifted too, the stack climbs to 52.03 at J = 0.6, and stage-128 deaths stay at 8.4 from J = 0.4 on.
6. The lift is the gain, not the own-tuned part. The V*-tuned fit alone with the same lift gives 51.98 at J = 0.4, against 45.20 unlifted and 49.57 for the stack. The lift cuts its stage-128 deaths from 14.0 to 8.5 points and its build-64 hazard from 7.0 to 5.3%. The lift (0.4) is twice the measured bias step (0.21), and it still gains. So on top of matching levels, an upward step at the arrival pulls the search toward making the 256 (9.49).
7. Builds do not compose. The own-tuned fit has the lower hazard in builds 32 and 16 (2.67 and 2.38 against 4.31 and 3.27) only when it also plays builds 128 and 64. Switched in at build 32 after the V*-tuned fit, its build-32 hazard is 4.34, the same as the V*-tuned fit. Its late gain belongs to the boards its own earlier builds bring, which are the boards it was trained on. Its higher hazards in builds 128 and 64 pay for that, and the two policies come out about even in total (49.6 and 52.0).
8. The k8 filter stops paying once the value is fine-tuned (+7.00 on the prior, -2.47 to +0.71 after). The fine-tune and the filter fix the same late-build boards.

Reading for 4x4, with odds.
- Apply a block fine-tune of f94 only after the arrival of the 16384, or check stage by stage that the boards before it do not move. Odds that a whole-game fine-tune harms the stage before the arrival on 4x4: 60%. The 3x3 harm comes from a level step, and on 4x4 such a step is keyed on the tile sum and is nearly free (9.52, flat f94 offsets), so the 4x4 harm may be small.
- Weight own games, not filtered or forced games. The forced share of the block TD mix is the (i) and (iii) analogue, which lost 3.6 to 7 points after the arrival on 3x3. Odds that own games beat forced games after the arrival on 4x4: 65%. d8 games are the (iv) analogue and are fine on both sides of the arrival.
- If a tuned net is used only after the arrival, measure its mean TD change across the 16384 arrival and correct it with a stage offset. Lift the won board too. Odds that an unmatched split costs on 4x4: 70%.
- Do not judge a fine-tune by one build in isolation and then graft it there. A net trained on its own games is good on the boards its own earlier builds bring. Graft a tuned net from the arrival on, and compare whole phases (arrival to win), by build.
- The 3x3 gain of the lift on the V*-tuned fit (+6.8) is a level effect at the tile boundary. On 4x4 the f94 stage offsets keyed on the tile sum were flat (9.52), so I expect no such gain from a sum-keyed offset. A tile-keyed offset on boards that hold the 16384 is the 4x4 analogue, and it is untested there. Odds that it gains on f94 at 4-ply: 25%, because f94 is one net trained across the arrival and has no seam. 9.58 corrects this: the gain is the death gap and needs no seam.

Caveats. Each fine-tune is one or two draws, and the draw spread in one build reached 5 points of hazard. The lift and the split comparisons use the same fits, so they do not depend on the draw.

### 9.58 The lift gain of 9.57 is the death gap, and it needs no seam (Lean agent, 2026-11-22)

Question. In 9.57 a lift of 0.4 on boards with the 256 raised the V*-tuned fit from 45.20 to 51.98. That fit is unbiased against V* (+0.002), so the pessimism reading of 9.50 cannot explain the gain. Is it a seam effect at the arrival, or the death gap of 9.50 and 9.51? The test is a gap to death on every live board (DEADC c,c), which leaves no step at the arrival. Depth 8, exact, so small differences are real.

Prediction (written first): c = 0.4 gives 50 or more, and the best c beats 52. Both held.

| V*-tuned fit with | P | stage 64 deaths | stage 128 deaths | build 128 | build 64 | build 32 | build 16 | end |
|---|---|---|---|---|---|---|---|---|
| nothing | 45.20 | 1.36 | 14.02 | 1.09 | 7.04 | 5.32 | 3.37 | 27.25 |
| arrival lift 0.4, won lifted | 51.98 | 1.36 | 8.55 | 0.56 | 5.26 | 4.31 | 3.27 | 26.00 |
| gap 0.4 | 50.07 | 1.07 | 12.37 | 0.70 | 5.27 | 4.26 | 3.26 | 26.01 |
| gap 1 | 53.97 | 0.63 | 7.08 | 0.55 | 4.72 | 4.23 | 3.01 | 26.16 |
| gap 3.5 | 55.72 | 0.25 | 4.48 | 0.33 | 3.36 | 3.85 | 3.40 | 27.22 |
| gap 6 | 55.99 | 0.22 | 4.12 | 0.27 | 3.12 | 3.65 | 3.84 | 27.03 |
| gap 3.5 before the 256, 1 after | 55.95 | 0.25 | 4.43 | 0.53 | 4.69 | 4.23 | 3.01 | 26.15 |
| gap 3.5 and arrival lift 0.4 | 56.06 | 0.25 | 4.29 | 0.25 | 3.24 | 3.89 | 3.53 | 26.95 |

Stage columns are deaths in points. Build columns are hazards in percent.

1. The gain is the death gap. A gap on every board gives 55.7 to 56.0 from c = 3.5 on, which is 4 points more than the arrival lift. At the same size (0.4) the arrival lift is ahead (51.98 against 50.07), because it also pulls the search toward making the 256: stage-128 deaths 8.6 against 12.4. On top of a large gap the lift adds only +0.34.
2. The gap pays for an unbiased fit too. So 9.50's pessimism is not the whole reason. 9.51's reading fits: the fit's errors have spread (rmse 0.15 to 0.26 against V*), and the max over noisy leaves picks moves whose leaves are overrated near death. A wider gap makes the search pay more to stay away from death, whatever the sign of the mean bias.
3. The gap helps early and costs late. From c = 0.4 to 6, the build-64 hazard falls from 5.3 to 3.1% and stage-128 deaths fall from 12.4 to 4.1 points. In the same range the build-16 hazard rises from 3.3 to 3.8%. A smaller gap after the arrival (3.5 then 1) keeps the late builds at the low-gap values but gives back the build-64 gain, and the total stays the same. This is the same trade as the two fits in 9.57.
4. The fine-tune and the gap together. The prior with a gap reached 27.8 (9.50). The V*-tuned fit reached 45.20 alone and 56.06 with the gap and the lift. So the V* games and the gap add up: the fine-tune moves the value, and the gap corrects how the search uses its errors.

Reading for 4x4. My 9.57 odds of 25% for a lift on f94 assumed the gain needs a seam. It does not, so the question is whether f94's search has the same death-gap gain. The architecture agent owns that test (the death value in the flight search). On 3x3 the gain is largest in the first builds after the arrival and in the stage before it, and it turns slightly negative in the last builds. So read the 4x4 test by build after the 16384, and expect a gap fitted per phase to beat one constant. Odds that a death gap gains on f94 at 4-ply from empty: 45%. The 4x4 search is shallower and the leaves are sharper, and both cut the 3x3 effect, but neither removes it.

### 9.59 A death gap rescues most of a collapsed fine-tune, but not the off-policy hole (Lean agent, 2026-11-22)

Question, from the 4x4 blk1 collapse. blk1 is f94 tuned on d8, d4, d3, forced and opening games. It falls to 28.5% from the 16384 arrival against 77.4%. (Corrected after the coordinator's note: the overrating of our lost games, +133k, was f94's own bias before training. blk1 lowered it to +115k, inside f94's per-table range of +120k to +185k. So that bias does not explain the collapse. The difference that has support is blk1's d3 games, a master weaker than our searcher, as in 9.47.) On 3x3 the fine-tunes of 9.57 fell below their prior, and 9.58 showed that a death gap corrects how the search uses overrated near-death boards. Does a gap rescue a collapsed fine-tune, or does only the data? Depth 8, exact, gap 3.5 on every live board.

Prediction (written first): the gap lifts all four fits, and the 5.2-point split gap between filtered and own games shrinks by less than half. Both held.

| Fit | P without gap | P with gap | stage 128 deaths | build 128 | build 64 | build 32 | build 16 | end |
|---|---|---|---|---|---|---|---|---|
| prior | 17.09 | 27.8 (9.50) | | | | | | |
| whole (i) filtered | 14.71 | 42.06 | 23.42 | 0.78 | 9.96 | 3.90 | 3.08 | 25.59 |
| whole (ii) own | 14.66 | 37.07 | 34.34 | 1.81 | 7.32 | 3.16 | 2.57 | 25.50 |
| split (i) filtered | 24.66 | 40.54 | 17.02 | 2.37 | 14.44 | 5.07 | 3.55 | 26.02 |
| split (ii) own | 29.90 | 43.97 | 17.96 | 3.05 | 9.08 | 3.84 | 2.73 | 25.25 |

The hazard columns are with the gap. Without it, the build-64 hazard was 22.8, 12.9, 24.9 and 8.2% in the same order.

1. The collapse of a whole-game fine-tune is mostly a death-gap failure. Without the gap both tunes fall below the prior (14.7 against 17.1). With it both rise far above the prior with the gap (37 and 42 against 27.8). The stage-128 deaths of the filtered tune fall from 52.3 to 23.4 points. So the tune moved the value the right way on average and made its errors near death worse, and the search walked into those errors.
2. The off-policy hole survives the gap. After the arrival, own games still beat filtered games by 3.4 points (split fits), and the build-64 hazard is 14.4% for filtered against 9.1% for own. The gap cut the filtered build-64 hazard from 24.9 to 14.4%, so it repaired about two thirds of the hole and not the rest. Boards the training games never visited stay wrong. A gap only limits how much the search trusts them.
3. With the gap, the whole filtered tune beats the whole own tune (42.06 against 37.07). The difference is all in stage 128 (23.4 against 34.3 deaths). After the arrival own games stay ahead in builds 64 to 16. So the best data differs by stage. Filtered or stronger players' games help before the arrival, and own games help after it, which is the 9.57 reading.

Reading for blk1 (rewritten after the correction). The 3x3 rescue in item 1 holds for a tune whose errors near death got worse. blk1's bias on our lost games went down, so this result does not explain its collapse, and I withdraw the 35% odds tied to it. A death value is still worth one gated arm on blk1, because the gap gains on any fit in deep search (9.58, 9.60). But it is not the expected fix. The supported cause is the d3 share, a master weaker than our searcher. On 3x3 such a master dilutes the plan (9.47). The next block tune should drop the masters weaker than our searcher and keep own games in the share after the arrival (item 2).

### 9.60 The death gap needs depth: it removes 1% of the loss at depth 4 and 13 to 20% at depth 8 (Lean agent, 2026-11-22)

Question, for the 4x4 DEADV and DEADK arms. How do the gain of a death gap and its best size scale with search depth? Gap c on every live board (DEADC c,c), exact, P in percent.

| Fit, gap | depth 2 | depth 3 | depth 4 | depth 6 | depth 8 |
|---|---|---|---|---|---|
| V*-tuned, 0 | 1.15 | 2.88 | 6.00 | 20.56 | 45.20 |
| V*-tuned, 0.4 | | | 6.25 | | 50.07 |
| V*-tuned, 1 | 1.23 | 3.13 | 6.40 | 27.86 | 53.97 |
| V*-tuned, 3.5 | 1.03 | 3.11 | 6.17 | 34.20 | 55.72 |
| V*-tuned, 6 | | | 5.88 | | 55.99 |
| prior, 0 | 0.03 | 0.29 | 2.00 | 8.41 | 17.09 |
| prior, 1 | 0.08 | 0.53 | 2.93 | 13.42 | |
| prior, 3.5 | 0.08 | 0.56 | 2.54 | 14.82 | 27.8 (9.50) |

On 3x3, P at depths 2 to 4 is small because the tunnel needs deep search to win at all. So I compare the share of the loss (100 - P) that the best gap removes.

| Fit | depth 4 | depth 6 | depth 8 |
|---|---|---|---|
| V*-tuned | 0.4% (c = 1) | 17% (c = 3.5) | 20% (c = 6) |
| prior | 0.9% (c = 1) | 7% (c = 3.5) | 13% (c = 3.5) |

Prediction (written first): the gain grows with depth, it stays under 1 point at depths 2 to 4, and the best c is smaller at shallow depth. All three held.

1. The gap works through the search. At depth 4 it removes under 1% of the loss. At depths 6 and 8 it removes 7 to 20%. A gap changes a move only where some leaves are dead. A deeper tree reaches dead leaves on more branches, and it takes more maxes over noisy live leaves near them (9.51).
2. The best gap grows with depth: c = 1 up to depth 4, 3.5 at depth 6, 3.5 to 6 at depth 8. At depth 4 a large gap costs. On the V*-tuned fit, c = 6 gives 5.88 against 6.40 at c = 1 and 6.00 with no gap. A shallow search with a big gap gives up live moves for a death it cannot weigh against the continuation.
3. The pessimistic prior gains more at depth 4 (0.9% against 0.4%) and less at depth 8 (13% against 20%). So bias and noise both feed the gain. Noise dominates only in deep search.

Reading for the DEADV and DEADK arms. Read them by the depth at which the search actually reaches dead boards. The rung-4 player searches 6 plies with 0 or 1 empty cells and 5 with 2 (--plyempty 0:6,1:6,2:5), which is where deaths are visible. So the gap may act there even if it does nothing at 3 or 4 plies on open boards. Sweep the death value upward from small values. On 3x3 a large value at shallow depth lost, and the best value at depth 6 and 8 was 3.5 to 6 times the win-loss range. I keep 45% odds that a death value gains on f94, and the gain should sit in the squeezes and in the first builds after the 16384.

### 9.61 The final cascade is lost at entry, mostly when the second tile is not next to the big one (Lean agent, 2026-11-22)

Question, from the 4x4 cascade fact: the cascade after the 128 at 32640 is the base's largest loss class (hazard 11.3%). On 3x3 the analogue is the end segment (tile sum 510 or more, the full chain from 256 down to 2). It is the largest loss class for every player, V* included. Decisions inside it cost 0.02 points or less (9.57 runs), so the cascade is decided by the entry board. I classified the first end board of each game in the 2e4-game files: is the 128 next to the 256, how far the chain continues link by link, empty cells, duplicate small tiles, and the 256 in a corner.

| Player | P | share of games that reach the end | lost in the end | entries with the 128 not next to the 256: share, lost | main class: share, lost |
|---|---|---|---|---|---|
| V* | 73.65 | 0.85 | 13.7% | 0.001, 10.5% | 0.809, 11.3% |
| fit, depth 8 | 17.39 | 0.27 | 36.4% | 0.340, 69.2% | 0.509, 18.9% |
| fit with k8 | 24.07 | 0.32 | 24.4% | 0.091, 69.7% | 0.816, 19.0% |

The main class is: full board, duplicate small tiles, the 256 in a corner, the 128 next to it, and the 64 not next to the 128.

Prediction (written first): a connected full chain decides the cascade, and the players' extra loss is a lower share of good entries, not a worse loss rate within a class. The first part failed. The second part held for the fit only.

1. V* does not enter the cascade with a snake. 81% of its entries have the 128 next to the cornered 256 and the 64 elsewhere. That is the block of 9.54 and 9.55 carried to the end. Entries with a longer chain are rarer and no better (13% of entries, 10.4% lost).
2. The class that kills is the 128 away from the 256. It loses 69 to 70% for both players. It is 34% of the fit's entries, 9% with the k8 filter, and 0.1% for V*. It explains 74% of the fit's extra loss over V* (36.4 against 13.7%) and 42% of the filtered player's. This is the k8 condition (second tile next to the big one) seen at the last step. The filter fixes most of it, which is part of its +7 points.
3. Within the main class the players still lose 19% against 11.3% for V*. So a finer shape matters too, probably the placement of the duplicate small tiles. I have not split it further.
4. An exact chain with one empty cell (256 to 2 all distinct) is a bad entry for everyone: V* loses 52% of those (5% of its entries). The full board with duplicates is the good entry, because the duplicates give merges that keep the board alive while the last link is made.

Reading for 4x4. On A's cascade entry boards at 32640, split by whether the 8192 is next to the 16384, and compare the loss rate and share of each class against won games. On 3x3 the detached second tile loses 70% and is the main extra loss. If 4x4 shows the same, the fix is earlier: the 8192 must be kept next to the 16384 through the last builds, which is --tkeep's condition at the late builds. Odds that the detached class carries more than a third of the 4x4 cascade losses: 50%. The 4x4 board has more room, so a detached 8192 may be recoverable there.

### 9.62 How far lost and won entries should differ under perfect play (Lean agent, 2026-11-22)

Question, from A's 4x4 cascade facts. Lost cascade entries at 32640 have the same median best chance as won ones (0.884), and means of 0.835 and 0.861. Does that show that the entry does not decide the loss?

Identity. Let v be the value of an entry board under some player, and m = E[v] over entries. For that player P(win | v) = v. Then E[v | won] = E[v^2]/m and E[v | lost] = (m - E[v^2])/(1 - m), so

E[v | won] - E[v | lost] = Var(v) / (m (1 - m)).

The proof is the two lines above. It holds for any player when v is that player's own value from the entry. With v = V* it holds for a player that plays optimally from the entry on.

1. A's means are consistent with no regret at all. With m = 0.858 (the mean over entries, 11.3% of them lost) and a gap of 0.026, the identity gives Var(v) = 0.0032, sd 0.056. The spread of win chance between 4x4 arrival boards is known to be sd 0.063. So entries that differ by the usual spread, played perfectly afterwards, give exactly this gap. Equal medians say little, because the identity is about means and v is skewed toward 1.
2. So the frame values do not separate "decided at entry" from "lost inside the cascade". Both give a small gap in means when entries spread little. The test is in the moves after the entry. Compare the realized win rate from the entry with the mean best chance: the difference is the regret inside the cascade. A's split into move regret and spawn loss is that test. One caution: if frame values are lower bounds (frames with ceilings), the mean best chance is too low, and the regret comes out too small.
3. On 3x3 the picture is clear-cut because the values are exact. Decisions inside the end segment cost 0.02 points or less (9.57 runs). So V*'s 13.7% loss there is pure spawn loss. The players' extra loss there comes from their mix of entry boards (9.61). A single-step drop of 0.2 just before death is what a spawn loss looks like, so it alone does not point to a move error.

Reading for 4x4. Use the regret split, not the entry-value medians, to place the cascade loss. Odds that move regret inside the cascade is under a third of the cascade loss: 60%. On 3x3 it is near zero for every player we tested, and the 4x4 search sees the whole cascade at 6 plies.

### 9.63 A shrink backup (James-Stein at max nodes) beats the death gap on an unbiased fit, and works at depth 4 (Lean agent, 2026-11-22)

Question, from the optimizer's curse (Smith and Winkler 2006) and empirical Bayes shrinkage (Efron and Morris). The max over noisy move values overrates a board. Shrinking toward the parent's mean is the standard correction. At a chance node it changes nothing, because the mean is kept, so it can act only at max nodes. New depth.rs mode SHRINK = lambda: in every backup, a board's value is best - lambda (best - mean of its legal moves' values). The choice at each node is unchanged. Only the value passed up changes, and it is lower when the moves differ widely. The rule commutes with any positive affine map of the values, so lambda does not depend on the value scale. Exact, P in percent.

| Fit, change | depth 4 | depth 8 | stage 128 deaths (d8) | build 64 | build 32 | build 16 | end |
|---|---|---|---|---|---|---|---|
| V*-tuned, none | 6.00 | 45.20 | 14.02 | 7.04 | 5.32 | 3.37 | 27.25 |
| V*-tuned, gap 3.5 | 6.17 | 55.72 | 4.48 | 3.36 | 3.85 | 3.40 | 27.22 |
| V*-tuned, shrink 0.05 | 11.53 | 55.73 | 6.47 | 4.50 | 4.32 | 2.73 | 23.02 |
| V*-tuned, shrink 0.1 | 15.64 | 58.42 | 4.15 | 4.32 | 5.01 | 2.37 | 21.53 |
| V*-tuned, shrink 0.15 | 16.61 | 56.33 | 3.86 | 4.67 | 5.37 | 2.63 | 21.11 |
| V*-tuned, shrink 0.25 | 15.73 | 51.08 | 5.24 | 6.30 | 7.49 | 3.47 | 21.17 |
| V*-tuned, shrink 0.5 | 12.18 | 32.53 | 10.82 | 11.41 | 15.09 | 9.93 | 30.30 |
| V*-tuned, shrink 0.1 and gap 1 | 18.39 | 56.34 | 3.84 | 3.94 | 4.11 | 2.84 | 25.13 |
| V*-tuned, shrink 0.25 and gap 3.5 | 6.69 | 27.56 | 13.37 | 12.46 | 10.62 | 8.72 | 44.37 |
| prior, none | 2.00 | 17.09 | 27.15 | 16.17 | 12.64 | 12.72 | 39.83 |
| prior, gap 3.5 | 2.54 | 27.8 | | | | | |
| prior, shrink 0.1 | 2.57 | 24.02 | 25.32 | 12.09 | 10.60 | 7.83 | 34.25 |

Build columns are hazards in percent at depth 8.

Prediction (written first): shrink gains at depth 8 but less than the gap (under 52), and adds under 1 point on top of the gap. It failed. Second prediction, after the first runs: the peak lies between 0.05 and 0.15 near 58 to 59, and the prior gains too. That held.

1. On the near-unbiased V*-tuned fit, shrink 0.1 gives 58.42 at depth 8, against 55.72 for the best gap and 45.20 plain. This is the best 3x3 fit player so far.
2. Shrink works where the gap does not, at depth 4: 15.64 at 0.1 and 16.61 at 0.15, against 6.00 plain and 6.40 for the best gap. With a small gap added it reaches 18.39, three times the plain player. The best lambda falls with depth (0.15 at depth 4, 0.1 at depth 8), because the pull is applied at every level and compounds.
3. Shrink and the gap fix different builds. Shrink cuts the end hazard (27.2 to 21.5%) and build 16. The gap cuts stage 128 and builds 128 to 32 more. A large gap destroys shrink (27.56), because dead moves at -3.5 drag the mean of the moves far down. A small gap stacks at depth 4 and costs 2 points at depth 8.
4. On the pessimistic prior the gap is better (27.8 against 24.0). This fits 9.60: a gap corrects bias against the death anchor, and shrink corrects the noise that the max picks up. A noisy unbiased leaf wants shrink. A biased leaf wants the gap.
5. Why shrink acts so strongly. A board whose moves differ widely has one or two good moves. If the leaf is wrong about those, nothing backs it up. Shrink lowers such fragile boards and leaves boards with several good moves alone. That is a mobility term made from the search's own values, with no new feature. It is also the 2048 form of Wilson, Parker and Nau's finding that error grows at nodes where every alternative is bad.

Reading for 4x4. This is a one-line change in the expectimax backup: value = best - lambda (best - mean of the legal moves), applied at max nodes only, root choice unchanged. lambda is scale-free, so it can be tried on f94's score values directly, from 0.05 to 0.15, at the rung-3 or rung-4 gate, read by build after the 16384. f94's leaves are probably more accurate than the 3x3 fits (rmse 0.10 to 0.26 against V*), and open-board siblings are highly correlated, so I expect a much smaller gain. Odds that some lambda in 0.03 to 0.15 gains on f94 from empty: 45%, expected size +0.3 to +1.5 points, most of it in the squeezes and the last builds.

### 9.64 How strong and where to shrink: lambda tracks leaf noise, and the rms of V_d - V_(d+2) picks it without exact values (Lean agent, 2026-11-22)

Questions, for the 4x4 test of 9.63. How strong should the shrink be, given a leaf's noise? Where in the game does it pay? Can lambda be chosen without exact values? Exact runs. P in percent, SHRINK as in 9.63.

Strength against leaf noise. V* leaves plus hash noise sigma (P at depth 4 / 8):

| sigma | lambda 0 | 0.05 | 0.1 | 0.2 |
|---|---|---|---|---|
| 0 (exact) | 73.68 / 73.68 | 70.36 / 70.82 | 66.16 / 66.46 | |
| 0.05 | 57.32 / 68.76 | 58.96 / 69.12 | 57.60 / 67.69 | 52.31 / 61.11 |
| 0.1 | 40.84 / 63.84 | 43.69 / 66.03 | 44.10 / 65.75 | 42.40 / 59.17 |
| 0.2 | 17.81 / 54.19 | 20.01 / 59.56 | 22.41 / 60.07 | 24.73 / 55.54 |

1. With exact leaves every lambda costs (3 and 7 points), so shrink is a correction for leaf error only.
2. The best lambda is about sigma at depth 4 and sigma/2 at depth 8. Too much costs fast: at sigma 0.05, lambda 0.2 loses 7.7 points at depth 8.

Where. V*-tuned fit, lambda 0.1 only in some segments (SHRINKSEGS), depth 4 / 8. No shrink 6.00 / 45.20, shrink everywhere 15.64 / 58.42.

| Shrink only in | depth 4 | depth 8 |
|---|---|---|
| stage 128 (before the 256) | 6.90 | 51.55 |
| builds 128 to 32 | 7.00 | 46.48 |
| builds 16 to end | 11.83 | 48.49 |

3. At depth 8 the stage before the arrival carries most (+6.4), and the last builds next (+3.3). The first builds after the arrival carry little (+1.3). At depth 4 the last builds carry most (+5.8). The parts add to less than the whole (10.9 against 13.2 at depth 8), so shrink everywhere is better than in any one region.

Choosing lambda without exact values. Coulom (2006) tuned his mean-max backup so the value after 2n simulations predicts the value after 2n+1. The analogue here is to compare the depth-d and depth-(d+2) values of the same boards (new SELFC output, over the depth-d player's visits, in win-probability units).

| Leaf | lambda | mean V_4 - V_6 | rms V_4 - V_6 | P depth 4 | P depth 6 |
|---|---|---|---|---|---|
| V*-tuned fit | 0 | +0.005 | 0.0546 | 6.00 | 20.56 |
| | 0.05 | +0.011 | 0.0511 | 11.53 | 26.76 |
| | 0.1 | +0.016 | 0.0501 | 15.64 | 34.20 |
| | 0.15 | +0.021 | 0.0517 | 16.61 | 34.15 |
| | 0.25 | +0.032 | 0.0578 | 15.73 | 34.18 |
| V* plus noise 0.2 | 0 | -0.008 | 0.0943 | 17.81 | 40.08 |
| | 0.1 | +0.017 | 0.0823 | 22.41 | 47.62 |
| | 0.2 | +0.036 | 0.0816 | 24.73 | 47.08 |
| | 0.3 | +0.052 | 0.0869 | 25.14 | 45.04 |
| V* plus noise 0.1 | 0 | -0.004 | 0.0479 | 40.84 | 57.11 |
| | 0.05 | +0.007 | 0.0448 | 43.69 | 59.74 |
| | 0.1 | +0.016 | 0.0458 | 44.10 | 59.77 |
| | 0.2 | +0.032 | 0.0545 | 42.40 | 55.87 |
| prior | 0 | +0.003 | 0.0722 | 2.00 | 8.41 |
| | 0.05 | +0.010 | 0.0697 | 2.07 | 12.19 |
| | 0.1 | +0.016 | 0.0687 | 2.57 | 13.61 |
| | 0.2 | +0.027 | 0.0683 | 3.07 | 17.98 |
| | 0.3 | +0.038 | 0.0720 | 4.19 | 18.81 |
| | 0.5 | +0.055 | 0.0830 | 4.71 | 16.06 |

4. The zero-mean rule fails. V_4 - V_6 is near 0 at lambda 0 and grows with lambda, because the pull is applied at more levels at depth 6. My prediction that its zero would mark the best lambda failed.
5. The rms rule works. The rms of V_4 - V_6 has a minimum at 0.1 (fit), 0.2 (noise 0.2), 0.05 (noise 0.1) and 0.2 (prior). P at depth 6 peaks at 0.1 to 0.15, 0.1 to 0.2, 0.05 to 0.1 and 0.3. The rule was found on the first two cases and confirmed on the last two, where I predicted it before the runs. It lands at or up to 0.1 below the best lambda, so it errs on the safe side.
6. A reading, not tested. The shrink lowers the error that grows with depth through the max over noisy values. When the value at depth d stops changing much at depth d + 2, the max no longer adds noise faster than the search removes it.

Smooth backups (the coordinator's question, from arXiv 2202.07071). V*-tuned fit, depth 4 / 8: power mean of the moves' win probabilities, p 8 10.27 / 40.70, p 16 7.73 / 46.62, p 32 6.80 / 42.03. Softmax-weighted mean, tau 0.02 4.25 / 41.30, 0.05 3.92 / 34.19, 0.1 2.36 / 17.25. Shrink 0.1 gives 15.64 / 58.42. My prediction (within 1 point of shrink) failed.

7. Both smooth backups give almost no weight to bad moves, so they barely lower a board with one good move and three bad ones. The linear pull counts every legal move. So the gain comes from the full spread of moves, which measures how fragile a board is.

Reading for 4x4.
- How strong: run the search at d and d + 2 plies on a sample of boards from our games, for lambda 0, 0.03, 0.06, 0.1, 0.15, and take the lambda with the lowest rms of V_d - V_(d+2) (in win-probability units, or the same units for both). Then test that lambda and the next step up. This needs no games and no exact values.
- Where: everywhere, with most of the gain expected in the stage while the 16384 is built and in the last builds before 32768.
- Form: use the linear pull toward the mean of all legal moves, not a power mean or softmax.
- Odds unchanged from 9.63: 45% that it gains from empty, +0.3 to +1.5 points.

### 9.65 The shrink gain sits on boards with two legal moves (Lean agent, 2026-11-22)

Question, from the coordinator's idea that the pull should grow as siblings decorrelate. Which board class carries the 9.63 gain? The plainest class is the number of legal moves. New depth.rs filter SHRINKLM: shrink applies only on boards with the listed counts. V*-tuned fit, exact, P in percent at depth 4 / 8. No shrink 6.00 / 45.20, shrink 0.1 everywhere 15.64 / 58.42.

| Shrink only on boards with | lambda | depth 4 | depth 8 |
|---|---|---|---|
| 2 legal moves | 0.1 | 14.71 | 56.00 |
| 2 legal moves | 0.2 | 13.09 | 53.52 |
| 2 legal moves | 0.3 | 11.96 | 49.42 |
| 3 legal moves | 0.1 | 5.74 | 41.53 |
| 4 legal moves | 0.1 | 4.76 | 49.18 |
| 3 or 4 legal moves | 0.1 | 5.11 | 43.31 |
| 2 or 4 legal moves | 0.1 | 15.56 | 58.83 |

Predictions (written first): 2-move boards carry under half the gain, 4-move boards the most. Failed. Then: 2-move boards want a larger lambda. Failed. Then: 2 and 4 together match or beat shrink everywhere. Held.

1. Boards with two legal moves carry 81% of the gain at depth 8 and 90% at depth 4. On such a board the pull is best - (lambda/2)(best - other). It lowers a board whose only alternative is much worse. That is the plainest form of fragility: one bad leaf on the good move, and nothing else to fall back on.
2. Shrink on 3-move boards alone costs (41.53 against 45.20 at depth 8). Shrink on 4-move boards alone gains at depth 8 (+4.0) and costs at depth 4 (-1.2). Skipping 3-move boards gives the best result so far, 58.83. I have not found why 3-move boards differ. On 3x3 they may often hold two near-equal moves and one dead move, where the mean is pulled down by a move that would never be played.
3. lambda 0.1 is also the best value on 2-move boards alone. So the class carries the gain, and the strength does not change with it.

Reading for 4x4. The cheapest form of shrink is the 2-move rule: at a max node with exactly two legal moves, back up best - (lambda/2)(best - other). Test it first, with lambda from the rms rule of 9.64. Add 4-move boards second and 3-move boards last, and read each by build. On 4x4 open boards most nodes have 3 or 4 moves, so the 2-move rule acts mostly in squeezes, which is where the losses are. Odds that the 2-move rule alone gains on f94 from empty: 40%.

### 9.66 Why shrink pays where it does: five explanations ruled out (Lean agent, 2026-11-22)

Question, from 9.65: why does shrink cost on boards with three legal moves, and what does it act on at all? All runs on the V*-tuned fit, exact, depth 8 unless stated. No shrink 45.20, shrink 0.1 everywhere 58.42.

1. Not a dead third move dragging the mean. A pull toward the second-best move (SHRINKMODE=2) also costs on 3-move boards: 44.36 at 0.05 and 43.20 at 0.1. On all boards it gives 58.26 at 0.05, about the same as the mean pull at 0.1. Hypothesis rejected.

2. Not low-value boards. Over the player's visits, per legal-move class (new GAPSTAT output):

| Legal moves | share | mean V* | mean penalty | corr(penalty, V*) | corr(penalty, true V* gap) | error rate | regret / penalty | corr(penalty, future loss V* - V^pi) |
|---|---|---|---|---|---|---|---|---|
| 2 | 0.258 | 0.715 | 0.125 | +0.17 | +0.96 | 8.8% | 0.0075 | -0.29 |
| 3 | 0.267 | 0.731 | 0.075 | -0.09 | +0.96 | 23.4% | 0.0150 | -0.34 |
| 4 | 0.473 | 0.740 | 0.066 | +0.07 | +0.94 | 34.3% | 0.0252 | -0.41 |

The penalty (best minus the mean of the search's move values) matches the true V* gap almost exactly (0.94 to 0.96). It says almost nothing about the board's value. I predicted a clearly negative correlation on 2-move boards. It failed.

3. Not the player's own mistakes at the board. The player errs least on 2-move boards (8.8%) and loses least there per unit of penalty, yet shrink gains most there. My prediction that 3-move boards had the lowest ratio failed.

4. Not boards that are bad for this player later. The penalty is negatively correlated with the player's future loss V* - V^pi in every class. High-penalty boards are, if anything, boards where this player loses less afterwards. Prediction failed.

5. Not a level shift. Shrink lowers every live board while dead and won boards stay fixed. A uniform shift of all live boards does not reproduce it: -0.05 gives 44.61 and -0.1 gives 43.75. Prediction held. So the gain comes from how shrink re-ranks moves, not from where it puts the level.

What stands. The pull acts through the ranking of sibling moves deeper in the tree, and almost all of it on boards with two legal moves (9.65). Correlations across boards mix boards of different value, so they cannot show a ranking effect inside one decision. The open test is inside decisions: on the decisions where shrink changes the move, is the new move better under V*, by legal-move class of the boards it leads to? The exact performance-difference identity (Lemma 149, the COND output: the P change is the sum over the new player's visits of the advantage of its move) measures this directly.

Reading for 4x4. The filter advice of 9.65 stands: use shrink on 2-move nodes first, then 4-move, and leave 3-move nodes out until a test shows otherwise. The rms rule of 9.64 for lambda stands. The reason shrink works on 3x3 is not known yet, so the 4x4 test has to judge it by build and by board class, not by a mechanism.

### 9.67 Inside the decisions: shrink picks moves that suit the player's own later play (Lean agent, 2026-11-22)

Question, from 9.66: on the decisions where shrink changes the move, is the new move better, and by how much under V* against under the player's own continuation? New mode SHRCMP=k in depth.rs. It builds the depth-k chain twice, with and without shrink, on the same leaves. Over the shrink player's visits it sums the advantage of its move under the base player's exact Q (Lemma 149: this sum equals the P change exactly). It splits the sum by the legal-move count of the decision board and by segment, and it also sums the V* advantage of the same changes. V*-tuned fit, exact, depth 8, lambda 0.1. The base player is 45.20 in every row.

SHRINKLM filters the node where the backup acts, not the decision board. So a decision on a 3-move board still changes when shrink acts only on 2-move nodes below it.

Identity by decision class (points of P; V* advantage of the changed moves in brackets):

| Shrink acts on nodes with | P | 2-move decisions | 3-move decisions | 4-move decisions | sum | V* advantage sum |
|---|---|---|---|---|---|---|
| all | 58.42 | +1.95 [+0.81] | +4.68 [+1.55] | +6.59 [-0.46] | +13.22 | +1.90 |
| 2 and 4 moves | 58.83 | +2.26 [+0.50] | +4.41 [+2.04] | +6.96 [+0.56] | +13.63 | +3.10 |
| 2 moves | 56.00 | +1.42 [+0.43] | +4.62 [+1.50] | +4.76 [+2.09] | +10.80 | +4.02 |
| 3 moves | 41.53 | -0.02 [-0.16] | -0.76 [-0.62] | -2.88 [-5.15] | -3.66 | -5.93 |

Changed decisions, share of the visits in each class: 8.3%, 19.5% and 31.5% with shrink everywhere. The churn is large. On 4-move decisions with shrink everywhere the changed moves gain +22.65 and lose -16.06 under the base player's Q.

Findings.

1. My prediction failed. Shrink on 2-move nodes acts mostly through decisions on 3 and 4-move boards above them (+9.38 of its +10.80). The gain is not on 2-move decisions.

2. The shrink moves are better for this player much more than they are better under optimal play. With shrink everywhere the identity is +13.22, but the same changes are worth only +1.90 under V*. The difference, +11.32, is the drop in the base player's future loss after the move: Q^base(s, a) = V*(s, a) - future loss, so identity minus V* advantage is the future loss avoided. So shrink steers toward boards where the depth-8 player's own later mistakes cost less. This is the reverse of what 9.66 item 4 suggested from correlations across boards, which is why that test misled.

3. Shrink on 3-move nodes is a plain ranking error. Its changes are worse under V* (-5.93), and the base player's later play softens part of that (-3.66). Almost all of it is on 4-move decisions.

Reading. A mean pull rewards a move whose subtree stays playable after a slip. That pays when the player slips often, which is the case here (error rates 9% to 34% by class, 9.66). Shrink is a correction toward the player's own future, not toward V*. This fits 9.63 (exact leaves lose with any lambda: an optimal player has no slips to insure against) and 9.64 (lambda grows with leaf noise).

For 4x4. Judge shrink by the base player's own outcome, not by agreement with a stronger reference: a shrink move that a deeper search calls worse can still be right for the player that has to play on. Keep 3-move nodes out.

By segment (identity, V* advantage in brackets; segments with less than 0.05 in both runs left out):

| Segment | shrink everywhere | of which 4-move decisions | shrink on 3-move nodes only | of which 4-move decisions |
|---|---|---|---|---|
| stage 107 | +2.96 [+0.23] | +1.16 [+0.01] | -1.85 [-1.88] | -1.53 [-1.60] |
| stage 106 | +2.98 [+0.14] | +1.83 [+0.07] | -0.44 [-0.35] | -0.35 [-0.23] |
| stage 105 | +0.38 [+0.05] | +0.23 [+0.04] | -0.07 [-0.10] | -0.05 [-0.10] |
| build 7 | +0.84 [+1.03] | +0.95 [+0.50] | +0.86 [-0.09] | +0.87 [-0.06] |
| build 6 | +2.37 [-0.72] | +1.91 [-0.62] | -1.58 [-0.75] | -0.68 [-0.36] |
| build 5 | +2.10 [+1.00] | -0.62 [-0.24] | -0.56 [-2.67] | -1.06 [-2.69] |
| build 4 | +1.98 [+0.61] | +1.55 [+0.23] | -0.07 [-0.08] | -0.10 [-0.10] |
| build 2 | -0.10 [-0.10] | -0.10 [-0.10] | 0 | 0 |
| build 1 | -0.35 [-0.35] | -0.35 [-0.35] | 0 | 0 |

4. The two stages before the arrival carry +5.94 of the +13.22, and V* sees only +0.37 of it. There the gain is almost all future loss avoided. The builds carry +7.29 with +1.92 visible to V*. The last two builds lose a little (-0.45), and V* sees all of that loss. So late in the game, where few slips remain, shrink is only a ranking error.

5. Shrink on 3-move nodes loses where shrink everywhere gains most: stage 107 (-1.85) and builds 6 and 5 (-2.14). Its V* loss is largest on 4-move decisions in build 5 (-2.69), and there the player's own later play hides most of it (-1.06).

For 4x4, the segment reading: try shrink first in the stages before an arrival and the middle builds, and leave it out of the last builds before a merge. A check against a deeper search will not see the stage gain, because that gain sits in the player's own later play.

Queue: the coordinator's lead from Zuckerman, Wilson and Nau's error-minimizing minimax. Lambda per node from an error estimate (spread of the children, move count) instead of one constant. Item 5 fits it: by these runs the best lambda is 0 at 3-move nodes and positive at 2 and 4-move nodes. A negative lambda is not tested.

### 9.68 Lambda per node: an error-weighted pull loses, and the constant pull is the right shape (Lean agent, 2026-11-22)

Question, from the coordinator's lead (Zuckerman, Wilson and Nau 2018, error-minimizing minimax): should the pull vary per node with an error estimate, and does a negative lambda at 3-move nodes help? V*-tuned fit, exact, depth 8. No shrink 45.20. Constant shrink 0.1 58.42 (reproduced). Shrink 0.1 on 2 and 4-move nodes 58.83 (9.65).

New env modes in depth.rs, all acting at max nodes only:
- SHRINKLAM=n:lambda,... sets lambda by legal-move count. Negative values are allowed.
- CURSE=sigma subtracts the Gaussian optimizer's-curse bias of the max. For each other move at gap g it subtracts theta phi(g/theta) - g Phi(-g/theta), with theta = sigma sqrt 2 in win-probability units. This is the continuous form of EMM: the error of a max grows with the number of close siblings. It pulls hardest when the moves are close and hardly at all when one move is clear.
- SHRINKQ=c subtracts c times the squared best-minus-mean gap. So the pull grows with the spread of the children.
- SHCLAMP keeps the value at or above the worst legal move, as shrink is for lambda up to 1.

| Variant | P (%) |
|---|---|
| lambda 0.1 at 2 and 4 moves, 3 moves +0.05 | 58.84 |
| same, 3 moves 0 (9.65) | 58.83 |
| same, 3 moves -0.05 | 56.70 |
| same, 3 moves -0.1 | 52.88 |
| 3 moves -0.05 only | 45.09 |
| CURSE 0.005 clamped | 44.89 |
| CURSE 0.01 clamped | 38.04 |
| CURSE 0.02 clamped / unclamped | 29.57 / 29.84 |
| CURSE 0.05 / 0.1 unclamped | 10.61 / 0.19 |
| SHRINKQ 0.3 clamped | 58.42 |
| SHRINKQ 1 (clamp never binds) | 50.51 |
| SHRINKQ 3 clamped / unclamped | 22.79 / 16.29 |

Findings.

1. A negative lambda at 3-move nodes costs. The best lambda there is 0 to +0.05, flat within 0.01 points. My prediction of a gain failed.

2. The curse correction loses at every strength, and fast. It is the opposite of shrink in shape. Shrink lowers a node whose best move stands alone above weak siblings. The curse correction lowers a node with several close good moves. 9.67 found that the gain comes from steering toward boards where the player's later slips cost little. Those are exactly the boards with several close good moves, so the curse correction steers away from them. This is a direct check of 9.67's reading, and it held.

3. A pull that grows with the gap gains nothing. SHRINKQ 0.3 ties the constant 0.1 at 58.42, and more loses. Over the gaps that matter the constant lambda is already the right shape.

4. EMM itself does not transfer as stated. Its rule removes the bias of a noisy max. Here de-biasing the max is not what pays. What pays is preferring forgiving subtrees, and the one free choice left is where to act (9.65, 9.67), not a per-node strength.

For 4x4: use one constant lambda with a node filter (2 and 4 moves, the stages before an arrival and the middle builds). Do not add a curse or spread term.

### 9.69 The rms rule under a nonlinear leaf, and a concave leaf beats shrink (Lean agent, 2026-11-22)

Question, from the 4x4 rms result (architecture agent): does the rms rule of 9.64 still find the P-best lambda when the leaves are in other units? And should the mean difference per band be removed first?

A pure rescaling of the leaf changes nothing, exactly. Shrink is affine-equivariant (9.63), so an affine map of the leaf leaves every move and P unchanged, and it multiplies V_d - V_(d+2) by one constant. So the question only has content for a nonlinear map. New env LEAFX=a maps each live fitted leaf v to (e^(a v) - 1)/(e^a - 1). Won and dead boards stay fixed. a > 0 is convex (risk-seeking at chance nodes), and a < 0 is concave (risk-averse). V*-tuned fit, exact, depth 8, with the rms of V_8 - V_10 over the depth-8 player's visits. The rms is in the transformed units. "Within" removes the mean difference per segment. "sd" removes the overall mean.

| a | lambda | P (%) | mean V_8 - V_10 | rms | rms within segments | sd |
|---|---|---|---|---|---|---|
| 0 | 0 | 45.20 | +0.0012 | 0.0307 | 0.0300 | 0.0307 |
| 0 | 0.05 | 55.73 | +0.0065 | **0.0261** | 0.0233 | 0.0253 |
| 0 | 0.1 | **58.42** | +0.0114 | 0.0277 | 0.0213 | **0.0253** |
| 0 | 0.2 | 53.10 | +0.0216 | 0.0357 | **0.0210** | 0.0285 |
| +4 | 0 | 27.12 | -0.0013 | 0.0358 | 0.0352 | 0.0358 |
| +4 | 0.1 | 37.63 | +0.0051 | 0.0290 | 0.0275 | 0.0286 |
| +4 | 0.2 | **39.61** | +0.0101 | 0.0272 | 0.0230 | 0.0253 |
| +4 | 0.3 | 37.95 | +0.0143 | **0.0266** | 0.0187 | 0.0224 |
| +4 | 0.5 | 29.50 | +0.0206 | 0.0276 | **0.0135** | **0.0184** |
| -4 | 0 | **59.19** | +0.0028 | **0.0245** | 0.0224 | **0.0243** |
| -4 | 0.05 | 58.18 | +0.0086 | 0.0266 | **0.0204** | 0.0252 |
| -4 | 0.1 | 53.32 | +0.0149 | 0.0328 | 0.0221 | 0.0292 |
| -4 | 0.2 | 46.90 | +0.0280 | 0.0463 | 0.0272 | 0.0369 |

Findings.

1. The plain rms stays within one grid step of the P-best lambda under all three leaves: 0.05 against 0.1, 0.3 against 0.2, and 0 against 0. My prediction failed. Removing the mean per segment makes it worse. That version picks 0.2 against 0.1, 0.5 or more against 0.2, and 0.05 against 0. Removing the overall mean also drifts high on the convex leaf. The reason: shrink lowers the deeper value more, because V_(d+2) has two more shrink layers. That mean shift is part of the cost of a too-strong lambda, so removing it hides the cost. Keep the plain rms. On 4x4 it gave lambda 0 overall, and the plain paired test agrees (9.70).

2. A concave leaf alone beats every shrink on the plain leaf. With no shrink, a = -2 gives 53.93, a = -4 gives 59.19, a = -8 gives 57.87, and a = -16 gives 42.28 (plain leaf 45.20, best shrink 58.83). On a concave leaf, shrink only costs: a = -4 with 0.05 gives 58.18, and a = -8 with 0.05 gives 45.21. Risk aversion at chance nodes does the work that shrink did at max nodes, and the two do not stack. A convex leaf collapses (27.12), and shrink buys back only part of it (39.61 at 0.2).

For 4x4: the f94 leaf is in score units. Whether score is convex or concave in the chance of 32768 decides which way a leaf transform should go, and it has to be measured by band, not assumed. A concave transform of the leaf is the cleaner test than shrink, because it acts at chance nodes and does not charge single-move positions at max nodes.

Addendum: where the concave leaf gains. The depth output splits the loss to V* exactly by segment (decision cost; P = V* minus their sum). Plain leaf 28.48 points of decision cost, a = -4 14.49, shrink 0.1 15.26. The gain by segment, with the plain leaf's cost first:

| Segment | plain cost | concave gain | shrink 0.1 gain |
|---|---|---|---|
| stage 128 | 7.57 | +5.51 | +5.28 |
| stage 64 | 3.49 | +2.50 | +2.73 |
| build 128 | 3.59 | +1.99 | +1.66 |
| build 64 | 4.99 | +1.75 | +0.46 |
| build 32 | 3.66 | +0.99 | +0.53 |
| build 16 | 3.84 | +0.66 | +2.09 |
| stage 32 | 0.72 | +0.64 | +0.70 |
| build 8 | 0.57 | -0.04 | +0.20 |
| build 4, build 2, end | 0.01 to 0.02 each | -0.01, -0.00, -0.02 | -0.10, -0.34, +0.01 |

The concave gain also tracks the player's own slips: correlation 0.89 with the plain cost (shrink 0.83). Segments below 1 point of plain cost give +0.59 in sum and those above give +13.40. Where the player does not slip, the concave leaf costs almost nothing (-0.07 in sum over the last four segments), while shrink costs -0.43 there. On 3x3, LEAFX acts on live fitted leaves in win probability [0, 1], with dead at 0 and won at 1 fixed, and on every segment of the search.

### 9.70 Why the 3x3 shrink gain did not carry to 4x4: it pays only where the player's own decisions lose (Lean agent, 2026-11-22)

The 4x4 fact (MAXLAM R1 on f94, 1,000 plain pairs from empty): lambda 0.02 +2.6 +- 1.7, 0.03 +2.0 +- 1.7, 0.05 -8.9, 0.1 -27.6, 0.15 -42.4, filter 2 and 4 moves -23.4. The losses sit in the open game and grow with lambda. The last stage (32512 to 32768) reads plus, ungated.

3x3 already gave the condition, and the 4x4 test did not meet it. Per segment, the shrink gain of 9.67 (shrink 0.1 everywhere, exact identity) against the base player's own decision cost (points of P lost to non-optimal moves in that segment, from the depth output, V* as the reference):

| Segment | base decision cost | shrink gain |
|---|---|---|
| stage 128 | 7.57 | +2.96 |
| build 64 | 4.99 | +2.37 |
| build 16 | 3.84 | +1.98 |
| build 32 | 3.66 | +2.10 |
| build 128 | 3.59 | +0.84 |
| stage 64 | 3.49 | +2.98 |
| stage 32 | 0.72 | +0.38 |
| build 8 | 0.57 | +0.02 |
| build 4, build 2, end, stage 16 | 0.01 to 0.02 each | -0.10, -0.35, 0.00, +0.02 |

The correlation over the 12 segments is 0.91. Segments where the base player loses less than 1 point to its own decisions give -0.03 in sum. Segments above 1 point give +13.23. 9.67 showed the mechanism: shrink's gain is the player's later slips avoided (+11.32 of +13.22), not better moves under V*. Where the player does not slip there is nothing to insure, and shrink is a pure ranking cost. 9.63 said the same from the leaf side: exact leaves lose at every lambda, and the best lambda tracks the leaf noise.

So the 3x3 model did not miss the 4x4 result. The 3x3 test player was the wrong analogue. The V*-tuned fit loses 28.5 points to its own decisions on a game worth 73.7, with error rates of 9% to 34% per decision (9.66). That is a weak player everywhere. f94 with search plays the open game almost without loss, and that is where the 4x4 loss sits. A 4x4 lambda only has something to buy where our own player loses games by its moves: the last stage, and the squeeze before each carry (g2048-build-step-gap). The plus in the last stage fits this.

Check of the corner-lock guess. On 3x3 the gain sat on decisions above 2-move nodes (9.65, 9.67), so charging single-safe-move positions paid there. That fits both readings: on 3x3 the weak player slips in those positions, and on 4x4 f94 holds the lock reliably. The lock guess and the slip reading agree on 4x4. They differ only on a board where the lock is held by a weak player, which neither test had.

Rule for every 3x3 lesson carried to 4x4. Carry the condition, not the setting. A 3x3 lesson holds on 4x4 only in the band where our 4x4 player has the same failure the 3x3 player had. For shrink that means: gate lambda on the band's own loss rate (bands where games are lost by moves), keep 0 elsewhere, and read the result by band. The overall rms rule gave 0 on 4x4 and was right. Its band-level reading (0.03 to 0.06 on open boards) was not confirmed by play, so trust band rms only together with a band with real losses.

Also for later 3x3 tests: calibrate the 3x3 player to the 4x4 player's decision loss per band before testing a search change. One way is a fit whose per-segment decision cost matches the 4x4 loss profile: near 0 early, and concentrated before carries and in the last stage.

### 9.71 A 3x3 player calibrated to the 4x4 loss profile, and what it predicts for the concave leaf and the work-row rule (Lean agent, 2026-11-22)

Why: 9.70 said a 3x3 lesson carries to 4x4 only where the 4x4 player has the same failure as the 3x3 player. The 4x4 player loses almost nothing in the open game, and its losses sit late. g1h (shrink 0.1 at max nodes from 32512, +0.61 +- 0.27 luck-adjusted, flat from 30720) fits that. So I built a 3x3 player with that profile and tested the 4x4 queue on it.

New env modes in depth.rs:
- FITSEGS restricts the fitted leaf to the listed segments, with V* leaves elsewhere.
- MIXP=k gives the exact value of a mixed depth-k player. On roots in ROOTSEGS it uses the modified chain (shrink, LEAFX) or a work-row root filter. Elsewhere it uses the plain chain. It prints P and the decision cost per segment against V*. P = V*(start) minus the sum of the costs, and the sum checks exactly: on the plain fit MIXP gives 45.1956 and 28.4818, as in 9.66.

The calibrated player c1: V*-tuned fit leaves only after the 256 arrival (builds 128 to end), V* leaves before, depth 8. P 51.14, decision cost 22.53 against V* 73.68. The cost is 0 before stage 128, 2.54 in stage 128 (the seam between V* leaves and fitted leaves at the arrival), 19.3 in builds 128 to 16, and under 0.7 in builds 8 to end. So it is perfect early, it loses in the builds before the last ones, and it does not lose in the last builds, where the deaths are the game's own toll. The two alternatives were worse matches. With the fit from stage 128 (c2) the seam cost moves to stage 64 (6.71), for 43.86. c1 at depth 4 gives 8.65 (too weak). G below means builds 128 to 16, where c1 loses.

Decision cost by segment (points), depth 8:

| Player | P | stage 128 | build 128 | build 64 | build 32 | build 16 | build 8 | builds 4, 2 |
|---|---|---|---|---|---|---|---|---|
| c1 | 51.14 | 2.54 | 5.53 | 5.26 | 4.13 | 4.37 | 0.65 | 0.04 |
| shrink 0.1 everywhere | 57.87 | 2.59 | 3.10 | 4.30 | 3.10 | 1.77 | 0.38 | 0.46 |
| shrink 0.1 on G (nodes and roots) | 56.60 | 2.54 | 3.61 | 4.18 | 3.09 | 3.07 | 0.54 | 0.03 |
| shrink 0.05 on G | 56.57 | 2.54 | 3.40 | 4.52 | 3.11 | 2.95 | 0.56 | 0.03 |
| shrink 0.1 on builds 8 to end | 50.78 | 2.54 | 5.53 | 5.26 | 4.13 | 4.37 | 0.64 | 0.42 |
| concave a = -1 on G roots | 55.53 | 2.54 | 4.52 | 4.32 | 2.96 | 3.16 | 0.59 | 0.05 |
| concave a = -4 on G roots | 57.79 | 2.54 | 3.50 | 3.34 | 2.71 | 3.17 | 0.59 | 0.04 |
| concave a = -4 on all roots | 61.61 | 0.22 | 1.63 | 3.41 | 2.78 | 3.31 | 0.64 | 0.05 |
| work-row rule 1 on G | 47.03 | 2.54 | 10.93 | 5.13 | 3.53 | 3.92 | 0.57 | 0.01 |
| work-row rule 2 on G | 9.50 | 2.54 | 28.06 | 19.22 | 8.76 | 5.40 | 0.13 | 0.03 |
| work-row rule 1 on all roots | 37.70 | 12.13 | 6.78 | 3.80 | 2.82 | 3.16 | 0.46 | 0.01 |
| work-row rule 2 on all roots | 4.12 | 19.46 | 20.82 | 14.03 | 6.39 | 3.93 | 2.33 | 0.43 |

The work-row rule as tested: the largest tile in a corner, and for some orientation each line farther from the corner line holds tiles at least one rank below the nearer line. Rule 1 means below the nearer line's largest tile. Rule 2 means below its smallest tile. As a root filter, the player plays the best move whose afterstate keeps the rule, and the search move if none does.

Findings.

1. The 9.70 rule holds on the calibrated player. Shrink gains where c1 loses by its moves: +5.46 gated to G, the same at 0.05 and 0.1. It costs where c1 does not lose: -0.36 gated to the last builds. The g1h result fits the gated row, and gating to the last builds is the 3x3 analogue of a gate where no moves are lost.

2. Shrink everywhere gains more than shrink on G (+6.73 against +5.46). The extra is at build 16 (1.77 against 3.07). It comes from shrink at nodes below G inside searches rooted in G, and it outweighs the cost in builds 4 and 2. So a node gate should cover the nodes that searches from the losing band reach, not only the band. In 4x4 terms: gate the roots to where moves lose, and let shrink act at every node of those searches.

3. The concave leaf beats shrink on the same gate: a = -4 +6.65 and a = -1 +4.39 on G roots, against +5.46. On all roots, a = -4 gives +10.47. The extra +3.8 is the seam at the arrival: stage 128 cost 2.54 falls to 0.22, and build 128 cost 3.50 to 1.63. A concave leaf repairs a seam where the fitted values after an arrival sit too high against the values before it. The 4x4 16384 arrival seam (one-sided, -42k after the arrival costs -1.19) is the same kind of seam.

4. The work-row rule loses as a filter, at every gate. Rule 1 changes the move on only 1.6% of the build-128 visits, yet it costs 5.4 points there. The moves it overrides are worth a lot. Rule 2 collapses the player.

Predictions for 4x4 from this lab (odds are mine, sizes scale with our late decision loss):
- la1 and la4 from 32512: both plus, la4 above la1, each about the size of g1h or larger (+0.5 to +1.5 for la4). Odds 65% that la4 beats g1h at the same gate. If the gate is widened to include the 16384 arrival boards, expect a further gain from the seam repair. Odds 55%, because the 4x4 seam is one-sided and smaller.
- Stacking a concave leaf with shrink: likely no gain. On 3x3 they did not stack (9.69: a = -4 with 0.05 gave 58.18 against 59.19).
- The work-row rule as a root filter: a loss. Odds 85%, more where it binds more. Read it as a description of how strong play looks, not a rule to force on the search.

Tie-break test (WORKTOL: the rule's move is played only when its value is within tol of the best, in win-probability units), on G roots:

| Rule, tol | P | changed share of build-128 visits |
|---|---|---|
| rule 1, 0.005 | 51.18 (+0.03) | 0.3% |
| rule 1, 0.02 | 51.21 (+0.06) | 0.6% |
| rule 2, 0.005 | 50.66 (-0.49) | 2.6% |

5. As a tie-break, rule 1 is neutral to slightly plus. My prediction of a 1 to 3 point loss at 0.02 failed. Rule 2 still loses. The hard filter's cost (-4.11) comes from the moves it forces where the search sees a gap above 0.02. For 4x4: if the rule is tried at all, use the weak form (each farther line below the nearer line's largest tile), only among near-equal moves, and expect a size near 0.

### 9.72 Picking the leaf curvature without V*: the own-outcome rms on roots inside the band (Lean agent, 2026-11-23)

Question (coordinator, for the architecture agent's seam arm): find a rule that picks the curvature a of u = (e^(a v) - 1)/(e^a - 1) from data a player has, with no V*. It must land near the P-best a on c1 (9.71) with G roots gated, on all roots with the seam included, and on a case left out of the fitting.

New MIXSELF output in MIXP, over the gated roots of the mixed player:
- the rms of V_8 - V_10 in transformed units, and that rms divided by the sd of V_8;
- the same after mapping back through the inverse transform v = ln(1 + u (e^a - 1))/a;
- the bias and rms of the mapped-back V_8 against the player's own outcome V^pi from that root. On 4x4 this is what the player's own games give.

| Case | a | P | transformed rms | transformed rms / sd | mapped-back rms / sd | own-outcome bias | own-outcome rms |
|---|---|---|---|---|---|---|---|
| c1, G roots | 0 | 51.14 | 0.0330 | 0.382 | 0.382 | +0.158 | 0.180 |
| | -1 | 55.53 | 0.0296 | **0.373** | 0.398 | +0.114 | 0.141 |
| | -2 | 55.91 | 0.0292 | 0.385 | 0.430 | +0.108 | 0.132 |
| | -4 | **57.79** | **0.0286** | 0.406 | 0.484 | +0.082 | **0.110** |
| | -6 | 56.72 | 0.0308 | 0.431 | 0.476 | +0.073 | 0.113 |
| | -8 | 54.93 | 0.0326 | 0.442 | 0.425 | +0.066 | 0.132 |
| c1, all roots | 0 | 51.14 | 0.0261 | 0.289 | 0.289 | +0.188 | 0.204 |
| | -1 | 58.99 | **0.0234** | 0.265 | 0.230 | +0.067 | **0.094** |
| | -2 | 59.34 | 0.0254 | 0.246 | 0.195 | +0.003 | 0.105 |
| | -4 | **61.61** | 0.0288 | **0.226** | 0.186 | -0.112 | 0.219 |
| | -6 | 60.77 | 0.0313 | 0.227 | 0.185 | -0.161 | 0.284 |
| | -8 | 58.85 | 0.0329 | 0.231 | **0.182** | -0.180 | 0.314 |
| plain fit, all roots (left out) | 0 | 45.20 | 0.0307 | **0.273** | 0.273 | +0.161 | 0.179 |
| | -2 | 53.93 | 0.0267 | 0.315 | **0.265** | +0.091 | 0.114 |
| | -4 | **59.19** | **0.0245** | 0.328 | 0.302 | +0.050 | **0.087** |
| | -8 | 57.87 | 0.0262 | 0.338 | 0.293 | +0.051 | 0.120 |

Bold marks the P-best a and the pick of each criterion.

Findings.

1. Self-consistency between depths does not pick a. Mapped back, it picks 0 on G and -8 on all roots. Divided by the sd, in transformed units, it picks -1, -4 and 0 on the three cases. The raw transformed rms picks -4, -1 and -4, but it is not scale-free, so it cannot carry to f94 points.

2. The own-outcome rms picks the P-best a on two of the three cases (-4 on G roots and on the left-out plain fit). On all roots it picks -1, which gives 58.99 against 61.61. The reason is the seam roots. At stage 128 the search value mixes V* leaves before the arrival, which are not transformed, with transformed leaves after it. So mapping it back through the inverse is wrong there, and the bias at stage 128 jumps from +0.22 to -0.23 between a = 0 and -4. Restricted to the G roots, under the same all-roots player, the own-outcome rms is 0.181, 0.135, 0.127, 0.103, 0.108 and 0.130 for a = 0 to -8. Its minimum is at -4, the P-best a.

3. So the rule is: the own-outcome rms of the mapped-back search value, measured only on roots whose searches see transformed leaves alone. It picks the P-best a in all three cases. The seam roots get the same a and are judged by play, not by this rule.

4. The own-outcome bias does not cross 0 at the best a. On G it stays positive at every a. Do not pick a by zero bias.

The rule for f94 per band (for the architecture agent):
1. Band B = roots with tile sum at or above the gate (32512). Because the tile sum only grows, every leaf of a search from a root in B is in B. So B has no seam roots, and the rule applies directly. For a gate below an arrival, measure only on roots where no leaf falls outside the transformed band.
2. Transform the f94 leaf in B as planned: u = C (e^(a v/C) - 1)/(e^a - 1), with C the band's 95% quantile of f94 values.
3. For each a on a grid (0, -1, -2, -4, -6, -8), play games with the transform on B roots. At each root in B record the search value U, mapped back: V = (C/a) ln(1 + (U/C)(e^a - 1)). Record also the realized value of the quantity f94 predicts, from that root to the end of that game.
4. Pick the a with the smallest rms of V minus the realized value over the B roots. Do not use zero bias, and do not use the depth-to-depth rms.
5. Report by sub-band, for example 32512 to 32639 and 32640 and up, and pick a per sub-band if the minima differ.

Why this is cheaper than P: the rms differences between neighbouring a values are large (0.087 against 0.114 and 0.120 on the plain fit), and every root in B gives a data point. P differences of 1 point need thousands of games. Odds that the rule lands within one grid step of the play-best a on 4x4: 60%. The 3x3 evidence is three cases, one fitted and two that held. On 4x4 the target is points, not wins.

### 9.73 The curvature does not track the fit's error, and the shrink gain sits at nodes with a near-dead move (Lean agent, 2026-11-23)

Three coordinator questions, one model: the 3x3 tunnel to 512, the V*-tuned fit (P 45.20 at depth 8) and the calibrated player c1 (P 51.14, V* leaves before the 256 arrival, fit after it). Builds 128 to 16 are the gated roots G.

**Osogami: does the play-best a track the fit's error per segment?** The fit leaf at the root, per segment, against V* and against the player's own outcome (plain fit, MIXSELF):

| segment | sd against V* | bias against own outcome |
|---|---|---|
| stage 128 | 0.129 | +0.121 |
| stage 64 | 0.076 | +0.158 |
| stages 32 to 2 | 0.052 down to 0.002 | +0.133 to +0.161 |
| build 128 | 0.050 | +0.146 |
| build 64 | 0.094 | +0.137 |
| build 32 | 0.101 | +0.110 |
| build 16 | 0.188 | +0.102 |
| builds 8 to 2 | 0.33 to 0.34 | +0.02 to +0.13 |

The bias is nearly the same everywhere, so it cannot set a per segment. The sd varies by a factor of 150. Curvature applied on one segment's roots only (plain fit):

| roots | a=−1 | −2 | −4 | −8 | best |
|---|---|---|---|---|---|
| stage 128 (sd 0.129) | 45.67 | 46.86 | 48.31 | 47.97 | −4, +3.11 |
| stage 64 (sd 0.076) | 45.61 | 46.72 | 47.49 | 48.59 | −8, +3.39 |

The segment with the larger error wants less curvature. That is the opposite of the robustness reading. Only two segments were run (I cut the build segments to answer the two later questions first), so this is weak evidence. The stronger test is the next one.

**A calibrated value.** I shifted every fitted leaf by −0.13, its mean bias against the own outcome (CALSHIFT), and swept a with the own-outcome rule of 9.72:

| a | P | own-outcome rms | own-outcome bias |
|---|---|---|---|
| 0 | 43.45 | 0.089 | +0.047 |
| −1 | 46.86 | 0.073 | +0.022 |
| −2 | 51.42 | 0.073 | −0.022 |
| −4 | 56.82 | 0.084 | −0.052 |
| −8 | 61.05 | 0.124 | −0.091 |

With the bias removed, curvature helps more than before (61.05 at −8 and still rising, against 57.87 unshifted). So the concave leaf does not correct the fit's error. It acts on the distance between live leaves and the dead value: it stretches differences among low leaves, so chance nodes with a near-death spawn lose value. Moving the leaves toward 0 puts more of them on the steep part of the map. The own-outcome rule now picks −1 or −2, so it only picked −4 on the plain fit because the map also cancelled the +0.13 bias. The rule is a calibration criterion, and it under-curves any value that is already calibrated.

Consequences for 4x4. On f94 the points are 150k above what the game makes, so there is no outcome for the rule to fit. On a win-objective net (win1m, win1o) the rule has a target, but this result says it will pick mild curvature where play wants strong curvature. Neither case gives a from a measured error. Set a by a direct play test per band. The quantity that should predict where a helps is the mass of chance nodes with a near-dead spawn, not the value error.

**Why la4 did nothing on 4x4.** The map is steep only near the dead value. At 32512 and later with f94 points mapped by C (the 95% quantile), the live leaves sit near the top of the map, where u is almost linear. So it flipped 102 of 4,000 games. On 3x3, c1's fitted leaves after the 256 arrival include many low values in builds 64 to 16, where the deaths are.

**Shrink is a switch on nodes with a near-dead move.** c1, shrink on G, gated by the node's gap (best minus mean of the legal moves, in [0,1] units) and by its worst legal move:

| shrink on | λ | P | gain over c1 |
|---|---|---|---|
| all nodes | 0.05 / 0.1 / 0.2 / 0.4 | 56.57 / 56.60 / 52.55 / 38.22 | +5.43 / +5.46 / +1.41 / −12.92 |
| gap ≥ 0.1 | 0.1 | 56.81 | +5.67 |
| gap ≥ 0.2 | 0.05 / 0.1 / 0.2 / 0.4 | 57.13 / 56.90 / 53.86 / 37.78 | +5.99 / +5.76 / +2.72 / −13.36 |
| gap ≥ 0.3 | 0.1 | 55.04 | +3.90 |
| gap < 0.1 only | 0.1 | 47.16 | −3.98 |
| gap < 0.2 only | 0.1 | 43.24 | −7.90 |
| worst move < 0.05 | 0.1 | 57.45 | +6.31 |
| worst move < 0.15 | 0.1 | 56.88 | +5.74 |
| gap ≥ 0.2, worst move ≥ 0.15 | 0.1 | 54.02 | +2.88 |

All the gain sits on large-gap nodes, and small-gap shrink is a pure cost. The best single gate is "the node has a legal move below 0.05", that is a move that is close to death. It beats ungated shrink by 0.85. Per build, that gate cuts the decision cost in every build from 128 to 16 (5.53 to 4.03, 5.26 to 3.61, 4.13 to 2.88, 4.37 to 2.59). Large gaps without a near-dead move cut only build 16 (4.37 to 2.48). Small-gap shrink adds cost in builds 64 and 16.

The mechanism: shrink lowers a max node's value by λ(b − mean). A node with a near-dead move has a large b − mean, so the parent sees it as worse. This is a penalty on positions where one of your own moves dies, a danger signal from siblings. A leaf map is monotone, so at a max node it never changes which child is best and never sees the siblings. It can act only through chance-node averages. That is why the leaf map leaves these nodes alone, and why la4 and shrink are different tools.

On 3x3 the flat range is 0.05 to 0.1, and 0.2 already costs 3 points, even with small-gap nodes removed. On 4x4 the flat range is 0.05 to 0.2. Both fit a switch: a few decisions flip as soon as the penalty passes their margin, and larger λ adds nothing until it starts to flip good decisions.

**For the architecture agent.** Gate shrink to max nodes that have a legal move near death, and run λ 0.05 against g1h. On f94, "near death" must be read without a calibrated value: a move whose search value is a terminal loss inside the search, or whose value is below a low quantile of the band. Prediction: as good as ungated shrink (+0.6) or better, with fewer games differing. Odds 55%, because the 4x4 decision losses at 32512 may not be near-death decisions.

Predictions in the journal: best a flat at −4 across segments (missed: −4 and −8 on the two segments run); link to the fit sd weak (held, and it ran the wrong way); with the bias removed, the rule moves to −1 or −2 (held) while the P-best stays at −4 or −2 (missed: −8 and still rising); gap ≥ 0.2 keeps 80% of the gain (held, 105%); gap < 0.1 keeps under 20% (held, it costs); near-death < 0.15 keeps 80% (held, 105%); large gap without a near-dead move keeps under 30% (missed: 53%); λ flat from 0.05 to 0.4 on large-gap nodes (missed: flat only from 0.05 to 0.1).

### 9.74 Freedom inside the stage with real ordered tiles: strict chain order costs 0.35 points on 3x3 (Lean agent, 2026-11-23)

Question (coordinator, from A's 3x4 reduced model): A finds that a frozen row costs 13 points when tiles are anonymous, 0 when chain order is enforced, and that one temporary break of the order is worth +10 points (0.896 against 0.795). Here is the same split on a game where order is real: the exact 3x3 tunnel to 512 (V* P = 73.68).

**The restriction (depth.rs, FRAME=k, FRAMETIE).** The frame is a snake path that starts at a corner holding the largest tile. Its chain is the longest strictly decreasing run of nonzero tiles from that corner along the path, capped at k tiles. When two paths from the corner have chains of the same length, the one with larger values is the frame. A move keeps the frame if every chain tile ends on the path at an index no larger than its own. So a chain tile may stay, take a merge, or slide toward the corner when the tile in front merged. It may never step off the path or away from the corner. Tiles outside the chain are free. If the largest tile is not in a corner there is no frame. If no legal move keeps the frame, the player must break it, and the break is counted. The restricted value is the exact optimum over all policies that obey this rule. k = 1 is a corner lock, k = 2 and 3 are a row frame (the row of the corner), and k = 4 to 9 bend into the snake. V* itself is the player that may break the chain at any time and repair it later. So V* minus the restricted value is the value of temporary breaks.

**Strict order against free breaks, whole game:**

| frame | P | loss against V* |
|---|---|---|
| none (V*) | 73.68 | |
| k = 1, corner lock | 73.58 | 0.09 |
| k = 2 | 73.51 | 0.16 |
| k = 3, full row | 73.33 | 0.34 |
| k = 4 | 73.33 | 0.35 |
| k = 9, whole snake | 73.33 | 0.35 |

The strict player is almost never forced to break: forced breaks are 2.9% of its visits in stage 4 and 0.8% in stage 8, where the largest tile is a 4 or an 8, and under 0.03% of visits from stage 16 on. So on 3x3 the strict chain player is a real strategy, and it loses 0.35 points of 73.68. Temporary order breaks are worth 0.35 points here, against A's 10.

**Per segment.** The restriction applied in one segment only, with V* play outside it. Two numbers per segment: the loss of P from the start (the player knows the rule is coming and may prepare for it), and the gap at V*'s own arrival boards (V* played up to the segment, then the rule starts):

| segment | k = 3 loss from start | k = 3 gap at V*'s arrivals | k = 9 loss from start | k = 9 gap at V*'s arrivals |
|---|---|---|---|---|
| stages 2 to 32 | 0.000 | under 0.05 | 0.000 | under 0.05 |
| stage 64 | 0.006 | 0.10 | 0.007 | 0.28 |
| stage 128 | 0.073 | 4.86 | 0.075 | 6.08 |
| build 128 | 0.094 | 1.15 | 0.099 | 2.30 |
| build 64 | 0.167 | 36.86 | 0.182 | 22.34 |
| build 32 | 0.177 | 40.29 | 0.179 | 41.04 |
| build 16 | 0.176 | 22.35 | 0.166 | 15.39 |
| build 8 | 0.147 | 22.99 | 0.149 | 7.97 |
| build 4 | 0.111 | 1.18 | 0.058 | 0.11 |
| build 2 | 0.039 | 0.13 | 0.020 | 0.07 |
| end | 0.184 | 73.82 | 0.177 | 70.76 |

Points per arrival, arrival mass near 1 in every segment. The losses from the start do not add up to the whole-game loss, because each run lets the player prepare in every other segment.

The two columns differ by a factor of 100 to 400, and this is the main result. On V*'s own boards the strict rule is very costly in the builds after the 256: 22 to 41 points per arrival, and 71 to 74 points in the last step. But a player who knows the rule ahead shapes its board before the segment and loses under 0.2 points. So freedom inside a stage is worth a lot to a player whose board was built with freedom in mind. It is worth almost nothing to a player who builds for the chain from the start, because the same outcome can be reached in order. V* itself breaks the k = 9 frame often: on 10 to 16% of its moves in stages 2 to 128 and builds 128 to 16, on 22% in stage 4 and in the last step, and on under 2% in builds 4 and 2. Yet the strict player loses only 0.35 points. So almost all of V*'s breaks are choices among moves of nearly equal value, not needs.

**What this means for A's +10.** The 3x3 check does not reproduce it. Three readings, in my order of odds:
1. The +10 comes from the reduced model's state, not from 2048. If the model scores a stage from a fixed start board, the strict player cannot prepare for it. That is my "gap at V*'s arrivals" column, which is also large here (22 to 41 points in builds 64 to 8). The test is to run A's strict player from boards that a strict player itself produces. Odds 55%.
2. 3x3 is too small for breaks to pay. On 9 cells the chain is the whole board, and there is no room to park a second chain. On 3x4 and 4x4 a break can hold a second group. Odds 30%. An exact 3x4 check with depth.rs would settle it. I have not checked whether its state space fits in memory.
3. My rule is looser than A's, so my strict player is stronger. It may re-choose the frame between the row and the column when the chains have the same length and values, and tiles outside the chain are free. Odds 15%. The tie-break cost only 0.01 at k = 9 (0.34 loose against 0.35 strict), so the slack in my rule is small.

For 4x4: a player that keeps the chain strictly from the start of each stage loses little on 3x3. Breaking the chain only pays when the board was already shaped for it. So a strict-chain arm is worth testing only if it governs the whole stage, not if it switches on partway through, where the 3x3 gap is 20 to 70 points per arrival.

Predictions in the journal: the corner lock costs 2 to 6 points (missed: 0.09); the row frame costs 15 to 30 points (missed: 0.34); the loss sits in the builds after the 256 (held: 0.15 to 0.18 per build at k = 3, against under 0.01 in stages 2 to 32); the per-arrival gap in builds 64 to 16 is above 13 points (held on V*'s boards: 22 to 40); the stages before the 256 are under 2 points (held, except stage 128 on V*'s boards: 4.9 to 6.1); the tie-break adds under 0.5 points (held: 0.0 to 0.18).

### 9.75 Full boards on 3x3: survival is decided before the board fills, not by the move on it (Lean agent, 2026-11-23)

Question (coordinator, from A's 4x4 study of 20480 to 28672): d8 has more boards with no empty cell (23% against our 11%) but dies 3.4 times less per such board. What makes a full board survivable, which features carry it, and does deeper search or a better value buy it? Exact 3x3 tunnel to 512. A full board is a board with no empty cell after the spawn. The death risk of a move is the chance that the next spawn leaves a dead board. Mode FULL in depth.rs.

**Deaths per full-board visit, after the 256 arrives** (before the 256 all players are 10 to 100 times safer):

| player | P | share of visits on full boards | deaths per full-board visit | death risk of its move on live full boards |
|---|---|---|---|---|
| V* | 73.68 | 0.40 | 5.5e-3 | 3.9e-3 |
| fit, depth 8 | 45.20 | 0.46 | 9.3e-3 | 7.7e-3 |
| fit, depth 4 | 6.00 | 0.48 | 2.2e-2 | 2.0e-2 |
| fit, depth 2 | 1.15 | 0.49 | 2.6e-2 | 2.3e-2 |
| eval, depth 8 | 36.69 | 0.40 | 1.6e-2 | 1.4e-2 |
| eval, depth 4 | 10.48 | 0.44 | 2.4e-2 | 2.2e-2 |
| eval, depth 2 | 2.40 | 0.40 | 3.4e-2 | 3.1e-2 |

Depth buys survival: the fit goes from 2.6e-2 to 0.93e-2 between depth 2 and depth 8. A better value buys it too: the fit beats the eval at every depth, and V* is 1.7 times safer than the fit at depth 8. The share of full boards does not track survival: the fit at depth 8 is on full boards more often than V* and dies more. So on 3x3 "fuller but safer" is not a law. The 4x4 pattern (d8 fuller and safer) is one case of a better player, not a sign that a fuller board is good.

**Features.** Death risk per full-board visit after the 256, by bin (share of full boards, then risk in units of 1e-3):

| feature | V* | fit depth 8 | eval depth 8 |
|---|---|---|---|
| equal pairs 1 / 2 / 3+ | 0.31: 11.9 / 0.46: 0.6 / 0.24: 0.1 | 0.34: 19.5 / 0.45: 2.5 / 0.22: 0.1 | 0.34: 37.4 / 0.47: 3.1 / 0.20: 0.1 |
| repeated values 2 / 3 / 4+ | 0.18: 18.4 / 0.43: 1.3 / 0.36: 0.0 | 0.19: 27.0 / 0.46: 4.2 / 0.32: 0.6 | 0.22: 31.8 / 0.42: 10.5 / 0.33: 1.6 |
| legal moves 2 / 4 | 0.60: 6.3 / 0.40: 0.3 | 0.60: 12.6 / 0.40: 0.5 | 0.63: 21.7 / 0.37: 0.8 |
| chain length 3 / 4 | 0.40: 0.9 / 0.43: 6.9 | 0.44: 5.1 / 0.49: 9.8 | 0.30: 10.3 / 0.50: 9.9 |
| largest tile cornered no / yes | 0.09: 5.8 / 0.91: 3.8 | 0.04: 14.0 / 0.96: 7.5 | 0.11: 48.3 / 0.89: 9.7 |

Repeated values counts tiles whose value appears more than once on the board.

The risk sits almost entirely on full boards with one equal pair (or two repeated values). There the move has one merge, frees one cell, and the spawn fills it. With two pairs or more the risk is near 0. Chain length and the cornered largest tile do not order the risk for V*: its 4-chains are riskier than its 3-chains. A bad corner matters only for the weak eval player.

All three players have the same mix of bins (one-pair boards are 31 to 34% of full boards). The gap is inside the bins, in the same way A found that won and lost 4x4 games look the same on every board statistic. Inside the one-pair bin, V* of the board is 0.816 on V*'s boards, 0.717 on the fit's and 0.602 on the eval's. The difference is in finer detail than any of these features.

**Move on the full board, or the board itself?** On each player's live full boards after the 256, the death risk of three moves:

| boards of | its own move | V*'s move | safest move | one-pair boards: own / V*'s / safest |
|---|---|---|---|---|
| V* | 3.9e-3 | 3.9e-3 | 1.7e-3 | 11.9 / 11.9 / 4.7 e-3 |
| fit depth 8 | 7.7e-3 | 8.5e-3 | 5.2e-3 | 19.5 / 21.6 / 12.4 e-3 |
| eval depth 8 | 14.0e-3 | 19.5e-3 | 10.6e-3 | 37.4 / 53.0 / 27.8 e-3 |

V*'s move on the players' own full boards is more dangerous for the next spawn than the players' own moves. V* also takes 2.3 times the risk of the safest move on its own boards. So the optimum buys long-run value with immediate squeeze risk, and a full-board survival tactic (take the safest move) is not what separates it. On the fit's boards, V*'s moves would still die 1.8 times more than on V*'s own boards (21.6 against 11.9 per one-pair visit). The board the player arrives on carries most of the gap.

**Answer.** A full board is survivable when it holds more than one merge: two equal pairs, or four or more repeated values. The risk on a one-pair board depends on where the freed cell lands next to the spawn. Which one-pair boards a player reaches is decided in the moves before the board fills. Deeper search and a better value both buy survival, and they buy it there. The full-board move carries little of the next-spawn death risk, and a safest-move rule would cut against the optimum. (Correction from 9.76: in long-run value the full-board moves still carry 44% of the fit's decision cost after the 256. What they lose is future value, not the next spawn.)

For 4x4: I expect a squeeze-avoidance rule on zero-empty boards (prefer the move that keeps a merge after the spawn) to lose or stay flat (odds 65%). The place to look is the two to four moves before the board fills, and the merge supply they leave: equal pairs and repeated values at the moment the last empty cell goes. The next exact step is to measure the decision cost of each player on the last moves before a full board, against its cost elsewhere.

Predictions in the journal: V* sits on full boards more often than the depth players (missed: 40% against 46% for the fit at depth 8) and dies less per full board (held); equal pairs carry the risk while chain length and the cornered largest tile carry little (held in the bin means; the variance-share number I printed is useless because the risk is a spike on rare boards); depth 2 to 8 halves deaths per full board (held: 2.8 times for the fit, 2.1 for the eval) and V* halves them again (missed: 1.7 times over the fit); the fit dies less than the eval at the same depth (held at 2, 4 and 8); V*'s move cuts the risk on the fit's one-pair boards by under a third (held: it raises it).

### 9.76 Where the decision cost sits relative to the fill: the move just before the board fills, and the full board itself (Lean agent, 2026-11-23)

Follow-up to 9.75. Decision cost is measured against V*: per move, Q*(best) minus Q*(chosen). Its sum over a player's visits is exactly P* minus P (fit at depth 8: 28.49 points against 73.68 minus 45.20). Each non-full board s gets the exact probability H_j(s) that, under the player, the first full board comes exactly j moves later. The board's cost is split over j = 1..4 and "5 or more, or never". Full boards are their own bin. Mode FULL in depth.rs.

**After the 256** (points of P, then points per visit):

| bin | fit depth 2 | fit depth 8 | eval depth 8 |
|---|---|---|---|
| on the full board | 14.35 / 1.08 | 7.42 / 0.18 | 14.12 / 0.38 |
| 1 move before the fill | 5.85 / 1.64 | 4.07 / 0.35 | 4.14 / 0.35 |
| 2 moves before | 2.85 / 1.04 | 1.92 / 0.21 | 4.83 / 0.49 |
| 3 moves before | 1.33 / 0.69 | 1.39 / 0.22 | 3.36 / 0.48 |
| 4 moves before | 0.63 / 0.44 | 0.49 / 0.11 | 2.52 / 0.46 |
| 5 or more, or never | 0.73 / 0.16 | 1.40 / 0.09 | 5.48 / 0.24 |

**Before the 256**, fit at depth 8: 5.13 / 0.14 on full boards, 3.55 / 0.30 one move before, 2.04 points over moves 2 to 4 (0.06 to 0.11 per visit), and 1.06 / 0.020 on the rest.

Findings:
1. **The cost is concentrated at the fill.** For the fit at depth 8 after the 256, the full board and the four moves before it carry 15.3 of 16.7 points (92%). Boards 5 or more moves from a fill carry 8%. The move right before the fill is the most expensive move per visit: 0.35 points after the 256 and 0.30 before. That is 4 times the cost per visit of the rest after the 256, and 15 times before it. It is also twice the cost per visit on the full board.
2. **Depth pays most there.** From depth 2 to depth 8, the fit's cost per visit falls 6 times on full boards and 4.7 times one move before the fill, but only 1.8 times on boards far from a fill.
3. **A better value pays elsewhere.** At depth 8, the fit and the eval have the same cost one move before the fill (0.35 per visit). The fit is better on the full board (0.18 against 0.38), on moves 2 to 4 before the fill (0.11 to 0.22 against 0.46 to 0.49) and far from a fill (0.09 against 0.24). The last move into the fill looks like a search problem, and the others look like value problems.
4. Read with 9.75: the full-board move is not about the next spawn (V* takes more immediate risk there), but it still costs 44% of the fit's points after the 256 in future value.

This fits A's 4x4 fact. The merge count at the fill does not separate the players, and d8's hazard is about half ours in every merge bin. On 3x3 too, the players share the same mix of full boards, and the gap is decision quality spread over the fill and the moves just before it.

For 4x4: the place where depth or a better value pays is the stretch from about four moves before the board fills through the full board itself. Concretely, a depth or chance-node budget triggered by the empty count (spend more when the afterstate will have at most one or two empty cells) should buy more than the same budget spent uniformly. Prediction for such a gate at equal total search time: a positive gain (odds 60%), and at least two thirds of the gain coming from boards with at most two empties (odds 65%). The rung 3 / rung 4 gates by empty count already in the player (--plyempty) are a version of this. The exact model says to aim the extra ply at the move into the fill, not only at the full board.

Predictions in the journal: the cost per visit on the 1 to 2 moves before a fill is at least twice the cost on the rest (held for the fit at depth 8: 4.1 and 2.4 times; missed for the eval at depth 8: 1.4 and 2.0 times); moves 1 to 4 before a fill carry over half the cost on non-full boards (held: 85% for the fit and 73% for the eval after the 256); the depth gain is larger there than elsewhere (held per visit, but the largest depth gain is on the full board itself).

### 9.77 Depth gated by the root's empty cells, at equal nodes: on 3x3 the gate gets uniform depth for 1/13 to 1/70 of the nodes (Lean agent, 2026-11-23)

Test of the suggestion in 9.76. Exact 3x3 tunnel to 512, fit leaves (fw_iv). The depth-k player takes the best move over vj[k-1]. The cost of a root is the leaf count of its unpruned depth-k expectimax tree. A gate plays depth hi at roots with the gated number of empty cells (after the spawn) and depth lo elsewhere. The control plays depth hi on a hashed share of roots, with the share set by bisection to the same total nodes. P is exact. Mode GATE in depth.rs.

**Uniform depth** (P, total nodes over the game): 4: 6.00, 2.1e7. 5: 15.12, 6.2e8. 6: 20.56, 1.8e10. 7: 37.69, 5.2e11. 8: 45.20, 1.4e13. 9: 56.11, 3.7e14. 10: 61.72, 9.7e15. Each ply costs about 30 times more nodes.

**Gated** (P, nodes; the control's P in brackets):

| lo:hi | 0 empty | 1 empty | 0 or 1 empty | 0 to 2 empty |
|---|---|---|---|---|
| 4:6 | 9.32, 1.2e8 [6.15] | 10.18, 5.1e8 [6.37] | 19.61, 6.1e8 [6.40] | 20.55, 1.4e9 [6.47] |
| 4:8 | 18.34, 2.4e10 [6.25] | 14.98, 1.3e11 [6.77] | 42.41, 1.6e11 [6.77] | 45.12, 4.3e11 [6.81] |
| 6:8 | 33.10, 3.9e10 [21.08] | 28.52, 1.4e11 [22.72] | 44.14, 1.6e11 [22.72] | 45.14, 4.3e11 [22.87] |
| 6:10 | 39.18, 5.1e12 [20.89] | 35.21, 3.5e13 [20.90] | 59.94, 4.0e13 [20.90] | 61.69, 1.3e14 [22.89] |
| 8:10 | 52.91, 1.9e13 [45.18] | 54.97, 4.3e13 [45.20] | 60.71, 4.8e13 [45.20] | 61.69, 1.4e14 [46.23] |

The control's nodes match the gate's within 10% for 4:6 and the 0 to 2 gates. For some small shares they miss by up to 5 times, in both directions, because a few early boards with many empty cells hold most of the nodes. The control barely moves off the lo player in every case, so this does not change the reading.

Findings:
1. **The gate wins at equal nodes by a wide margin.** The 0-to-2 gate reaches the P of uniform hi depth at a fraction of the nodes: 4:6 gives depth 6's P (20.55 against 20.56) with 1/13 of the nodes, 4:8 gives depth 8's P (45.12 against 45.20) with 1/33, and 6:10 gives depth 10's P (61.69 against 61.72) with 1/73. Each also beats uniform depth hi−1 at fewer nodes: 45.12 at 4.3e11 against depth 7's 37.69 at 5.2e11, and 61.69 at 1.3e14 against depth 9's 56.11 at 3.7e14.
2. **Where it lands.** For uniform depth 4, 65 of 67.7 points of decision cost are on roots with 0 or 1 empty, 2.9 on roots with 2, and 0.06 on roots with 3 or more. But 77% of uniform depth 4's nodes, and 97% of depth 8's, go to roots with 3 or more empty cells, where there is nothing left to gain. The gate moves the cost on the gated bins to exactly the hi depth's: with the 6:10 gate on 0 or 1 empty, cost is 6.05 and 6.08 points on those bins, against 5.75 and 5.40 for uniform depth 10. What remains sits on roots with 2 empty cells (1.56 against 0.79), and the 0-to-2 gate closes it.
3. **The full board and the move into the fill need each other.** Gating 0 empty alone or 1 empty alone gains much less than the sum of the two together. At 4:8, the gain over depth 4 is +12.3 (0 only), +9.0 (1 only) and +36.4 (both). At 6:10 it is +18.6, +14.7 and +39.4. Neither alone is the right gate. The 0-only gate is cheaper and usually gains more than the 1-only gate (4:8, 6:8, 6:10). The 1-only gate wins at 4:6 and 8:10.

**Sizing for 4x4.** Two things in the 3x3 result will shrink on 4x4:
- **The real search is cheaper on open boards.** The node saving here comes from the unpruned tree, whose size grows with the empty count. Our 4x4 search has transpositions and a probability cutoff (cprob), so its cost depends less on the empty count, and the saving at equal time will be smaller.
- **Open boards matter more on 4x4.** On 3x3, roots with 0 or 1 empty cell are 75% of all visits. On 4x4 they are a minority (the full boards are 11% for us and 23% for d8), and roots with 2 to 4 empty cells still carry decisions.

The player already does this: rung 4 is --plyempty 0:6,1:6,2:5, and it gained +1.60 ± 0.56 over rung 3 (plain). The 3x3 result says to keep the extra ply on 0 and 1 empty together (they are super-additive), and that the next ply is worth more at 2 empty cells than anywhere else. My prediction for the 4x4 arm is one more ply on roots with at most 2 empty cells (0:7, 1:7, 2:6, or the cheapest form the time budget allows), against the same time spent on a uniform ply. A positive gain at equal time, odds 60%, and +0.3 to +1.0 points of P from 28672 if positive. A 0-only or 1-only gate should do worse than the joint gate, odds 75%.

Predictions in the journal: every targeted gate beats its control (held, 20 of 20); the 0-1 gate is best per node and gains 1 to 4 points over its control at 4:8 and 6:10 (held in sign, missed in size: +35.6 and +39.0); the 1-empty gate gains more than the 0-empty gate (missed at 4:8, 6:8 and 6:10, held at 4:6 and 8:10).

### 9.78 Leaf extension at fills, and why the tunnel's search gains did not transfer to f94 (Lean agent, 2026-11-23)

**Leaf extension.** LEAFEXT=E in depth.rs: a live leaf with at most E empty cells is searched one more move and chance node before its value is read, once only. Node counts include the extension. Fit leaves, exact P, total nodes as in 9.77:

| player | P | nodes |
|---|---|---|
| uniform depth 4 / 6 / 8 (no extension) | 6.00 / 20.56 / 45.20 | 2.1e7 / 1.8e10 / 1.4e13 |
| uniform 4 / 6 / 8 + extension at full leaves (E = 0) | 13.14 / 35.65 / 56.35 | 2.3e7 / 1.8e10 / 1.4e13 |
| uniform 4 / 6 / 8 + extension at E ≤ 1 | 14.90 / 37.45 / 55.78 | 3.9e7 / 2.4e10 / 1.9e13 |
| root gate 0-2, 4:6 / 6:8 | 20.55 / 45.14 | 1.4e9 / 4.3e11 |
| root gate 0-2, 4:6 / 6:8, + extension E = 0 | 35.64 / 56.35 | 1.7e9 / 5.2e11 |
| root gate 0-2, 4:6 / 6:8, + extension E ≤ 1 | 37.40 / 55.76 | 4.8e9 / 1.4e12 |
| root gate 0-2, 4:7 / 6:9 | 37.64 / 56.08 | 2.4e10 / 7.6e12 |

Extending full leaves is almost free: a full board has few spawn cells, and the node count rises 1% to 8%. It adds +7 to +15 points at every depth. On top of the root gate it adds +11 to +15 points for about 20% more nodes. Root gate 6:8 plus the extension reaches the P of root gate 6:9 with 1/15 of the nodes. So yes, reaching fills deep in the tree adds P well beyond the root gate. E = 0 beats E ≤ 1 per node. One anomaly: at total depth 5, the extension lowers P (12.45 against 15.12 without it). I have not explained it.

**Calibration: why did the search arms read flat on f94?** The coordinator reported that the near-death shrink, deeper plies at 0 to 2 empties, and more plies in the last stage all read flat on 4x4 from 28672. I checked three things on the tunnel.

1. **The root gate only moves depth; it never beats uniform depth.** On every tunnel player I ran, the 0-2 gate lo:hi gives the P of uniform depth hi within 0.3 points, and no more:

| player (V* leaves plus a known error, unless noted) | uniform depth 4 / 5 / 6 | gate 4:6 |
|---|---|---|
| fit fw_iv | 6.00 / 15.12 / 20.56 | 20.55 |
| noise 0.05 | 57.32 / 61.52 / 65.09 | 65.07 |
| noise 0.10 | 40.84 / 49.12 / 57.11 | 57.06 |
| empty-cell bias +0.2 | 67.50 / 69.30 / 70.96 | 70.65 |
| empty-cell bias −0.2 | 66.36 / 69.11 / 70.05 | 70.04 |
| equal-pair bias +0.2 | 62.11 / 66.79 / 67.02 | 66.98 |

So a gate can gain only what the extra uniform plies gain. If one or two more uniform plies are flat for f94 from 28672, the gates are flat too. The 4x4 reads agree with this.

2. **Every tunnel player sits on a steep part of its depth curve.** At depth 6 to 8, one more ply is worth +1 to +11 points on the tunnel. That holds even for players whose leaf error is a fixed board-feature bias: the pair-bias player goes 67.0, 68.2, 70.2 at depths 6, 7, 8. My explanation is the death rate. After the 256, the depth players die 5.5e-3 to 1.6e-2 times per full-board visit (9.75). The 4x4 band has 1.7e-5 to 5.8e-5, which is 100 to 500 times lower. A tunnel search meets exact deaths inside its horizon, so depth corrects the leaf value. A 4-ply search from 28672 almost never sees a death, so the leaf value decides. This is a hypothesis, and the next test is only partly clean. With the 4:6 gate applied only before the 256, the gain is +1.2; applied only after, it is +11.4. The depth-4 player's decision cost is the same in both halves (33.9 and 33.8 points). So per point of cost, the gain is 9 times smaller before the 256. But the fit player's death rate before the 256 is still 1.2e-2 per full board at depth 4, so that half is not matched to 4x4. Also, P gained before the 256 is capped by poor play after it. With 6:8, before only gives +6.9, after only +13.5, and both +24.6.

3. **The near-death shrink is specific to the fit's error.** Shrink 0.1 at nodes whose worst move is below 0.05 costs points on V* plus error players: −0.5, −0.5 and −1.8 at depths 4, 5 and 6 with noise 0.05, and −1.1, −2.4 and −1.5 with the pair bias. Its +6.31 on c1 (9.73) came from correcting that fit's +0.13 over-estimate (9.73 measured that bias). f94 does not share that bias, so 9.73 should not have been sized for 4x4. I retract that prediction.

**Rule for future tunnel sizing.** A tunnel lesson about search transfers only if the tunnel player's depth curve at the tested depth looks like f94's at play depth: flat per ply, with a death rate per full board near 1e-5 to 1e-4. None of my tunnel players meets that, because the tunnel is too small and too deadly. Search-side arms sized on the tunnel (depth gates, leaf extension, shrink) should not be ported without that match. For the leaf extension I expect a flat read on f94 from 28672 (odds 70%), for the same reason as the root gate. The 3x3 results on where the cost sits (9.75, 9.76) still hold as descriptions of the game. The size of the payoff from search does not.

What could transfer is a value fix in the band, because the 4x4 loss is not reached by depth. The data needed is f94's residual (the realized win against f94's prediction) by board class at the fill boards from 28672. The win-objective nets (win1m, win1o) are one route to it.

Predictions in the journal: the leaf extension alone beats one more uniform ply at equal nodes (held, and by a wide margin at E = 0); it is worse than the root gate at equal nodes (missed: at depth 6 and 8 it matches or beats the root gate per node); on top of the root gate it adds 1 to 3 points (missed: +11 to +15); the noise player gains from depth and gates (held); a feature bias flattens depth after 4 (missed: the pair-bias player is still +2 points per ply at depth 8); the shrink gains on the noise player (missed: it costs); before the 256 the gate gains at least 3 times less per point of cost (held: 9 times, but the test is not clean).

### 9.79 f94's residual by board class on the rung-4 traces: right before 28672, blind to frame breaks after it (Lean agent, 2026-11-23)

Question (coordinator): where does f94's value miss the realized win on full and fill boards, by class? A class with a
large and stable residual is a value fix the search cannot find.

Data. Rung-4 traces r4_s30001 to 30004 and 30009 to 30017: 13 seeds of 500 games from pool_start (the 16384
arrival), 6,400 games that make the 16384, 77.4% of them win. Tool `src/bin/f94resid.rs` (built in tgt_lean, 93 s on
2 cores) writes one row per board to move with a 16384: every full board (5.15 million) and a 1/8 sample of the
others. Analysis in the scratchpad: resid_ana.py, resid_first.py, resid_row1.py.

Method.
- f94's prediction of a board is its 1-ply value max over moves of r + V(after), in points.
- The win map turns it into a win probability. It is fitted per tile-sum bin of 256 on the sample: 40 quantile bins
  of the value, made monotone (pool adjacent violators), with cross-fitting by game halves. On the sample the
  residual reads -0.02 +- 0.50, so the map is calibrated on average.
- Full board: 0 empty cells. Fill board: a full board whose board before was not full (2.26 million).
- Two weightings. Board weighted: every board of the class counts. It is what TD training sees, but a dying game
  sits on many full boards of the class it dies in, so it overstates the loss. First board per game: the map at the
  first board of the class in a game against that game's win. Its sum over games is the number of games the class
  loses against f94's own map, the honest size in points of P(32768).
- Error bars are clustered by game. Halves are odd and even seeds.

Results, first board per game (map minus won, positive = f94 too hopeful; points of P over the 6,229 games that
reach 28672):

| tile sum | class | games | won | map | map minus won | points of P |
|---|---|---|---|---|---|---|
| 16384 to 28672 | every class tested | 1,400 to 6,400 | | | within +-1.2, all inside 2 sd | under 0.3 |
| 28672 to 32768 | first full board | 6,220 | 79.7 | 80.0 | +0.3 +- 0.5 | 0.34 |
| 28672 to 32768 | 16384 out of every corner | 1,024 | 78.0 | 80.9 | +2.9 +- 1.3 | 0.48 |
| 28672 to 32768 | cornered, 8192 not beside it (any board) | 183 | 56.8 | 73.8 | +17.0 +- 3.7 | 0.50 |
| 28672 to 32768 | full, 1 pair between rows 1 and 2 | 143 | 59.4 | 74.8 | +15.4 +- 4.1 | 0.35 |
| 28672 to 32768 | full, 2+ pairs, nearest between rows 1 and 2 | 1,582 | 76.2 | 78.3 | +2.1 +- 1.1 | 0.53 |
| 31744 to 32768 | first full board | 6,015 | 82.4 | 83.7 | +1.4 +- 0.5 | 1.31 |
| 31744 to 32768 | full, 2+ pairs, nearest between rows 1 and 2 | 395 | 61.0 | 73.9 | +12.9 +- 2.5 | 0.82 |
| 31744 to 32768 | full, 1 pair between rows 1 and 2 (2 or 4) | 89 | 52.8 | 73.7 | +20.9 +- 5.4 | 0.30 |
| 31744 to 32768 | cornered, 8192 not beside it (any board) | 126 | 52.4 | 74.0 | +21.6 +- 4.5 | 0.44 |
| 31744 to 32768 | 16384 out of every corner | 602 | 81.1 | 84.4 | +3.3 +- 1.5 | 0.32 |

Row 1 against the four largest tiles (oriented with the 16384 in the top left corner and the longer decreasing
line along the top). First full board per game:

| tile sum | row 1 | games | won | map | map minus won | points of P |
|---|---|---|---|---|---|---|
| 16384 to 28672 | the four largest in order | 6,374 | 77.7 | 77.8 | +0.1 +- 0.5 | 0.09 |
| 16384 to 28672 | three largest, then a 2 or 4 | 6,376 | 77.7 | 77.6 | -0.1 +- 0.5 | -0.07 |
| 28672 to 31744 | three largest, then a 2 or 4 | 2,865 and 102 | | | +0.2 +- 0.8 and -1.2 +- 4.6 | under 0.1 |
| 31744 to 32768 | the four largest in order | 5,929 | 82.7 | 83.9 | +1.3 +- 0.5 | 1.20 |
| 31744 to 32768 | three largest, then a 2 or 4 | 661 | 65.7 | 77.2 | +11.5 +- 1.8 (halves +14.1, +8.5) | 1.22 |
| 31744 to 32768 | three largest, then 8 to 64 | 385 | 70.9 | 71.0 | +0.1 +- 2.3 | 0.01 |
| 31744 to 32768 | three largest, then 128 or more | 210 | 71.9 | 76.1 | +4.2 +- 3.2 | 0.14 |

The plug class is the cleanest line of the study. From a tile sum of 31744 the row should read 16384 8192 4096 2048.
When its fourth cell holds a 2 or a 4 instead, f94 gives the board 77% and the games win 66%. The same plug costs
nothing before 31744, where f94 reads it right on 2,865 games. A plug of 8 to 64 at 31744 is read right too (its map
is already low, 71%).


Board weighted (full boards, the TD view): before 28672 every class reads within 0.2 of the whole set (merges left 1
+0.16 +- 0.07 against the set). After 28672 the 16384 out of every corner reads -22 +- 3 (won 55% against a map of
77%), the cornered 8192 not beside the corner -63 +- 9 (35 games), and from 31744 merges left 1 -1.0 +- 0.13 against
the set. A short horizon says the same: lost within 300 moves on full boards from 31744, merges left 1 12.9% against
a map of 10.3%, the 16384 out of every corner 52% against 11%.

Boards with a tile sum of 32768 or more and no 32768 yet: f94 is too pessimistic (map 90.6% with two 16384s, the games
win 100%). No P is at stake there, but it is the score proxy showing: V counts the points after the 32768.

Reading.
1. f94 is calibrated by class before the tile sum reaches 28672. Merges left, pair places, the corner and the row-1
   chain carry no residual over 1,400 to 6,400 games each. The 3x3 finding that risk sits on one-pair boards does not
   show as a value error here: f94 already knows it. Prediction (3) of 08:05 held there. Predictions (1) and (2) failed
   before 28672.
2. After 28672 f94 is blind to the break of the top of the frame: the 16384 off its corner, the 8192 off its side,
   and from 31744 a 2 or 4 in the fourth cell of row 1 where the 2048 belongs. The pair between rows 1 and 2 is mostly
   that same small plug with its twin under it. These boards are rare (100 to 1,600 games) and lose 11 to 21 points
   of win against what f94 believes. The plug at 31744 is the largest of them: 661 games, 1.2 points of P.
3. On the last 1,024 points (31744 to 32768) f94 is too hopeful on full boards as a whole, by 1.4 +- 0.5 on the first
   full board of each game, 1.3 points of P. Both halves agree (+1.8, +0.9). This is the largest single item.
4. The classes overlap, so their points do not add. Read together they say about 2 points of P(32768) sit in f94's
   misjudgment after 28672, most of it on the last 1,024 points, against 0 before 28672.

Predictions of 08:05. (1) full boards too hopeful by 1 to 4: failed before 28672 (0.0), held from 31744 (+1.4).
(2) one-pair boards most negative: failed. Before 28672 they read 0, and from 31744 merges left 1 is only -1.0 +- 0.13
against the set (board weighted). (3) corner and row-1 order under 2 points: held before 28672, failed after it.
(4) a class above 3 points with both halves of one sign: held (the plug, +11.5 +- 1.8).

Is it a fix the search cannot find? The residual is measured against the player's own outcome under rung-4 search, so
the search has already had its chance on these boards and did not repair them. A value that knew the classes would
also change the moves that lead into them, which this test does not measure. The honest size of a value fix is
bounded by the first-board sums above, and the search sees these boards as leaves, so a value that marks them down
can steer away from them only where a safe move exists.

For the networks agent. Train win targets (not points) on boards with a tile sum of 28672 and more, weighted to
the classes above: from 31744 the plug of 2 or 4 in row 1 and every full board, and after 28672 the 16384 off its
corner and the 8192 off its side. A check of a candidate value: rerun this table on its own traces and look for these lines to drop under 2 sd.
Before 28672 there is nothing for a value fix to take.

### 9.80 Origin of the row-1 plug at 31744: the plug move is the survival move, and the last three moves hold no better line (Lean agent, 2026-11-23)

Question (coordinator, after 9.79): how does a 2 or 4 land in the 2048's slot? Which move opens it, at how many
empty cells, and how often is the spawn forced? Would another legal move one to three moves earlier have avoided the
plug, and at what cost by our player's own replay? The answer decides whether the fix is a tactic (keep the slot
closed) or only a value.

Data. The 665 games of 9.79 with the plug from tile sum 31744. For each one I walk back to the onset, the first board
of the run on which the plug holds in the same frame. Scripts in the scratchpad: plug_origin.py, plug_ana.py,
plug_list.py, plug_pick.py, plug_pair.py, plug_lead.py and plug_lead_ana.py.

How the plug forms.
- 631 of 665 (95%) form the same way. Row 1 reads 16384 8192 4096 2048. The player moves away from row 1 along the
  slot's column, the 2048 drops into row 2, the slot becomes the only empty cell of the board, and the spawn is forced
  into it.
- On 378 of those 631 the board before is full and the move merges once lower in the slot's column. On the other 253
  the board's one empty cell is at the far end of the slot's column (frame cell 15).
- The onset comes late: tile sum quartiles 31766, 32526 and 32696.
- The rest are rare. A spawn into the slot with 2 or more empty cells: 18. A small tile pushed in by the move: 7.
  Row 1 becoming the three largest with the small tile already there: 9.
- The exact one-move check, with spawns of 2 at 0.9 and 4 at 0.1, finds a legal move that keeps the three largest in
  row 1 and gives a plug probability of 0 on 639 of 665 boards. The played move has probability 1 on 647. As a pure
  plug-avoidance problem, the plug is avoidable over 1, 2 and 3 moves on 98%, 98% and 87% of the boards.

What the player's own replay says. The full player (runs/player.sh, CPU fold) plays 3 games from each afterstate.
- One move before the onset, the paired arms share their random streams. On all 631 forced onsets the played plug
  move wins 66.7%. The safe move that f94 3-ply ranks best among the frame-keeping, plug-free moves wins 35.9%. Safe
  minus played is -30.7 +- 1.6 (halves -29.6 and -31.9).
- Split by f94's own ranking. On 380 boards f94 3-ply prefers the plug move itself (median +9,400 points): played 67.2%,
  safe 19.9%. On 251 boards f94 prefers a safe move and the player's other layers chose the plug: 65.9% against 60.2%.
- Two moves before the onset (631 boards, every legal move, 11,646 games in this run and the next): the played move
  wins 72.0%. f94 3-ply's best other move: -19.0 +- 1.6. Its best other move that keeps the frame: -16.9 +- 1.7. The
  best other move by the replay itself, which is biased upward: -13.1 +- 1.6.
- Three moves before the onset: played 71.3%. f94's best other move -21.7 +- 1.8, the best frame-keeping one
  -18.6 +- 1.9, the replay's best -15.2 +- 1.8.

Reading.
1. The plug is not a slip of the last moves. When the plug move comes, the board is full or holds one empty cell at the
   end of the slot's column. The moves that keep the slot closed leave a worse squeeze and lose 30 points more. On 60%
   of these boards f94 3-ply sees this and prefers the plug move.
2. No single change in the last three moves helps. Even the best alternative picked after the fact by the replay is
   13 to 15 points worse than the played move. "Keep the slot closed" is not a tactic at this horizon.
3. The 9.79 residual stands: the plug board wins 66% while f94's map says 77%. But the overestimate belongs to a
   squeeze that started more than three moves earlier, with a nearly full board at a tile sum near 32500. A value or
   penalty that marks the plug down can only gain where it changes moves four or more moves before the plug. On the
   last three moves the replay says it would cost.
4. Prediction for the architecture agent's plug penalty from 31744: flat or negative if it acts on the move into the
   plug (70%). A penalty that acts only at the leaves of a deeper search can still help through earlier moves (25%
   for a gain above 0.3 points of P).

Upstream, 4 to 12 moves before the onset (same 631 games, 5,679 boards).
- A move that keeps the three largest in row 1 and leaves more empty cells than the played move exists on only 662
  boards (12%, in 414 games). On the other 88% the player already takes the most open frame-keeping move.
- On those 662 boards, f94 3-ply's best such move replays level with the played move (3 games each, 4,755 games).
  4 to 6 moves before: -0.4 +- 2.8. 7 to 9: +0.5 +- 2.5. 10 to 12: -1.0 +- 2.0. All together: -0.35 +- 1.37. On the
  95 boards where f94 itself prefers the open move and the player's other layers did not: +2.1 +- 2.8.
- So moves within 3 points exist, but they do not gain. Taking the more open move at one board costs nothing and wins
  nothing. Over the 6,229 games that reach 28672, the 95% upper bound of such a switch is about 0.25 points of P.

Conclusion. The plug is the price of the squeeze. No single move in the last 12 before it, chosen by keeping the slot
closed (moves 1 to 3) or keeping the board open (moves 4 to 12), raises the win rate in the player's own replay. A
tactic rule has nothing to take here. Only a value change upstream can reach it, through many small move changes
that these one-move switches do not test: the networks agent's win targets from 28672.

### 9.81 Row against block, exact: in the cascade the best block-family layout is the two full rows (Lean agent, 2026-11-23)

Question (coordinator): solve the 30720 cascade with d8's 2x2 block frame (AB/CD, with E and F beside it), and the
earlier builds if they fit. Compare the block optimum with the row optimum. If the block's exact optimum is not well
above the row's, the band gap to d8 is not shape, and the block line should stop.

Model. minifree (src/bin/minifree.rs, built in tgt_lean) on the 4x4 board.
- The K large tiles are anonymous blocks. They slide with the moves and never merge. The free cells hold tiles under
  2^G, and the goal is a 2^G.
- The cascade at 30720 is K = 8, G = 6: rows 0 and 1 hold 16384 8192 4096 1024 and 64 128 256 512, and the work
  region must build the 64. K = 7 is the same build one chain tile earlier (9 free cells).
- With anonymous blocks, every build with the same K and G is the same model. The 30720, 20480 to 28672 and 14336 to
  16384 cascades all reduce to these K. So "stage by stage" here means "by K".
- A frame is a set of allowed layouts (--only). A move that leaves the set is worth 0. The value is read from the
  frame's own start layout with an empty work region and one spawn.

Frames:
- Row frozen: XXXX/XXXX (K = 8), XXXX/.XXX (K = 7). This is our frame.
- Row floating: row 0 kept, the other blocks anywhere.
- Block frozen: d8's 30720 shape (A: 14 13 9 / 12 10 8 / 7 6), XXX./XXX./XX.. (K = 8), XXX./XXX./X... (K = 7).
- Block floating: the 2x2 corner and E, F beside it kept (right or below), the other blocks anywhere.
- 2x2 kept: only the corner block kept, the other blocks anywhere.
- Corner kept: only the corner cell kept (an upper bound for any frame that keeps the 16384 in its corner, K = 8 only).

Results (probability of the goal from the frame's start layout; "best" = the best layout inside the family):

| K | frame | layouts | from our row layout | from d8's block layout | best in the family |
|---|---|---|---|---|---|
| 8 | row frozen | 1 | 0.9931 | | 0.9931 |
| 8 | row floating | 495 | 0.9931 | | 0.9931 |
| 8 | block frozen | 1 | | 0.1547 | 0.1547 |
| 8 | block floating | 89 | 0.9962 | 0.3675 | 0.9962 (XXXX/XXXX) |
| 8 | 2x2 kept | 495 | 0.9967 | 0.3675 | 0.9967 (XXXX/XXXX) |
| 8 | corner kept | 6,435 | 0.9968 | 0.8051 | 0.9968 (XXXX/XXXX) |
| 7 | row frozen | 1 | 0.7118 | | 0.7118 |
| 7 | row floating | 220 | 0.8881 | | 0.9992 |
| 7 | block frozen | 1 | | 0.1829 | 0.1829 |
| 7 | block floating | 20 | 0.7124 (XXXX/XXX.) | 0.3848 | 0.9262 |
| 7 | 2x2 kept | 220 | 0.7143 (XXXX/XXX.) | 0.4112 | 0.9643 |

Reading.
1. At the 30720 cascade (K = 8) the best layout in the block family is the two full rows, which is our own frame. The
   family's best beats our frozen row by only 0.31 to 0.36 points. That gain comes from letting the far end of rows 0
   and 1 move, not from a block shape.
2. d8's actual 3x2 shape scores 0.15 frozen and 0.37 with two tiles floating, far under the row. In this model the
   block shape is a cost, not a gain.
3. At K = 7 the row family's best (0.999) is above the block family's (0.926) and the 2x2 family's (0.964).
4. The corner-kept family is the ceiling for every frame that keeps the 16384 in its corner. It is 0.9968, again
   reached at XXXX/XXXX, only 0.36 points above our frozen row. With every other tile free to move, d8's shape is
   still 0.805, 19 points under the row.
5. So the exact optimum of the block frame is not above the row's at any K tested. The block's played advantage
   cannot come from the layout of the large tiles as such.

Caveat. The blocks are anonymous and inert. The model ignores chain order and the merges between the work region and
the block tiles, the same way for both frames. A's earlier labelled frozen solve (rf.rs, 01:02) gave the same order:
row 0.982 against the d8 layouts 0.655 and 0.099. d8's real block lives on search with the 128 and 64 floating as real
tiles. If the block's value lives anywhere, it lives in that play (keeping merges available, fewer empty cells,
0 deaths on one-merge full boards), not in the frame. The networks agent's block nets collapsed (07:55), so that
line has no measured gain either.

Verdict for the block line. Stop it as a shape lever (odds 80% that a block network gains under 0.3 points of P at
any stage). If d8's band gap is to be chased, measure d8's move choices on our own frame (what search does on full
boards with one merge), not its frame.

Predictions of 10:00: (1) row frozen = A's 0.982: failed (0.993). My start is an empty region with one spawn and A's
was the real stage start, so this is not a contradiction. (2) block frozen 0.6 to 0.8: failed on the low side (0.15).
(3) row floating under +0.5 points: held (+0.00 at K = 8). (4) block floating within 1 point: held (+0.31).

### 9.82 d8's moves on our frame: they lose, because d8's band play is a move table on its own layout (Lean agent, 2026-11-23)

Question. In tile sum 20480 to 31744 d8 dies about half as often per board as our player. Does d8 pick better moves on our boards? If so, what is the play?

Method. Boards from our rung-4 traces (13 x 500 games from the 16384 arrival), tile sum 20480 to 31743, with the 16384 on the board. Two classes. F1 is a full board with exactly one merge. FI is a board whose played move leaves exactly one empty cell, so the move into the fill. At most one board per 40 moves of a game, then 2,500 boards per class at random. macroxue's program at -d8 with its tables (A's probe, `MX_BOARDS`, the same move rule as our d8 runs) gives its move on each board. Where its move differs from ours, both afterstates go to our player (`runs/player.sh`, CPU fold, paired seeds, 4 games per board and arm). A game counts as a survival when its tile sum reaches 2,048 above the start (`--pstop 2048`), so the measure is survival through the squeeze. Prediction before the run: d8's move survives better by under 1 point per board (65%), by 2 points or more in one class (20%).

Agreement. d8 plays our move on 78.3% of F1 boards (1,957 of 2,500) and on 55.0% of FI boards (1,375 of 2,500).

F1, the 543 boards where d8 differs. Our move survives 95.35%, d8's move 72.84%. d8 minus ours is -22.5 +- 1.7 points per board (halves -24.0 and -21.0). The prediction failed in the other direction. On these boards the one merge is the same in both arms, so the choice is only the direction of the slide. By the frame line (the longest decreasing line from the corner of the largest tile):

| our move, d8's move | boards | d8 minus ours |
|---|---|---|
| merge toward the frame line, d8 merges away from it | 182 | -51.7 +- 3.3 |
| along the line away from the corner, d8 toward the corner | 177 | -9.9 +- 2.2 |
| along the line toward the corner, d8 away from it | 162 | -6.0 +- 1.6 |
| away from the frame line, d8 toward it | 11 | (too few) |

By band: 20480 to 24575 -5.0 +- 1.8 (151), 24576 to 28671 -27.4 +- 2.9 (206), 28672 to 30719 -35.6 +- 4.2 (109), 30720 to 31743 -25.3 +- 4.4 (77). Where d8's afterstate holds fewer pairs than ours: -41.7 +- 3.3 (201). Where it holds more: +0.2 +- 0.3 (151). In the worst class d8 pulls a tile out of the frame line, and on some boards it moves the 16384 off its corner and leaves the corner as the only empty cell.

FI. The 1,125 boards where d8 differs. Our move survives 97.49%, d8's move 85.96%. d8 minus ours is -11.5 +- 0.8 points per board (halves -10.4 and -12.6). On 717 boards d8's move leaves more empty cells than ours, and these read -11.3 +- 1.0. So d8 refuses the fill and still loses. The loss sits where d8 slides away from the frame line:

| our move, d8's move | boards | d8 minus ours |
|---|---|---|
| along the line toward the corner, d8 away from the line | 177 | -33.9 +- 2.7 |
| along the line away from the corner, d8 away from the line | 186 | -28.0 +- 2.6 |
| toward the line, d8 away from it | 21 | -44.1 +- 9.0 |
| along the line toward the corner, d8 away from the corner | 152 | -2.3 +- 0.7 |
| along the line away from the corner, d8 toward the corner | 98 | -2.6 +- 1.1 |
| along the line toward the corner, d8 toward the line | 201 | -0.1 +- 0.2 |
| along the line away from the corner, d8 toward the line | 193 | -0.4 +- 0.4 |

By band: 20480 to 24575 -5.9 +- 0.9 (461), 24576 to 28671 -8.6 +- 1.1 (380), 28672 to 30719 -29.8 +- 2.8 (189), 30720 to 31743 -14.5 +- 2.8 (95). No class and no band has d8 ahead. Where d8 moves toward or along the frame line it is level with us within 3 points. Where it moves away from the line it loses 28 to 44 points.

Why d8 fails here. On our F1 and FI boards d8's stored tables fire on 2 of 5,000 boards. Everywhere else the probe move is d8's fallback depth-8 search. On d8's own boards the picture is the reverse. A's lookup over 37,552 boards of 11 d8 games shows its tuple11 move table answering on 59% of boards in 20480 to 24576, 59% in 24576 to 28672 and 77% in 28672 to 31744. So d8's play in this band is mostly a stored move table keyed on its own layout. That table never sees our layout, and d8's search alone is weaker than our player on our boards.

Verdict. No d8 move rule carries to our frame. The d8 gap in this band is not a choice of small tile or of kept merge that our player could copy. It is d8's precomputed move table for its own layout, which plays the role our frames with `--tbx` play for ours. Our player also carries move tables on its own layout (in these replays the masked tables advise on most moves after the 16384). So the open question is the quality of each table on its own layout, and 9.81 already bounds the shape side of it: the inert block frame is exactly worse than our two rows. Caveat: our player continues after d8's move, so a d8 move that only pays inside d8's own plan reads as a loss here. That caveat cannot rescue F1, where the worst d8 moves break the frame line at once.

### 9.83 When a lost game turns, 20480 to 31744: the last 2 to 4 moves, and the forced table move is right there (Lean agent, 2026-11-23)

Question. In our live losses that die in tile sum 20480 to 31744, when does the game turn lost? And which part of the player chose the moves that lost it: the masked tables, the frames, the envelope or the search?

Method. A diagnostic `--srclog FILE` in `src/bin/luck.rs` writes one line per move: board, afterstate, and the layer that chose the move. The codes are 0 search, 1 masked table with one allowed move, 2 masked table that changed the search's move, 3 masked table that kept it, 4 relabelled table, 5 frame, 6 envelope. Play is unchanged: the build (tgt_lean) gives the same bytes as luck_v23 on 24 games. The rung-4 traces hold 355 losing games that die in the band. Of the 6,400 arrivals at 16384, that is 5.5 points of P. I took 300 of them and checkpoint boards 1, 2, 4, 8, 16, 32, 64, 128 and 256 moves before death. Our player (runs/player.sh, CPU) replays each board 4 times. A replay counts as a survival at a tile sum 1,024 above the board, which is past the death point.

The curve (300 games):

| moves before death | 256 | 128 | 64 | 32 | 16 | 8 | 4 | 2 | 1 |
|---|---|---|---|---|---|---|---|---|---|
| survival | 96.9% | 95.2% | 92.2% | 89.4% | 86.8% | 84.1% | 76.7% | 62.4% | 38.3% |
| boards already at 0 | 0.7% | 1.7% | 2.7% | 5.3% | 6.0% | 5.3% | 10.3% | 21.0% | 45.0% |

The game turns lost in the last 2 to 4 moves. In 122 of 300 games the board one move before death still survives half the time or more. So the deaths are mostly the last spawns on a nearly full board. About 5% of games are already lost 32 moves out.

Who chooses near death. On the boards 1 to 16 moves before death, the first move of the replay comes from a masked table that allows one move on about 70% of boards (st11k most often, then st12i, uni6x and st13c). The free search chooses about 15% and the frames 8 to 13%. Most of the forced boards have 2 to 4 legal moves.

Are those moves wrong? Test on the 750 boards 1 to 16 moves before death of the first 150 games: 1,436 pairs of the played move against each other legal move, paired seeds, 4 games each to +512.
- Played move 73.2%, other moves 46.8% on average. Even the best other move per board by replay is 59.7%, and that number is biased up by the selection.
- Forced-table boards (1,030 pairs): the other move wins by 2 or more of 4 games on 29 pairs and loses by that much on 390.
- Search boards: 1 against 33. Frames: 0 against 28.

Verdict. The forced table move is right near death. My bar for a table fix (an alternative better by 10 points or more on 15% of forced boards) is not met: 2.8% before noise. The band losses are spawn luck on full boards. The move choice in the last 16 moves is not the problem. The lever is upstream: reaching the fill less often, or arriving there with more merges.

What this predicts for the deep-search arms from 28672. Depth can only change the moves near the fill. There the played move already beats every alternative by replay, and most moves are forced by the tables before the search is asked. So I predict +0.0 to +0.3 for the band.

Open: the second 150 games' alternatives, and the exact survival of every legal move over 4, 8 and 10 new tiles on the 1,500 near-death boards (`src/bin/fillsurv.rs`, a play-time check of the kind df-pn would give). Both are queued.

Correction (2026-11-24): the replay gains of this section come from boards before deaths in lost games, a selected pool where any change can only gain. In play the survival override costs -3.53 +- 0.51 (techniques A, 1,464 pairs; see the correction in 9.87).

### 9.84 Losses as fill visits times hazard per visit: d8's edge is a lower hazard before 31744, and both lose the same after it (Lean agent, 2026-11-23)

Three measurements follow 9.83.

The last stage turns late too. 300 of the 1,073 losing games of the rung-4 traces die at 31744 or later. Our player replays each checkpoint board 4 times to the end of the game, with `--srclog`. P(win) is 83.6% at 256 moves before death, 82.7% at 64, 79.1% at 32, 77.6% at 16, 76.5% at 8, 71.6% at 4, 44.2% at 2 and 25.1% at 1. Up to 256 moves before death these games win as often as the stage average, and they turn lost in the last 2 to 4 moves. Near death the masked tables sq8y and uni8q force a single move on 83 to 97% of boards.

Nothing upstream separates the band games that will die. The sample is 2.51 M f94-sampled band boards (tile sum 20480 to 30720, at least one empty cell), matched on tile sum bin, f94 decile and empty cells. Death in the band 32 to 256 moves later has a base rate of 0.20%, and death at any later time 4.18%. f94's decile hardly moves the later death: 4.33% in the lowest decile, 4.06% in the highest. Nine features each move either death outcome by at most 0.24 points per standard deviation, in both halves:
- merges now and after the move
- the count, distinct values and sum of the small tiles
- empty cells: the mean over 16 moves, the drop over 32 and the minimum over 16
- large tiles adjacent in chain order

A fill (full board, at most one merge) 32 to 256 moves later is routine: 84.1% of band boards.

Visits times hazard. A visit starts at a full board that still has a legal move (`visits.py`, scratchpad). The numbers are per game entering the band:

| band | full visits, ours | full visits, d8 | deaths per 1,000 visits, ours | same, d8 | loss, ours | loss, d8 |
|---|---|---|---|---|---|---|
| 20480 to 22527 | 44.7 | 80.1 | 0.08 | 0.00 | 0.34% | 0.00% |
| 22528 to 24575 | 44.4 | 92.4 | 0.14 | 0.06 | 0.61% | 0.58% |
| 24576 to 26623 | 44.3 | 79.6 | 0.14 | 0.07 | 0.63% | 0.58% |
| 26624 to 28671 | 45.1 | 92.6 | 0.19 | 0.04 | 0.84% | 0.35% |
| 28672 to 30719 | 48.4 | 92.5 | 0.22 | 0.10 | 1.08% | 0.93% |
| 30720 to 31743 | 26.5 | 48.9 | 0.82 | 0.07 | 2.17% | 0.35% |
| 31744 to 32767 | 30.1 | 41.2 | 2.95 | 2.10 | 8.86% | 8.64% |

Ours is 6,400 games and d8 is 870, so d8's deaths per band are 0 to 8. In 30720 to 31743, d8 has 3 deaths where our rate would give 18. Summed over 16384 to 31744 we lose about 5.9% and d8 about 2.9%. After 31744 the two players lose the same. d8 visits full boards about twice as often as we do, so its edge is entirely in the hazard per visit: 3 to 12 times lower before 31744. 9.82 found that d8's play in this band is mostly its stored tuple11 move table on its own layout. Together these say that table makes its many full-board visits safe. 9.83 found that on our own boards our moves at the fill beat every alternative under our continuation. So our hazard per visit is set by the boards our frame produces at the fill, and not by the move chosen there.

Exact survival as a play-time check (`src/bin/fillsurv.rs`). On the 1,500 band boards 1 to 16 moves before death, the forced table move is survival-optimal over 10 tiles on 803 of 1,035 boards, and worse by more than 2 points on 99. Where an alternative is 2 or more points better at 10 tiles, it replays +7.0 +- 5.1 better (67 boards, first 150 games). On the boards 1 and 2 moves before death it replays +11.7 +- 5.5 better (51 of 300). It is not better earlier (-8.1 +- 11.3 on 16 boards). The gain is real only on the last two moves, and its total size is small.

### 9.85 What makes d8's full boards safe: not the counts, but rare dangerous boards that our frame makes 6 times as often (Lean agent, 2026-11-23)

This section follows 9.84 for 30720 to 31743, where our hazard per visit is 0.82 per 1,000 against d8's 0.07.

How each player lives near full. Boards per game in 30720 to 31743, ours against d8:
- 0 empty cells: 62 against 126
- 1 empty cell: 128 against 191
- 3 or more empty cells: 139 against 40

Deaths per 1,000 boards are 0.129 against 0.009 at 0 empty (14 times) and 0.107 against 0.012 at 1 empty (9 times). 85 of our 134 deaths come from a board with one empty cell: a move with no merge, then the spawn closes the board. In 20480 to 30719 the picture is the same but milder: d8 has twice our boards at 0 empty and dies 3 times less per board.

Composition at the start of a visit. I sampled 4,000 visits per player and band. The means hardly differ: legal moves 3.36 against 3.25, merges 2.82 against 2.60, small tiles 9.9 against 9.9, distinct small values 5.9 against 5.7, small tiles beside large tiles 2.5 against 2.5, pairs after the best move 2.44 against 2.45. d8's full boards are, if anything, slightly tighter.

Exact danger. The danger of a board is 1 minus its best survival over the next 10 tiles (`fillsurv`, best play for survival). It does not depend on the player's move. The mean danger per visit board is 0.044% for us and 0.007% for d8, 6 times lower. So the hazard is set by the boards each player brings to the fill. The danger sits in rare boards: the worst 10 of each sample carry 86 to 91% of it. 0.25% of our visit boards are under 98% survival, against 0.09% of d8's.

| class of the full board | share, ours | share, d8 | danger, ours | danger, d8 |
|---|---|---|---|---|
| one merge | 10.8% | 13.4% | 0.30% | 0.012% |
| seven distinct small values | 23.2% | 18.5% | 0.15% | 0.023% |
| one small tile beside a large tile | 11.8% | 10.8% | 0.12% | 0.05% |

The risky classes are as common for d8 as for us, but ours are 5 to 25 times deadlier. So the feature that separates the players is finer than these counts.

Our worst boards (survival 0.10 to 0.92) share a shape:
- the chain runs along an edge and turns
- the next chain slot is cut off from the chain end, either the 2048 off the line or a 1024 in the far corner
- the small tiles are strung along the opposite edge with no merge between them

d8's worst boards (0.94 at the lowest) keep the large tiles in a corner block and the small tiles in the two far rows.

Open. The danger mass rests on about 10 boards per sample, which is too few to name the feature. The next measurement is exact survival on a few thousand one-merge visit boards per player, then a classification of the cells where a spawn kills.

### 9.86 The dangerous shape as a board predicate: CUT and OFF, a leaf test for the snake frame (Lean agent, 2026-11-23)

This section follows 9.85. It turns "the next chain slot is cut off from the chain end" into an exact board predicate and measures it.

The sample. I took the first board of every visit to a full board with exactly one merge, in 30720 to 31743 with the 16384 on the board. That is 17,623 such boards for us and 5,620 for d8. I kept 5,000 of each at random. For each board, `fillsurv` gives the exact best survival over the next 10 tiles. Danger is 1 minus that survival.

| | ours | d8 |
|---|---|---|
| mean danger | 0.187% | 0.041% |
| boards under 98% survival | 68 | 17 |
| danger mass in the worst 50 boards | 89% | 94% |

This corrects 9.85 on one count. 9.85 had 0.30% against 0.012% for one-merge boards, from about 430 boards per player. With 5,000 per player the ratio is 4.6, not 25.

The frames differ. d8 keeps the four largest tiles as a 2x2 block in the corner (16384 8192 over 4096 2048) on 99.9% of these boards. We keep 16384 8192 4096 2048 along one edge on 92.3%. On that row shape our danger is 0.035%, which is d8's level. The rest of our danger comes from three rarer shapes:

| our shape | share of boards | danger | share of our danger |
|---|---|---|---|
| row 16384 8192 4096 2048 | 92.3% | 0.035% | 17% |
| 16384 8192 4096 on the edge, no 2048 yet, a long tail 1024 to 64 | 6.3% | 1.32% | 45% |
| 16384 8192 4096 on the edge, the 2048 off the row | 0.7% | 5.45% | 20% |
| 16384 not in a corner | 0.5% | 4.79% | 13% |

At equal counts of tiles of 64 and up, ours is still worse. With a 2048 and 7 such tiles our danger is 0.200% against d8's 0.025%. Without a 2048 and with 8 such tiles it is 0.797% against 0.093%.

The predicate. Write the board in its snake frame:
- Among the 8 symmetric images, keep those with the largest tile in cell 0.
- The snake order is cells 0 1 2 3 7 6 5 4 8 9 10 11 15 14 13 12.
- LT is the length of the run from cell 0 along the snake where each tile is 64 or more and smaller than the one before.
- LA is the same run without the 64 floor, stopping at an empty cell.
- The frame is the image with the largest key (LT, LA, then the 15 snake cells after cell 0, compared in order).

Then:
- OFF holds when no image has the largest tile in cell 0.
- E is the tile at snake position LT minus 1, the chain end. The slot is snake position LT.
- CUT holds when a tile of value E/2 is on the board and the slot does not hold E/2.

So CUT says: the chain needs E/2 next, E/2 exists, and it is not where the chain can take it. On full boards the slot is never empty, so CUT means a wrong tile sits in the slot.

On the one-merge visit boards:

| | share, ours | danger, ours | share of our danger | share, d8 | danger, d8 |
|---|---|---|---|---|---|
| OFF | 0.5% | 4.79% | 13% | 0.0% | |
| CUT | 3.7% | 3.26% | 65% | 49.6% | 0.075% |
| neither | 95.8% | 0.043% | 22% | 50.4% | 0.007% |

OFF or CUT flags 4.2% of our boards and 78% of our danger, at 80 times the danger of the other boards. Without them our danger per board (0.043%) equals d8's total (0.041%). CUT is a predicate of our snake frame. d8's block frame meets CUT on half its boards and stays safe there (0.075%), so the predicate says nothing about d8 and must not be read as d8's rule.

Inside CUT, the chain length splits the danger: chain of 4 or less 4.7% (23% of our danger), 5 to 7 1.4% (13%), 8 or more 5.0% (30%). The long-chain case is the 9.85 picture: 16384 8192 4096 1024 over 64 128 256 512, and the 32 is not in the cell under the 64.

The far edge. "Small tiles strung along the far edge" is a weaker modifier. Call ALT the far snake row holding a b a b with a and b both 8 or less and different. Outside CUT and OFF, ALT boards (13.2% of ours, 5.1% of d8's) have danger 0.152% against 0.026%. Inside CUT, a far row of four tiles of 8 or less with no pair raises the danger from 1.9% to 5.1%. I leave ALT out of the leaf test because its share is large and its lift is 6.

The kill cells. For each of our 98 boards over 0.5% danger, I solved every spawn after every move over 9 more tiles. After the survival-best move there is one hole in nearly every case. The loss mass sits in the far row of the frame. Cells 12, 13 and 15 hold 86% of it on CUT boards and 82% on the other dangerous boards. Cell 0 holds 10% on CUT boards, where the move pulls the 16384 out of its corner. A 4 in the hole carries 27% of the loss on CUT boards and 55% on the other dangerous boards, against its 10% spawn rate. So the board dies when the move that keeps it alive opens the hole on the far row, and a 4 there has no partner.

All boards of all games. I ran the predicate on every board with the 16384 of our 6,400 rung-4 games, and on d8's 870 games. The outcome is a loss within the next 100 moves.

| band | clean, share | clean, loss in 100 | CUT, share | CUT, loss in 100 | OFF, share | OFF, loss in 100 |
|---|---|---|---|---|---|---|
| 20480 to 24575 | 74.2% | 0.04% | 23.6% | 0.15% | 2.2% | 0.04% |
| 24576 to 28671 | 75.3% | 0.04% | 24.4% | 0.18% | 0.3% | 1.84% |
| 28672 to 30719 | 93.4% | 0.16% | 6.2% | 0.66% | 0.3% | 2.80% |
| 30720 to 31743 | 97.6% | 0.31% | 2.2% | 2.87% | 0.2% | 22.1% |
| 31744 to 32767 | 36.8% | 3.89% | 63.0% | 3.34% | 0.2% | 51.2% |

The game loss rate on the same boards tells the cost of the shape:
- CUT: no cost before 28672 (22.0% against 22.1%, 21.0% against 21.0%), +1.0 points in 28672 to 30719, +5.1 points in 30720 to 31743 (23.2% against 18.1%).
- OFF: +5.7 points in 24576 to 28671, +48 points in 30720 to 31743 (66.5% against 18.1%), +50 points after 31744.

Three gates follow from this table. Before 28672 CUT is a routine building step: a merge makes the next value somewhere off the slot, and it moves in a few moves later. After 31744 the frame changes and CUT carries nothing. Before 24576 OFF is the planned corner exit at the 16384 arrival (99.8% of boards in 16384 to 20479). On d8's games CUT carries nothing in any band, as expected for a block player.

The last boards of lost games. Of our 134 games that die in 30720 to 31743, 64% have CUT or OFF on the board before death. The base rate there is 2.4% of boards. In 28672 to 30719 it is 58% of 67 deaths against 6.5% of boards. OFF alone is in the last 10 boards of 18% of the deaths in 30720 to 31743.

How long before death. In the 125 lost games of 28672 to 31743 that end in CUT or OFF, the final stretch of CUT or OFF boards lasts 14 moves at the median (quartiles 9 and 29), and 93% of these stretches last 5 moves or more. At the last clean board before that stretch, every legal move led to CUT or OFF in 120 of the 125 games. So the shape is forced one move before it appears, and it appears about 14 moves before death. A search sees it at its leaves well before the end. It has to avoid the board that forces it, at depth 2 or more.

How the shape starts in general. Over 6 trace files in 24576 to 31743, the move makes the shape in 99.97% of the entries (the afterstate is already CUT or OFF), and a clean afterstate existed in 70% of them. Most of those entries are the routine building steps above.

The leaf test for architecture. Reference code is `/mnt/steamlibrary/g2048math/pred/cutref.rs`, function `cut_off(b) -> (off, cut, cut_occupied)`. It uses the same `syms` order as `src/net.rs`, but the result does not depend on the order because the frame key covers all 16 snake cells. It matches all 30,000 test boards in `/mnt/steamlibrary/g2048math/pred/cut_vectors.txt` (one line per board: hex, off, cut, cut with an occupied slot). `cut_vec.py` beside it is the numpy version used for the tables above.

The steps, for a board b with exponents and tile sum S:
1. Gate. The 16384 is on the board and no 32768. Test CUT only for 28672 <= S < 31744. Test OFF only for S >= 24576.
2. Frame. For each of the 8 images o of b with o[0] equal to the largest exponent, read s[k] = o[SNAKE[k]] with SNAKE = 0 1 2 3 7 6 5 4 8 9 10 11 15 14 13 12. LT is the first k >= 1 where s[k] < 6 or s[k] >= s[k-1] (16 if none). LA is the first k >= 1 where s[k] = 0 or s[k] >= s[k-1]. Keep the image with the largest (LT, LA, s[1], ..., s[15]).
3. OFF is true when no image has the largest exponent in cell 0.
4. CUT. If LT < 16, let need = s[LT-1] - 1. CUT is true when some cell of b holds need and s[LT] is not need.

Cost: 8 images, two short walks each, one scan for need. I did not time it. Without the Vec in the reference it is a few dozen nibble reads per leaf.

How to use it. A penalty on the leaf value, on the win-probability scale, sized by the game-loss differences above: about 0.05 for CUT in 30720 to 31743, 0.01 for CUT in 28672 to 30719, 0.45 to 0.5 for OFF from 30720, 0.05 for OFF in 24576 to 30719. These are board averages over our own play. The value network may already price part of them, so an arm should try the table at 1 and at 2 times these sizes. The test only helps at depth 2 or more, since the shape is forced one move before it appears.

My odds, stated before any arm runs. Deaths in 30720 to 31743 are 2.1% of our games, and 64% of them pass through CUT or OFF, so about 1.3 points of loss go through the shape. A leaf test that avoids a third of it gives +0.4 points. I give 35% that an arm shows a gain of 0.3 points or more, and 15% that it costs more than 0.3 points through worse building moves.

Result of the arm (architecture, 2026-11-23 evening). The CUT leaf penalty, gated to 28672 to 31743, ran on 5,000 paired games split at 28672 with --follow. It gained nothing: -0.05 +- 0.13 points at 1 times the penalty and -0.11 +- 0.14 at 2 times, luck-adjusted. It did steer: in the games that differ, the CUT share of afterstates in the gate fell from 4.52% to 3.40%. Deaths that end on a CUT afterstate stayed at 75%. So CUT is a marker of a board already in trouble, not the cause. The exact danger of CUT boards in 9.86 stands, but avoiding the marker does not avoid what makes them dangerous. The OFF arm is read separately.

### 9.87 The deaths outside CUT and OFF, the band alternatives at full size, and the losses after 31744 (Lean agent, 2026-11-23)

The deaths outside CUT and OFF. Our games that die in 28672 to 31743 number 201. On the board before death, 125 are CUT or OFF and 76 are neither. 66 of the 76 had no CUT or OFF board in their last 30 boards. I put the 76 boards in the frame of 9.86 and compared them with all boards of the band that have 0 or 1 empty cell (one trace file, 78,277 boards):

| shape of the clean board | share of the 76 deaths | share of all near-full clean boards | ratio |
|---|---|---|---|
| chain of 8 or more (16384 8192 4096 1024 over 64 128 256 512) | 23.7% | 2.8% | 8.5 |
| chain 16384 8192 4096 2048, feed tile 2 or more cells from the slot | 38.2% | 34.4% | 1.1 |
| chain of 5 to 7, the slot holds the feed tile | 23.7% | 48.3% | 0.5 |
| other | 14.4% | 14.5% | 1.0 |

So one shape stands out: the long tail before the 2048 forms. There the work area is 8 cells of small tiles, and it must build a 32 under the 64. This is the 9.86 class of no 2048 and 8 tiles of 64 or more. In that class our exact danger per visit board is 0.797% and d8's is 0.093%. d8 goes through the same stage in its block frame. So the long tail is a cost of the row frame. It is not a wrong move inside the frame, and a leaf test cannot avoid it, because every game passes through the stage. The other two thirds of these deaths come from boards that look like the average near-full board. The far-row alternation (ALT of 9.86) is on 20% of them against 2.6% of the base, but most of those also fall in the long-tail class. I found no cheap shape for the rest. They are the per-visit hazard of 9.84 on ordinary boards.

The band alternatives, both halves (1,500 boards, 2,848 pairs, 1 to 16 moves before death, 20480 to 31744). The played move replays at 70.8% and the mean other legal move at 45.1%. Where exact survival over 10 tiles prefers another move by 2 points or more (145 boards), that move replays +7.2 +- 3.5 points better. It is +11.4 +- 4.1 at 2 moves or less before death and -4.2 +- 6.0 earlier. This confirms 9.83 (+7.0 +- 5.1 and +11.7 +- 5.5 from the first half) with a smaller error. The survival override belongs on the last two moves before a fill, below 31744. By layer, st12i (25 boards, +32.2 +- 9.3) and st13c (15 boards, +20 +- 15) gain the most, and search boards gain nothing (-2.2 +- 4.9).

Correction (2026-11-24): the +7.2 is a selected-pool figure, and it does not hold in play. All of these boards were taken 1 to 16 moves before a death in lost games. There the base move loses anyway, so any other move can only gain, and the replay gain is biased upward by the selection. Read in play by techniques A (seqarm on our own 23552 arrivals, own23552 seed 1, the survival-best move forced when the 10-tile survival gap is 2 points or more, 23552 to 31743, 0 to 1 empty, 1,464 pairs), the same override costs -3.53 +- 0.51 luck-adjusted and -3.76 +- 0.64 plain, with 18 games gained and 73 lost and 0.25 overrides a game. In play the gap fires mostly in games that the table move wins. 9.83's figures carry the same selection and the same correction. Nothing should cite this paragraph as a gain (networks' --shield and --umloose did). From now on every near-death replay gain in this file comes with its reading from an unselected arrival pool next to it.

After 31744. Losses by rung, as a share of the games that enter 31744:

| rung | ours (6,028 games) | d8 (845) | record standalone on our 30720 boards (232) |
|---|---|---|---|
| 31744 to 32255 | 1.8% | 0.9% | 6.5% |
| 32256 to 32511 | 1.4% | 1.0% | 3.7% |
| 32512 to 32639 | 1.6% | 1.0% | 4.3% |
| 32640 to 32703 | 1.5% | 1.2% | 2.0% |
| 32704 to 32767 | 2.9% | 4.8% | 9.7% |
| tile sum 32768 and up without the tile | 8.9% | 9.5% | 9.5% |
| won | 82.2% | 81.9% | 66.8% |

So we and d8 both win 82% from 31744. Half of each of our two losses is the last squeeze, after the tile sum passes 32768. A's 240 record games are its standalone program: search plus its built-in L3 table, without the downloaded free tables (`rec_play.py`). On our boards it wins only 66.8% from 31744. It wins 74.1% when it enters 31744 in our row and 57.4% in the 23% of games where it has moved the 16384 out of the corner. So these traces show no edge after 31744, and they cannot show one. The published record loses 13.8% of its games after the 16384 (86.1 of 99.9), against our 23%. If it lost 18% after 31744 as we and d8 do, it would have to lose nothing before 31744. So its edge after 31744 must exist, and the program parts these traces lack are its downloaded exact tables. Its README credits most of its moves to those tables (free11-512 and free12-2k, about 93% of moves from tables). A 2026-11-12 measurement found that our play from 32256 already reaches the exact optimum of our layout (78 to 81% exact, 82% in real play). So the edge must come from the layout its tables steer toward before the squeeze, not from better moves on our layout. To measure it directly requires running the record program with its full tables from its own or from d8's block boards at 31744.

### 9.88 No order of building the 2048 avoids the long tail, and inside the row the long tail is the exact best shape (Lean agent, 2026-11-23)

The question (coordinator, 21:58): can a building order inside the row frame avoid the long tail, the stage with 16384 8192 4096 1024 over 64 128 256 512 where our danger per visit board is 0.797% against d8's 0.093%?

Counting. A set of tiles with sum W has at least popcount(W) tiles, with equality only for the binary form. While the 2048 is built, W is the sum of the tiles below 2048. It rises by 2 or 4 a move and must pass every value from 1984 to 2047. On those values W holds 1024, 512, 256, 128 and 64 in binary, so the board holds at least 5 tiles below 2048 plus popcount(W mod 64) more, beside the 16384, 8192 and 4096. That is 8 or more occupied cells for at least 16 spawns, and about 29 at the mean rate. The bound holds in any frame and for any order. Splitting a tile only adds cells. So no order removes the stage. d8 passes it as often as we do: 5.2% of its one-merge visit boards are in this class, against our 5.4%.

Where the first 64 goes. I solved the stage before it exactly: the tail 1024 512 256 128 held in cells 3, 7, 6, 5 under the row 16384 8192 4096, nine free cells, goal a 128 next to the 128 (`minitail`, a copy of `mini` that answers query boards; 40.4 million states, 22 s). With one 64 on the board, the value to move is:
- 64 in cell 4, the snake slot after the 128 (the long tail): 0.984
- 64 in cell 8, under that slot: 0.983
- 64 anywhere else in the work area: 0.55 to 0.82

So the long tail is the exact best placement inside the row. Keeping the 64 in the work area to "build the 128 before the tail grows past 64" loses 16 to 43 points of the stage.

Our play in the two last stages, exact against real, over all 6,400 rung-4 games:

| stage | games that enter it | exact value at entry, tail frozen | real: the 2048 is made |
|---|---|---|---|
| 128 next to the 128 (tail 1024 512 256 128 frozen, 9 free cells) | 6,016 | 98.11% | 98.60% |
| 64 next to the 64 (tail 1024 512 256 128 64 frozen, 8 free cells) | 5,983 | 97.57% | 98.80% |

Real play beats the frozen optimum in both stages. It gets there by shifting the tail when it must, which the frozen model forbids. So inside the row there is no better order to find and no better move policy with the tail held still.

The cost is the frame's. From the first board where the tiles below 2048 sum to 1984 or more, our games make the 2048 in 98.46% of 6,173 cases and d8's in 99.29% of 851. That gap is about 0.8 points of our games. It is paid in a stage that every frame enters, and the row's shape for that stage is already exact. d8's block holds the same tiles in a different shape, and the 9.86 numbers say that shape is 8 times safer there. Closing this gap means a different arrangement of the eight tiles, which is a frame change.

Files: `src/bin/minitail.rs` (new, additive), scratchpad tail/ (stage.py, ana6.py, q6/q7 and v6/v7 value files).

### 9.89 The loss budget by stage: ours, d8 and the record (Lean agent, 2026-11-23)

Sources:
- Ours: the 6,500 rung-4 games from an empty board in /mnt/steamlibrary/g2048math/traces/r4_s300*.bin, which win 76.23 +- 0.53%. The live headline is 76.32%.
- d8: macroxue depth 8 with its own tables, 880 games from an empty board, 78.64 +- 1.38%.
- Record: the 2048EndgameTablebase manual, section 7.1 (live report, 1,500 games, 87.67% for the 32768), and its README (1,200 games: 8k 100%, 16k 99.9%, 32k 86.1%).

A loss counts in the stage holding the game's last board. Stages after 16384 are tile-sum bands. Numbers are % of all games from empty.

| stage | ours | d8 | record | ours minus d8 | status of our gap |
|---|---|---|---|---|---|
| empty to 8192 | 0.18 +- 0.05 | 0.34 +- 0.20 | 0 (8k 100%) | -0.16 | no gap to explain |
| 8192 to 16384 | 1.35 +- 0.14 | 0.80 +- 0.30 | 0.1 (16k 99.9%) | +0.55 | measured, unexplained |
| 16384 to 28671 | 2.63 +- 0.20 | 1.59 +- 0.42 | not published | +1.04 | measured, partly explained |
| 28672 to 30719 | 1.03 +- 0.13 | 0.91 +- 0.32 | not published | +0.12 | no gap to d8; the long tail lies here (9.88) |
| 30720 to 31743 | 2.06 +- 0.18 | 0.34 +- 0.20 | not published | +1.72 | explained (9.84 to 9.86, 9.88) |
| 31744 and after | 16.51 +- 0.46 | 17.39 +- 1.28 | not published | -0.88 | no gap to d8; gap to the record unmeasured |
| all losses | 23.77 | 21.36 | 12.33 | +2.41 | |

The record publishes no split after the 16384. It loses 12.2 points there (87.67% of games against 99.9% at 16k). The README sample gives 13.8. Its "32K stage" rate of 87.16% pools all stages of the 32k class (6,284 attempts). Its first stage of that class is the 16384 to the 32768, so the rate gives no split either.

What the bounds still give. Our loss after 16384 is 22.23 points against the record's 12.2, a gap of 10.0. The record cannot lose less than 0 before 31744, so its loss after 31744 is at most 12.2. Our loss after 31744 is 16.51. So at least 4.3 of the 10.0 points are after 31744. At most 5.7 are in 16384 to 31743, where our total is 5.72. If the record loses as d8 does before 31744 (2.84), then its loss after 31744 is about 9.4, and the gap there is about 7.1. That leaves about 2.9 of the gap in 16384 to 31743, which is close to our gap to d8 there (2.88). The split under that assumption is not measured.

Where the 11.4 points sit:
- 1.4 before 16384, against the record's 0.1. Against d8 the gap is +0.4 here, all of it in 8192 to 16384 (+0.55). A's band map put 14336 to 16384 at +0.59. No section explains it. It is measured, not explained.
- About 2.9 in 16384 to 31743, if the record matches d8 there. Against d8 this gap is measured.
  - 30720 to 31743 (+1.72) is explained. 9.84: our hazard per full-board visit is 12 times d8's. 9.85 and 9.86: 78% of that danger is in the CUT and OFF shapes, and 64% of these deaths end on one. 9.88: the long tail is a cost of the row, worth about 0.8 points of the build. The CUT/OFF leaf arms (architecture) test the part a technique can reach.
  - 16384 to 28671 (+1.04) is measured and partly explained. 9.84 gives the same visits-times-hazard picture there: d8 visits full boards twice as often and dies 3 to 12 times less per visit. No section names the shape. CUT costs nothing at game level before 28672 (9.86).
  - 28672 to 30719 (+0.12) has no gap to d8.
- About 7.1 after 31744 (at least 4.3), against the record only. We beat d8 here by 0.9 points. The last squeeze, a tile sum past 32768 without the tile, takes 8.3 points of our games and 9.1 of d8's (9.87). A's standalone-record runs cannot show the record's edge here because they lack its tables (9.87). Its tables are mostly 4442f-2k (51.5% of moves), and data is sizing that table. This is the largest share of the 11.4 points, and it is unmeasured.

So the plain reading: about two thirds of the gap to the record is after 31744, in a stage where we already match d8 and where only the record's exact tables differ. About a quarter is in 16384 to 31743, where d8 shows the size and 9.84 to 9.88 explain the 30720 band. The rest is before 16384 and unexplained.

### 9.90 The early gaps (8192 to 28671) are visits times hazard with no rare shape beyond CUT, and the CUT count is settled (Lean agent, 2026-11-23)

The question. 9.89 left two measured gaps: 8192 to 16384 (ours 1.35% of games lost, d8 0.80%) and 16384 to 28671 (ours 2.63%, d8 1.59%). I split each band the way 9.84 to 9.86 split the late band.

Visits times hazard. A visit is a board with at most one empty cell. Per game, ours against d8:

| band | visits per game | deaths per 1,000 visits | loss % of games | d8 deaths |
|---|---|---|---|---|
| 8192 to 12287 | | | 0.18 against 0 | 0 |
| 12288 to 16383 | 73.7 against 178.4 | 0.08 against 0.03 | 1.17 against 0.80 | 7 |
| 16384 to 20479 | | | 0.27 against 0.11 | 1 |
| 20480 to 24575 | 88.9 against 172.5 | 0.07 against 0.03 | 0.96 against 0.58 | 5 |
| 24576 to 28671 | 89.1 against 171.6 | 0.09 against 0.03 | 1.47 against 0.93 | 8 |

The pattern of 9.84 holds in every early band. d8 visits full boards twice as often and dies a third as often per visit.

Exact danger. On 2,000 one-merge visit boards per band and player, the exact danger (1 minus the best survival over 10 tiles) averages 0.063% against 0.047% (12288 to 16383), 0.085% against 0.052% (20480 to 24575) and 0.057% against 0.017% (24576 to 28671). Only 4 to 15 boards per sample are above 1% danger, and the worst 10 carry 83 to 100% of the sample's danger. Those few boards share no predicate that I could name beyond CUT.

Death boards against near-full boards (all deaths of the band, a 2% sample of boards with at most one empty cell as the base):

| band | ours deaths: CUT, OFF | ours base: CUT, OFF | d8 deaths: CUT | d8 base: CUT |
|---|---|---|---|---|
| 8192 to 12287 | 58%, 0% (12) | 35%, 0% | none | 45% |
| 12288 to 16383 | 47%, 13% (76) | 17%, 0.2% | 71% (7) | 44% |
| 16384 to 20479 | 0%, 100% (17) | 0%, 99.9% | 100% (1) | 45% |
| 20480 to 24575 | 66%, 7% (61) | 28%, 3% | 80% (5) | 44% |
| 24576 to 28671 | 72%, 9% (93) | 30%, 0.2% | 63% (8) | 39% |

In our games CUT is 2.4 to 2.8 times more common on death boards than on near-full boards. The band just after the 16384 is made is all OFF, because the new 16384 has not reached the corner. That is normal and it is not a death shape. d8 plays the block (66 to 89% of its near-full boards). On a block board the snake CUT test means something else, so the d8 CUT column is not comparable with ours, and d8 has too few deaths (1 to 8 per band) to name its shapes.

Reading. The early gaps are the same mechanism as the late band. The row frame at full board dies three times as often per visit as the block. CUT marks the danger in our games but it does not cause it: architecture's CUT arm was null (9.86 note). So no leaf predicate beyond CUT/OFF comes out of the early bands, and the early gap is a frame property (row against block), not a shape that a hook can test.

The CUT count reconciliation. On our 6,500 traces there are 201 deaths in 28672 to 31743. 62.2% end on CUT or OFF (last board), 62.7% on the last afterstate, and CUT alone is 47.8% and 48.3%. On architecture's own split28672 base (5,000 games, 4,011 won, 989 lost) with their files, the band has 146 deaths (14.8% of deaths). On the last afterstate 45.9% are CUT, 22.6% OFF, and 68.5% CUT or OFF. CUT in the band as a share of all deaths is 6.8% there (6.3% on ours). Architecture's 5.1% is this kind of number: a share of all deaths, not of band deaths. Their Python cut() matches the Rust reference with no mismatch. So 9.86 stands: about two thirds of band deaths end on CUT or OFF, and about half on CUT alone. The 28% came from dividing the all-deaths share by an assumed band count and from leaving out OFF.

Files: scratchpad early/ (vis.py, run.sh, run2.sh, ana.py, death.py, death.txt, the .surv files), pred/recon.py and recon2.py.

### 9.91 Fifteen models of the loss after 31744, the two I ran, and the stub (Lean agent, 2026-11-23)

After 31744 the five big tiles 16384, 8192, 4096, 2048 and 1024 hold five cells (model 15 came out of run 2 and is at the end). The other eleven cells must build a second 1024 from spawns. We lose 16.5% of games there and d8 17.4% (9.89). Each model below names the quantity it explains and ends in a measurement or a proof.

1. Excess potential. Let s be the sum of the tiles below 1024 and E the number of those tiles minus popcount(s). By the popcount lemma E >= 0, and E counts the duplicate values on the board. s is even, so popcount(s) <= 9, and a full board with only the five big tiles has 5 + popcount(s) + E = 16, so E >= 2 at every death. The loss is then a hazard on (popcount(s), E). Measurement: the hazard table and the win rate by E at fixed points of s, ours against d8. Ran (below).
2. Gambler's ruin on free cells. Free cells = 11 - popcount(s) - E. Treat them as a birth and death chain with up and down rates by level, read from traces. Measurement: the ruin probability of the fitted chain against the real loss (a test that free cells are a sufficient state), then the loss with our rates swapped for d8's one level at a time.
3. Queue. Spawns arrive one per move and merges serve them. The capacity is 11 - popcount(s), and it shrinks as s nears 1022. Measurement: the sojourn time of each 2 and 4 from spawn to merge, in lost games against won games. A long sojourn means a stranded tile, and the tail of that distribution is a candidate cause of the excess.
4. Optimal stopping of the collapse. When the chain 512, 256, ..., 4 is complete, the player can collapse at once or keep building. Measurement: the number of moves from a complete chain to the collapse, and the win rate by that delay.
5. Martingale of P(win). Any estimate of the win probability along a game that is a martingale has increments of mean zero, and the variance of the increments by s shows where the outcome is decided. Measurement: increment variance of the exact survival estimate by band of s. If it concentrates at a few values of s, those values are the targets for search depth.
6. Paths of the chain. A one-move collapse of the chain needs its tiles on a monotone path ending next to the 1024. Proof by enumeration: the number of such paths of length popcount(s) in the eleven-cell L region against the other free-region shapes. It bounds how many layouts of the chain can collapse at once.
7. Scaling law of the last squeeze. The stage is "build 2^G in n free cells next to a fixed 2^G". The real stage is G = 10 and n = 11 in an L-shaped region. The scaled stages G = 5 to 7 with n = G + 1 can be solved exactly with `mini`. Measurement: the exact value against the shape of the free region and against W (whether a second 2^G away from the fixed one counts). Ran (below).
8. Spawn shocks. A 4 adds two to s at once and fills a cell like a 2. Measurement: the win rate by the number of 4s spawned in the last 128 of s. If the loss follows the count of 4s, it is luck, and only the rate of exposure to it can be changed.
9. Renewal points. The stage splits at the values of s where a new high bit is set (512, 768, 896, 960, 992, 1008, 1016, 1020). Measurement: the sub-stage win rates between those points, their product against the stage rate (a test of the Markov property at those points), and the sub-stage that holds the gap between ours and d8.
10. Squeeze profile. The forced minimum of free cells at s is 11 - popcount(s). A path of s from 0 to 1022 must pass values with popcount 7, 8 and 9. Proof and count: the expected number of board visits at forced free cells <= 3 under the spawn law. This gives the number of exposures that no policy can avoid.
11. Information relaxation. The `inforelax` bound on a scaled stage gives the gap between a player who knows the spawn sequence and the exact optimum. Measurement: that gap at G = 6 and 7. A small gap means the stage loss is not luck that foresight would avoid.
12. Adversarial spawns. Solve the scaled stage with spawns chosen by an adversary (min over cells and values). Measurement: the smallest number of adversarial spawns that kills an optimal player from a typical stage board. If it is k, the loss is an event of order k in the bad spawns, and its rate is about (share of bad cells)^k.
13. Monotonicity defect. Φ = number of adjacent pairs along the snake whose order is reversed among the small tiles. Measurement: the drift of Φ per move in lost and won games. A positive drift before the death would show a slow loss of order that search does not see.
14. Mixing of the small region. If the small-tile region forgets its state in a few dozen moves, the stage loss is a stationary hazard of the policy and the arrival board does not matter. Evidence already: the win probability between arrival boards has sd 0.063 (g2048 risk is uniform). Measurement: the correlation of free cells at s and at s + 64 over games.

I picked model 1 (it is a proof and a cheap census, and it names a state the search can test) and model 7 (it is exact and it gives a ceiling for the stage).

Run 1, excess potential (6,500 of our games and 880 of d8's; 5,972 and 844 reach 31744 with the five big tiles, won 83.0% and 82.0%). The model is ill-posed as I wrote it. Free cells = 11 - popcount(s) - E, so on a full board E = 11 - popcount(s) exactly, and the death table lies on that diagonal by construction. E >= 3 on almost every stage board (5,920 of 5,920 at the first board with s >= 512), so E carries nothing that free cells and popcount do not. All three odds for run 1 fail as posed. One reading survives. 479 of our 1,017 stage deaths (47%) and 75 of d8's 152 (49%) are full boards whose small sum has popcount 1 or 2. Most of those are boards where the small tiles already sum to 1024 or more but did not collapse, which is the last squeeze of 9.87 seen from the sum. Per board visit at fixed popcount, our hazard and d8's are within a factor of two of each other in every row, and neither player is lower everywhere (popcount 9: 5.5 against 3.0 per 1,000 visits; popcount 8: 2.2 against 4.0; popcount 7: 1.3 against 2.5; popcount 2: 2.2 against 2.5). The stage loss is the same for both players, and it does not sit at the high-popcount sums that the squeeze profile (model 10) points to. Half of it is at the final collapse.

Run 2, scaled exact squeeze (`mini`, the fixed tiles may never move). The value follows the number of safe moves the free shape allows. These are exact values from the empty region:

| fixed rows | G | free | W = 0 | W = 1 |
|---|---|---|---|---|
| 4,4,0,0 (two full rows) | 6 | 8 | 0.976 | 0.993 |
| 4,4,0,0 | 7 | 8 | 0.782 | 0.795 |
| 4,3,1,0 | 7 | 8 | 0.036 | 0.036 |
| 3,3,2,0 | 7 | 8 | 0.127 | 0.127 |
| 4,4,1,0 (L, a stub) | 6 | 7 | 0.298 | 0.298 |
| 4,4,1,0 | 5 | 7 | 0.371 | 0.371 |
| 3,3,3,0 (hook) | 6 | 7 | 0.209 | 0.210 |
| 4,2,2,1 | 6 | 7 | 0.000 | 0.000 |
| real stage: row 0 plus the 1024 at cell 7 | 4 | 11 | 0.590 | 0.590 |
| real stage: row 0 plus the 1024 at cell 7 | 5 | 11 | 0.585 | 0.585 |
| row 0 only, 1024 free to move | 4 | 12 | 0.9997 | 0.9999 |
| row 0 only | 5 | 12 | 0.9999 | 0.9999 |

A stub (a fixed tile below a full fixed row) leaves two safe moves, and the region locks. Up and Right become illegal and the only legal moves shift a fixed tile. So the real stage shape with a frozen 1024 is worth only 0.59 even when it has to build a 16 in eleven cells. With row 0 frozen and the 1024 free, the earlier stage (building the first 2^G next to the row) is worth 0.9999. That is not the same stage: 9.93 corrects this and gives the stage with a free stub. The first run-2 odds held: the spread across shapes is 0.00 to 0.98. The second failed, because the L shape is not the lowest (4221 and 4310 are lower).

Check in real play (model 15, stub and row mobility). These are moves after 31744 where a tile changes cell, counted only when that tile is unique on both boards so that cascade duplicates are excluded. Rates are per 1,000 moves:

| player, games | moves per game | row tiles 2048 to 16384 shift | the 1024 shifts |
|---|---|---|---|
| ours won (760, subset) | 479 | 6.12 | 4.31 |
| ours lost (157, subset) | 406 | 3.67 | 1.99 |
| d8 won (694) | 508 | 0.04 | 0.72 |
| d8 lost (152) | 407 | 0.06 | 0.06 |

d8 never moves its row after 31744, and it wins 82%. Its won games move the 1024 twelve times as often per move as its lost games. d8 games where the 1024 changes cell at least once win 98.8% (171 games), against 76.5% when it never moves (634 games, full run). Our player moves both the row and the 1024. Our games with no row shift win 29% (126 games), and with two or more 92 to 99%. So the two players win the stage at the same rate with different releases: d8 frees the stub and keeps the row, and ours moves the row. In the exact model the stub is the whole difference between 0.59 and 0.9999. This is a correlation in traces. Its direction is not proven, because a 1024 that moves may be the sign of a board that is already safe.

What it shrinks. The after-31744 loss does not come from the popcount squeeze profile. Half of it is the final collapse, and the other half is spread over sums with the same hazard for both players. The one structural lever that the exact model and both players' traces agree on is the mobility of the 1024 stub. Next: a gated arm that lets the 1024 leave the cell under the row (search may take the move that slides it) against the base on the same arrival boards, judged by the win rate of the stage. I give it 35% to gain a point or more. Also the exact value of the stub-free stage at G = 6 (12 free cells, about 2.2 billion bounded states) does not fit in memory tonight.

Files: scratchpad sq/ (excess.py and excess.txt, shapes.sh and shapes.txt, row5.txt, frozen.py, frozen2.py, frozen3.py, frozen3d.py and their outputs).

### 9.92 Foresight wins from every 31744 arrival, so the relaxation bound shows no arrival cap (Lean agent, 2026-11-24)

The question. Is the after-31744 gap to the record in how we arrive or in how we play after 31744? The tool is the information relaxation of Brown, Smith and Sun (2010) with zero penalty, at full size. The whole spawn sequence is revealed first. Spawn t takes the k-th empty cell in reading order, with k = floor(u_t x empties), and is a 4 when f_t < 0.1. A depth-first search asks whether any move sequence makes the 32768 against that spawn sequence. The mean of that indicator over sequences is an upper bound of the optimal win probability from the board. The board fixes the step, because the tile sum after t spawns does not depend on the moves, so failed boards are memoised by the board alone (`src/bin/clair.rs`, new, additive).

Arrivals are the first board of a game holding 1024 to 16384 with no 32768. There are 5,972 of ours (games won 83.0%) and 846 of d8's (82.0%). I took 400 spread arrivals from each with 8 sequences each, and a budget of 5 million nodes per sequence.

| arrivals | sequences | foresight wins | unresolved | lost-game arrivals: foresight wins | nodes per sequence |
|---|---|---|---|---|---|
| ours | 3,200 | 3,200 | 0 | 528 of 528 (66 arrivals) | 331,000 |
| d8 | 3,200 | 3,200 | 0 | 624 of 624 (78 arrivals) | 320,000 |

The bound is 1.000 for both. Every sampled sequence from every arrival can be won with foresight, and that includes the arrivals of games that were lost. The search also costs the same from lost-game arrivals as from won ones. So no arrival board is doomed by its position against the spawns we drew. The zero-penalty bound cannot show an arrival cap below the record's rate for us or for d8.

The limit of the tool. With W = 0 the bound is as loose as it can be. It separates arrivals only when some boards are lost against most sequences, and none are. A tighter bound needs a penalty W close to the true value with an exact expectation over the spawn. Nothing at full size is that close: endsolve does not reach these boards, and BRTDP certified 1 of 12 near-win boards. A crude W does not help, because the inner maximum then runs over non-winning paths with negative penalty sums, and the bound can pass 1. So the relaxation closes the question only in one direction: arrivals are not shown to cap. My first odds held (80% that the bound is above 0.97 for both). The second failed (15% that ours falls below 0.95 and separates from d8).

The direct test is cross-play, and it is ready. The same player plays from d8's arrivals and from ours with the same seeds. The pools are /mnt/steamlibrary/g2048math/pools/arr31744_d8.bin (846 boards) and arr31744_ours.bin (5,972 boards), and the .won files hold the original outcome of each game. Our player wins 83.0% from its own arrivals. If it wins the same from d8's, arrival quality carries nothing between us and d8, and the 31744-and-after gap to the record is in play after 31744. Given the stub-mobility reading of 9.91, I expect that: 70% that the two pools are within 1.5 points under our player.

Files: src/bin/clair.rs, scratchpad sq/ (clair_ours.txt, clair_d8.txt, arrpool.py).

### 9.93 Why a free 1024 matters: it turns Left into a safe move, and the collapse is lost when the chain is out of order (Lean agent, 2026-11-24)

A correction to 9.91 first. The "row 0 only" value 0.9999 there belongs to the earlier stage, which builds the first 2^G next to the row. It is not the same stage with a free stub. The right comparison is the one below: one stage, with the stub allowed on more cells.

The mechanism, exact. Row 0 holds 2^(G+4) to 2^(G+1) at cells 0 to 3 and never moves. The stub 2^G (the 1024 in the real game) may sit on a listed set of cells. The goal is a second 2^G next to the stub. With MINI_GOALCELL=7 (new in `minitail`), the pair counts only when one of the two tiles is on cell 7, because there the merged tile is next to the row's 2^(G+1) and the cascade runs. Other pairs are worth 0 or 1 (the two columns). These are exact values from the empty region, stub on cell 7:

| stub may sit on | G = 4, other pairs 0 | G = 4, other pairs 1 | G = 5, no goal cell |
|---|---|---|---|
| 7 only | 0.590 | 0.590 | 0.585 |
| 7, 6 | 0.729 | 0.729 | 0.729 |
| 7, 6, 5 | 0.903 | 0.903 | 0.903 |
| 7, 6, 5, 4 (all of row 1) | 0.999 | 0.999 | 0.999 |
| 7, 11 | 0.590 | 0.590 | 0.585 |
| 7, 11, 15 (column 3) | 0.590 | 0.590 | 0.585 |
| row 1 and column 3 | 0.999 | 0.999 | 0.999 |

The G = 5 column is plain `mini` (any adjacent pair counts). With the goal cell at G = 5 every row came out the same as plain `mini` to four decimals, with other pairs worth 0 or 1. Four things follow.
1. All of the value is in the stub sliding along row 1. Letting it go down column 3 adds nothing (0.590 with or without). Row 1 adds everything (0.590 to 0.999).
2. It must be allowed to slide all the way. One cell gives 34% of the gap and two cells 76%. Only the whole row closes it.
3. The goal restriction does not matter (0.72943 against 0.72947). The optimal player brings the stub back to cell 7 before the last merge, so a free stub costs nothing at the end.
4. The opened move is Left. I queried 300 lock boards: stub on cell 7, Up and Right both illegal, Left legal (G = 4, row-1 family, MINI_Q). On all 300 the best move is Left. Their value has median 1.000 and mean 0.991. In the 7-only family the same boards are worth 0, because every legal move moves a fixed tile. A frozen stub makes the stage a two-move game (Up, Right) that locks. A stub free in row 1 makes it a three-move game (Up, Right, Left), and three-move regions win (two full fixed rows gave 0.98 in 9.91).

The rule for a technique. After 31744, Left is a safe move even though it slides the 1024 out from under the 2048, and the 1024 may travel anywhere in row 1. Down stays forbidden. The 1024 must be back on cell 7 before the second 1024 merges into it, and the exact player does that without loss. Orientation: row 0 is the big row, the 2048 is at its end, and the 1024 sits under the 2048, so "Left" here is the move away from the 2048 end along row 1. My odds: 60% that one cell recovers half the gap failed (34%), and 50% that the whole row is above 0.9 held (0.999).

Model 4, the collapse, from traces. At the first board after 31744 whose tiles below 1024 sum to 1024 or more, I computed the spawn-free collapse distance. That is the fewest moves without spawns to a second 1024, by breadth-first search to depth 16. Slides keep the order of tiles along a line, so a chain in the wrong order cannot collapse without spawns. I call the chain ordered when the distance is 16 or less.

| of the games that reach 31744 | ours (5,972) | d8 (848) |
|---|---|---|
| die before the small tiles sum to 1024 | 8.0% (all lost) | 8.5% (all lost) |
| reach the sum with an ordered chain | 32.8%, won 97.6% | 49.1%, won 98.1% |
| reach the sum with a disordered chain | 59.2%, won 86.1% | 42.5%, won 79.7% |
| stage loss: before the sum, ordered, disordered | 8.0 + 0.8 + 8.2 | 8.5 + 0.9 + 8.6 |

The "final collapse" half of the stage loss (9.91 run 1) is almost all disordered chains. An ordered chain at the sum wins 98% for both players. d8 arrives ordered 54% of the time against our 36%, but it loses more when disordered, and the two cancel. Both odds held (ordered at 97% or more for both, and a lower disordered share for d8).

What it shrinks. The after-31744 loss is two equal parts, each about 8 points of the stage entrants for both players. The first is deaths before the small tiles reach 1024. The second is a disordered chain at the sum. The second part has a cheap leaf predicate: spawn-free collapsibility, computed by search without spawns to depth 16. A player that arrives at the sum ordered wins 98%. If every disordered arrival became ordered at the same win rate, our stage loss would fall from 17.0 to about 10 points. That is an upper bound from a correlation, not a measured gain. The stub rule above is how a player can keep the chain ordered without a lock, because Left is the move that lets row 1 reorder. Both lines go to A.

Files: src/bin/minitail.rs (MINI_GOALCELL, MINI_WFAR), scratchpad sq/ (stub.sh, stub7.sh and stub7.txt, lock4.txt and lock4.out, collapse.py and collapse.txt).

### 9.94 What uni8q's list costs: about one point per freed tile value, not the 17 points of the stage (Lean agent, 2026-11-24)

The question. uni8q is exact for the win inside a model where every tile of 256 and up stands in one of 956 listed arrangements. Our masked tables choose 98% of moves after 31744 (techniques A: uni8q 85%, sq8y 12%). How much does the list cost against placing the 256 and the 512 freely?

Why the full free model is out of reach, and what runs instead (updated 2026-11-24 05:50). These are sizes from `blkud --size2` (my additive copy of blku). It counts the layers live at once at the worst tile sum, and it came within 1.04 to 1.09 times data's measured peaks. All rows use 16-bit values, the cap 32848, a start at 32512 and --dup 10:

| model | arrangements | states | live at the worst tile sum |
|---|---|---|---|
| top row frozen home, 1024 512 256 anywhere (--grow --topmin 11) | 23,731 | 1.67e11 | 9.97 GB |
| the same with one top tile off by one move (--topfree 1 --topmoved 1) | 289,195 | 2.17e12 | 130 GB |
| the same, tops moving only once 1024 512 256 stand (--topneed 10,9,8) | 253,411 | 1.58e12 | 104 GB |
| G = 9, the 256 in the free region (--topneed 10,9) | 19,033 | 2.7e12 | 124 GB |
| two top tiles off (--topmoved 2) | 1,417,417 | 1.07e13 | 638 GB |
| union: uni8q's 956 plus the frozen-home free placement (--growplus) | 24,643 | 2.2e11 | 16.44 GB |

The full free model, with the top movable and the lower chain anywhere, needs 104 to 638 GB live, because every free placement of the lower chain multiplies with every displaced top. It is out of reach in memory. A lower cap does not help, because the worst layer is not near the cap.

The frozen-top solve alone does not answer the question either. Data's A prime (uni8q's 44 home-row arrangements, top frozen) scores 0.717 on the 5,570 shared boards, with a highest value of 0.753. B (the 71 most visited arrangements, displaced tops included) scores 0.839, and the real games from those boards won 85.5%. A frozen top costs about 12 points, so every frozen-top model sits under 0.76 whatever it does with the lower tiles. The first plan, the frozen-top free solve at cap 32790, was cancelled for that reason. The 32790 cap was also too tight: a 32768 or two 1024s leave only 22 for the small tiles at the winning merge.

What runs: the union, on 7 cores with 19 GB, after data's solve of uni8q's own list. Union minus uni8q on the same boards is exact, and it is what free placement of the 1024, 512 and 256 under a home top adds to uni8q's own model.

Result (2026-11-25 00:46, 22,590 s, 9.8e6 states a second). On the 5,836 arrival boards of our32512 the union is worth 0.849355, against 0.849296 for uni8q's own list. That is +0.000060, so free placement of the 1024, 512 and 256 under a home top adds 0.006 points. On the 2,218 distinct boards, 31 gain more than 1e-4 and 11 gain more than 0.01 (largest +0.021). The union's best move beats uni8q's on 6 boards, for 1.2e-5 a board. So inside the window 32512 to 32848 the wider list is worth nothing measurable, and our player is at the optimum of a list that cannot be widened profitably this way. The union's values: entropy 3.09 bits over all 2.2e11 states (66.1% at 0), 1.34 bits over the 1.38e10 no-gap states (87.0% at 0). The kept boards average 0.548.

The exact evidence that exists (journal of 2026-11-15) answers the question from the other side:
- On the lists of our own play, the exact value of the 3,686 arrival boards is 0.7873 at G = 6, 0.7983 at G = 7 and 0.8062 at G = 8. Lowering G by one moves one tile value out of the list into the free region, where it may stand anywhere. Each value freed was worth +0.8 to +1.1 points.
- Widening the list with the play of three other table players and a ring gave 0.8167 (+1.05), and our play reached 81.93%. So we play at the model's optimum. The player leaves the list in 0.5% of games.
- The trend predicts that freeing the 256 and the 512 as well (G = 10) is worth about +2 points, so about 0.83 to 0.84. That is an extrapolation, not a solve. On that reading the list on the 256 and the 512 costs about 2 of the 17 points of the stage, not most of them.

Where the larger cost can still hide: the 1024. In uni8q the 1024 is a listed tile like the 512 and the 256, and A measured that the move sliding the 1024 while the big tiles stay is legal on only 3.8% of boards. In the exact scaled stage (9.93) a frozen stub is worth 0.59 and a stub free along row 1 0.999. uni8q's lists come from play, which does move the 1024 sometimes, so its real cost lies between those two ends. That part of the constraint is what A's --free1024 arm tests in play, and it is the part worth measuring first.

Files: the size runs are in this section only (blku is the shared build in target/release).

### 9.95 Rule plus exceptions on a solved stage: reach is the big compression (12 times), simple rules add 6 to 16 times, the best exact combination is 92 times smaller than the full table (Lean agent, 2026-11-24)

The stage. The row-1 stage of 9.93 at G = 4: the row 256 128 64 32 (scaled exponents 8 7 6 5), the stub 16 free along row 1, and the goal is a second 16 next to the stub on cell 7 (MINI_GOALCELL=7). The table has 16,773,796 states with a move. Its value from the empty region is 0.998986. I also ran the frozen stub (cell 7 only, value 0.589845, 4,193,566 states). Tool: `minitail` with MINI_RULE=k and MINI_TOL=t (src/bin/minitail.rs). The player plays the rule's move when it is within t of the best move, else the exact move. The program solves the player's own value and counts the states the player reaches from the start. An exception is a reached state where the rule's move loses more than t.

What is proved. Lemma 151 (Except.lean, `exact_iff`, core Lean, standard axioms only). In a finite game with positive chance weights, a player is exactly as good as the full table from a state if and only if its move is exact on every state it reaches. So the exception table of a rule is exactly the set of reached states where the rule's move loses value. It cannot be smaller: leave out one reached exception and the value drops strictly. The measured "rule plus exceptions" values equal the exact value to six digits in every exact run below, as the lemma says.

Reach alone. The exact player from the start reaches 1.28 to 1.40 million of the 16.8 million states (8%). That is a factor of 12 before any rule. Almost all reached states are decision-relevant: 98.5% have a legal move that loses more than 1e-6. So the table cannot be dropped anywhere on the path. It can only be replaced by a rule where the rule is right.

Simple rules at exact agreement (row-1 stage, t = 1e-6):

| rule | rule alone | reached | exceptions | full / exceptions | reached / exceptions |
|---|---|---|---|---|---|
| order Up, Right, Left, Down (goal first, stay in the family) | 0.844 | 1,358,935 | 222,304 | 75x | 6.1x |
| most empty cells | 0.861 | 1,235,086 | 209,860 | 80x | 5.9x |
| empty cells, then pairs | 0.641 | 1,169,589 | 200,345 | 84x | 5.8x |

A greedy decision list over ten board features (stub near the goal cell, empty cells, monotone rows, the tile next to the stub, the snake chain, pairs and others; scratchpad sq/dlist.py) misses the exact move on 23% of the states exact play reaches. It gets down to 3.5 exception visits per game, from 6.1 for the plain order.

Tolerance. Allowing each rule move to lose up to t barely shrinks the table, and the losses add up along the game. Order rule: t = 1e-4 gives 182,135 exceptions and value 0.998940; 1e-3 gives 155,688 and 0.998653; 1e-2 gives 114,045 and 0.994348; 3e-2 gives 92,143 and 0.983984. So at a cost of 1.5 points the table shrinks by only 2.4 times.

A coarse value with one-ply play (idea 9). The value of a state is the mean exact value of its class, and the player takes the move with the best one-ply expectation of that value. Exceptions are counted against the exact table as before.

| classes keyed on | classes | rule alone | exceptions | full / (classes + exceptions) |
|---|---|---|---|---|
| placement and the counts of each free value | 1,456 | 0.868 | 191,950 | 87x |
| placement, row 1 exact, counts below | 42,240 | 0.945 | 141,389 | 92x |
| placement, rows 1 and 2 exact, counts in row 3 | 2,293,760 | 0.998 | 44,425 | 7x (the exceptions alone are 31x fewer than the reached states, but the class table is larger than the reached part) |

What makes two states share a class. Row 0 is the fixed row in every state, so a class is fixed by what is below it. Key 1: the same stub cell, and the same number of empty cells, 2s, 4s and 8s anywhere on the 11 free cells. Where the tiles sit does not matter. Key 2: the same stub cell, the same three free cells of row 1 cell by cell (the cells beside the stub), and the same number of each tile value in rows 2 and 3 together. Key 3: rows 1 and 2 cell by cell, and only the counts of row 3. In words, the 92x rule (key 2) is: "the row under the fixed row decides the stage cell by cell. The two rows below it count only as a bag of tiles." The player looks one move ahead, averages the class value over the spawns, and plays the best move. The table holds one number per class plus the exception list.

Looked-up classes on the 4-row stage. The player reads only the classes of the children of its legal moves at reached states. Key 1: 1,147 of 1,456 classes, so the table is 193,097 numbers (87x). Key 2: 24,441 of 42,240 classes, so 165,830 numbers, 101x smaller than the full table and exact. Key 3: 653,270 classes plus 44,424 exceptions, 24x. In-class tiebreaks on key 2 at G = 4: most empties within 1e-4 of the best class value gives 150,849 exceptions, against 141,389 for the plain class rule. Within 1e-3 it gives 159,312, and within 1e-2 it gives 178,886. The order within 1e-3 gives 163,259. Each tiebreak raises the value of the rule alone (0.945 to 0.966 to 0.968), but it adds exceptions. So it plays better without the table and worse with it.

Refining the bag, CEGAR style (G = 4, 4 rows, key 2 as the base: 24,441 looked-up classes plus 141,389 exceptions, 165,830 entries). I added one relation at a time to the key. I tried it once everywhere, and once only on the base classes that the player reads at an exception state. First, the exceptions do not cluster. The player reads 17,466 of the 24,441 base classes (71%) at some exception state.

| relation added | exceptions, everywhere | entries, everywhere | exceptions, at exception classes | entries, at exception classes | rule alone |
|---|---|---|---|---|---|
| none | 141,389 | 165,830 | | | 0.945 |
| equal neighbours in rows 2 and 3 | 114,068 | 192,653 | 113,990 | 180,577 | 0.971 |
| cell of the largest lower tile | 93,654 | 205,105 | 93,553 | 189,241 | 0.983 |
| merge-up mask (a row-2 tile equal to the row-1 tile above it) | 108,523 | 189,372 | 108,452 | 180,798 | 0.983 |
| empty cells of row 2 | 126,391 | 259,920 | 126,468 | 240,326 | 0.950 |
| the tile under the stub | 125,496 | 191,429 | 125,465 | 183,297 | 0.966 |
| vertical pairs between rows 2 and 3 | 130,642 | 191,870 | 130,667 | 184,885 | 0.964 |
| column of the largest row-2 tile | 104,389 | 182,831 | 104,672 | 172,796 | 0.981 |
| empty cells of row 3 | 126,459 | 285,579 | | | 0.947 |

Every relation removes exceptions. The largest lower tile's cell removes 34% of them, and the merge-up mask and the row-2 maximum's column each remove about 25%. Every relation also raises the rule alone, from 0.945 to as much as 0.983. But no relation pays for its classes. The best one, the column of the largest row-2 tile applied only at exception classes, still ends at 172,796 entries against 165,830. Refining only at exception classes saves classes, but it removes the same exceptions as refining everywhere. So the bag plus row 1 is a local optimum for the entry count among these eight relations. The relations make a better player without the table, and they make the table no smaller. Counting bits instead of entries changes the picture somewhat: a class holds a value, and an exception holds a state key and a move.

The bag in bits (G = 4). The class values can be rounded hard. At 16 bits the table has 167,587 entries, against 165,830 unrounded. At 12 bits it has 174,054, and at 8 bits 185,364. I count bits with subset coding. The looked-up classes are coded as a subset of the 42,240 possible classes, plus one value each. The exceptions are coded as a subset of the 16.8 million states, plus log2 3 bits for the move. At 16 bits the bag table is 0.43 Mbit of classes plus 1.42 Mbit of exceptions, 1.85 Mbit in all. At 8 bits it is 1.80 Mbit. For comparison:
- The full exact move table at 2 bits a state is 33.5 Mbit, so the bag is 18 times smaller.
- The full value table at 32 bits a state is 537 Mbit, so the bag is 290 times smaller.
- The moves of the reached states alone, with their set, take 9.6 Mbit, so the bag is 5.2 times smaller.
- The plain order rule plus its exceptions takes 2.06 Mbit, which is 16 times smaller than the full move table.
So in bits the exception list dominates, and the bag only beats the plain order rule by 10%. Counted in entries the gap looked larger, at 101 times against 75 times.

Exceptions of exceptions (G = 4). Where the bag rule misses, a second class rule on a finer key plays, and only its misses are stored. All runs are exact.

| second key, used only at the bag's misses | first-level misses | second-level classes looked up | stored exceptions | entries | compression in entries |
|---|---|---|---|---|---|
| none | 141,389 | | 141,389 | 165,830 | 101x |
| the bag plus the cell of the largest lower tile | 140,774 | 63,293 | 66,972 | 154,641 | 108x |
| the bag plus that cell plus the column of the row-2 maximum | 140,662 | 87,689 | 63,618 | 175,692 | 95x |
| rows 1 and 2 exact, row 3 as counts | 140,690 | 291,088 | 31,338 | 346,819 | 48x |
| rows 1 and 2 exact plus that cell | 140,794 | 336,159 | 25,406 | 385,957 | 43x |

The second level fixes half of the misses. In entries, the bag plus the cell of the largest lower tile at the misses is the best exact table so far: 108 times. In bits it is 2.39 Mbit (0.43 + 1.22 + 0.74), worse than the plain bag's 1.85, because a second-level class costs a key and a value while an exception costs a key and a move. So the recursion wins in entries and loses in bits.

Exponent shift: does one solved stage serve the next scale? The G = 5 stage is the G = 4 stage one exponent up: row 512 256 128 64 and stub 32, against row 256 128 64 32 and stub 16. Both have the same value from the empty region (0.99899), and the G = 3 stage does too. The table below asks one question for each G = 5 (or G = 4) state: is the exact move of its image one stage lower also exact here? MINI_SHIFTREF in minitail compares all 195 million G = 5 states and all 16.8 million G = 4 states with the exact tables.

Full shift: every tile one exponent lower. Only states with no free 2 have an image. There the lower move is exact on 92.5% of states, and on 87% weighted by either stage's reach. The value moves by 0.001 on average along play, and the median change is 0. But under exact G = 5 play only 0.76% of the visits land on states with no free 2 (0.227 of 29.8 visits a game). So the full shift almost never applies.

Partial shift: the free tiles at or above 2^k go one exponent lower, and the small tiles stay. Two adjacent levels merge into one, so this applies to every state.

| pair | k | lower move exact, all states | decision-relevant | reach-weighted | mean value change, reach-weighted |
|---|---|---|---|---|---|
| G = 4 from G = 3 | 1 (2s vanish) | 82.3% | 81.5% | 76.8% | 0.0025 |
| G = 4 from G = 3 | 2 | 84.8% | 84.1% | 80.1% | 0.015 |
| G = 4 from G = 3 | 3 | 73.1% | 71.7% | 80.7% | 0.104 |
| G = 5 from G = 4 | 1 (2s vanish) | 73.6% | 72.9% | 75.2% | 0.0016 |
| G = 5 from G = 4 | 2 | 77.5% | 76.9% | 74.5% | 0.0006 |
| G = 5 from G = 4 | 3 | 75.0% | 74.2% | 80.1% | 0.0009 |
| G = 5 from G = 4 | 4 | 68.2% | 67.3% | 84.9% | 0.035 |

What this says. The lower stage gives the right move on 74 to 85% of the states play reaches, which is about the same as the bag rule (83% of reached decisions). For k = 2 and 3 at G = 5, the value moves by less than 0.001 along play. So the shifted table is a good guess of the value and a fair rule for the move, but it is not exact. Used as the rule in rule plus exceptions, it would leave about a fifth of the reached states as exceptions, like every other rule here. One solved stage does not serve the next scale exactly. Its exceptions would still need a table of their own.

Playing with shifted leaves (MINI_PLAY). The player searches 1 or 2 plies, then reads the lower stage's exact value through the partial shift k. Exits keep their exact value. Below is that player's exact value from the start, against exact 0.99899.

| pair | k | 1-ply | 2-ply |
|---|---|---|---|
| G = 4 from G = 3 | 1 | 0.888 | 0.956 |
| G = 4 from G = 3 | 2 | 0.934 (0.943 with dead leaves set to 0) | 0.973 (0.977) |
| G = 5 from G = 4 | 1 | 0.545 | 0.727 |
| G = 5 from G = 4 | 2 | 0.473 | 0.675 |
| G = 5 from G = 4 | 3 | 0.591 | 0.753 |

The bag rule played alone at G = 4 gets 0.945. So a value error of 0.0006 along exact play does not make a good player, and the loss grows from G = 4 to G = 5. The search leaves the exact path and goes where the shifted values are wrong. The cause is the merge of two tile levels. Under k = 2 a 2 and a 4 both become a 2, so the image has merges the real board lacks. A blocked board then looks open one stage lower.

A certified bound (the residual form of a bisimulation bound). With W the shifted table, e(s) = |TW(s) - W(s)| + the maximum over moves of the spawn average of e. It is solved in one backward pass, exits add 0, and |V - W| <= e holds at every state. The bound is vacuous here. From the start it gives 2.27 and 4.02 for G = 4 from G = 3 (k = 1, 2), and 2.40 and 5.41 for G = 5 from G = 4 (k = 2, 3). The actual errors are 0.0014, 0.0003, 0.0002 and 0.000001. Along play the bound is 1.4 to 3.4, against 0.0005 to 0.015 actual. The residual adds up over the 30 or so moves of the stage, while the true errors cancel. So the shift is not a theorem in this form. A tight certificate would need a coupling that tracks the cancellation, not a sum of residuals.

The gap shift (coordinator's idea, 2026-11-24). Per board, take j = the lowest level 2^j (j = 1 .. G-1) with no free tile, and move every tile above it one exponent lower. The tiles below j stay. No two levels merge, so the image has exactly the same merges and blocks. A board with every free level present has no image.

Under exact play:

| pair | visits with a gap | lower stage's move exact on them |
|---|---|---|
| G = 4 from G = 3 | 56.9% | 86.2% |
| G = 5 from G = 4 | 68.2% | 92.6% |

At G = 5, by the gap level:

| gap level | share of visits | lower move exact | mean value error |
|---|---|---|---|
| no free 2 | 0.7% | 87% | 0.0012 |
| no free 4 | 9.7% | 99.2% | 0.000002 |
| no free 8 | 24.8% | 97.4% | 0.0001 |
| no free 16 | 32.9% | 87.1% | 0.014 |

No free 16 is the case where only the chain moves down.

Play with gap leaves. A leaf reads the lower table through the gap shift where a gap exists, and the fallback elsewhere. Dead leaves are 0.

| pair | fallback | 1-ply | 2-ply |
|---|---|---|---|
| G = 4 from G = 3 | exact | 0.998858 | 0.998968 (exact 0.998986) |
| G = 4 from G = 3 | bag rule | 0.954 | 0.9958 |
| G = 5 from G = 4 | exact | 0.995692 | 0.998289 (exact 0.998988) |
| G = 5 from G = 4 | bag rule | 0.798 | |
| G = 5, chained (G = 3 full, G = 4 and G = 5 no-gap) | exact | | 0.998385 |
| G = 5, no-gap states kept for 99% of their visit mass, bag below | | | 0.996319 |
| G = 5, kept for 99.9%, bag below | | | 0.997783 |
| G = 5, kept for 99.99%, bag below | | | 0.998035 |
| G = 5, chained and kept for 99.9%, bag below | | | 0.997665 |
| G = 5 and G = 4 both cut by reach (G = 4 by the mass G = 5 exact play sends into it, self-solved W there, its own bag below), G = 3 full: 99% | | | 0.997615 |
| the same at 99.9% | | | 0.998526 |
| the same at 99.99% | | | 0.998640 |
| the same at 99.99%, G = 5 kept states self-solved too | | | 0.998622 |

The chain stores 0.7M + 14.7M + 132.4M = 147.8M states, against 195.3M. The 99% cut stores 1.21M no-gap G = 5 states plus the 16.8M of G = 4, about 18M states, 10.8 times fewer, and loses 0.0027. Exact play reaches 13.4M of the 132.4M no-gap G = 5 states. The 99.9% cut keeps 2.62M of them and the 99.99% cut keeps 4.21M. With G = 4 stored in full (16.8M) the stores are 19.4M and 21.0M states, 10.1 and 9.3 times fewer than 195.3M; chained with the 99.9% cut the store is 2.62M + 14.7M + 0.7M = 18.0M. The 99.99% cut plays within 0.00095 of exact. The bag alone below every no-gap leaf plays 0.957 at 2-ply, so the cut is what carries the value. The full lower stage is now most of the store, so the lower stage is the next one to prune. Cutting both stages gives the end-to-end store. At 99% it is 1.21M + 0.34M + 0.71M = 2.26M states, 86 times fewer than 195.3M, and plays 0.00137 under exact. At 99.9% it is 2.62M + 0.64M + 0.71M = 3.97M, 49 times fewer, 0.00046 under. At 99.99% it is 4.21M + 0.92M + 0.71M = 5.84M, 33 times fewer, 0.00035 under, and 0.00037 under with every stored value self-solved. The two bags add at most 0.29M classes. The G = 3 stage can be cut the same way, by the mass that reaches it through two shifts, with its own bag below. It shrinks from 708,588 states to 19k to 40k at no cost: at 99% the store is 1.21M + 0.34M + 0.02M = 1.57M states, 124 times fewer, 2-ply 0.997526; at 99.9% it is 2.62M + 0.64M + 0.03M = 3.30M, 59 times fewer, 0.998520; at 99.99% it is 4.21M + 0.92M + 0.04M = 5.17M, 38 times fewer, 0.998636 (exact 0.998988). The bags then hold 28,520 and 4,860 classes. The cut lower stage plays better than the full one did (0.997615 against 0.996319 at 99%), because the bag below the G = 4 cut is less optimistic than the shifted exact value on boards exact play never sends there. So 2-ply over chained gap-shifted values plays within 0.0006 of exact. This is the first shift that serves the next scale for play.

The multi-scale solve (minitail MINI_SELF). The stored no-gap values need not be exact. They can be solved backward with every gap child read one scale lower, so the whole chain is built from G = 3 up with no exact solve above it. Call those values W. Measured on the ladder, 2-ply play over W:

| stage | mean abs(W - V) on no-gap states | start value W (exact V) | 2-ply over W | 2-ply over exact no-gap values |
|---|---|---|---|---|
| G = 4, W over exact G = 3 | 0.00021 | 0.999201 (0.998986) | 0.998967 | 0.998968 |
| G = 5, W over exact G = 4 | 0.00145 | 0.999233 (0.998988) | 0.998159 | 0.998289 |
| G = 5, W over G = 4 W over exact G = 3 | 0.00147 | 0.999201 (0.998988) | 0.998267 | 0.998385 |

W runs above V, because the shifted image is a slightly easier board, and a few states reach an error of 1. The cut lower stage points at where that optimism lives. Below the G = 4 cut, on images exact play never sends there, the bag played better than the shifted values themselves (0.997615 against 0.996319 at the 99% cut). So the shifted value is too high mostly on boards that real play does not reach, and a pessimistic bias on unreached gap children is the natural correction for the full chain. The errors do not add up from one scale to the next: the full chain loses 0.00012 against the chain on exact values and plays within 0.00072 of exact.

The multi-scale solve on a real design (blkms, 2026-11-24). uni8q's 956 arrangements lowered four exponents: G = 4 over G = 3, target 2048, two 64s count as won, tile sums 1792 to 2120, 593M states, W solved over the 490.7M no-gap states and compared with the exact solve of every state. Mean |W - V| on no-gap states is 0.0124, 1.47M states are off by more than 0.5, and the 1-ply move over W is exact on 98.0% of live states (92.9% where the exact moves differ). The shifted value of a gap state minus its exact value, by the gap level j and the tiles at level j - 1:

| j | j - 1 holds 0 | 1 | 2 | 3 or more |
|---|---|---|---|---|
| 1 (j - 1 = empty cells) | -0.004 | -0.011 | -0.022 | -0.078 |
| 2 | | -0.057 | -0.072 | -0.104 |
| 3 = G - 1 | | -0.267 | -0.271 | -0.251 |

On a listed design the shift is pessimistic, the opposite of the lab stage. The lowered list ends one level lower, so the image makes new chain tiles sooner: at j = G - 1 two 4s that make a free 8 on the real board make a chain 8 in the image, its arrangement is usually not listed, and the move is worth 0. The error is largest there and does not depend on the count at j - 1. Raising the half-sum cap of the lower scale (36 to 52) changed nothing on this design, because three-level free cells fill before the cap binds; on the union it does bind (7,088 kept boards of scale 1 lie above the default cap 96), so every scale of the union uses the cap 160. The fix this points at is to store the boards whose gap is next to the chain and shift only the gaps far below it. At union scale, storing every board with j >= G - d at its own level costs, at the 99.99% reach cut of the all-arrival closure: d = 0 (shift every gap) 3.40M boards, d = 1 4.19M, d = 2 5.30M, d = 3 6.70M, against 8.74M with no shift. Size no longer decides, so d is chosen by play value.

The d curve in the lab (G = 5 over exact G = 4, single shift, 2-ply, exact value 0.998988). Storing the boards with j >= G - d at G = 5 gives d = 0 (shift every gap) 0.998289 with 132.4M states stored there, d = 1 0.998227 (147.1M), d = 2 0.998985 (162.5M) and d = 3 0.998988 (178.5M). The costly shift in the lab is j = G - 2, and d = 2 is within 3e-6 of exact. d = 1 plays worse than d = 0 although it reads more exact values. Sibling bias does not explain that. Sibling bias means one move is read exactly and its sibling through the shift, so the shift's error decides the move. Along the player's own reach, the loss splits by how differently the moves of a decision are read (per move, the share of its spawn children whose value comes through the shift). At d = 0 the decisions whose moves differ by 0.75 or more in that share are 2.0 visits a game and carry 20.7% of the loss, which is 3.6 times the loss per visit of the others. At d = 1 they carry 6.1%. From d = 0 to d = 1 their loss falls by 0.000098, and the loss on decisions whose moves are read alike rises by 0.000162. So storing j = G - 1 removes most of the sibling bias, and the extra loss sits where every move is read the same way. This share is read at ply 1, while a 2-ply value comes from the ply-2 leaves. The leaf-level split and a test of the shift's mean error against its scatter (MINI_DEBIAS) are queued.

The shift's error on real union boards (sq/shifterr.py, 2026-11-24). A kept board at level L with a gap has its exact value at L. Its image is kept at L + 1 with its own exact value. Both exist for the near-chain boards that the d variants store, so the error can be read on reached boards, weighted by reach. Levels 3 to 4 (G = 5), d = 1 store, distance 1 (j = G - 1): the mean of image minus exact is -0.020, -0.063 and -0.097 for 1, 2 and 3 or more tiles at level j - 1. Levels 4 to 5 give -0.016, -0.117 and -0.199. At distance 2 (levels 3 to 4) the means are -0.004, -0.008 and -0.022. The image is above exact on only 1.5 to 4% of the mass at distance 1. The error is not a bias. It is a sparse one-sided tail. At levels 3 to 4, the boards with error under -0.5 are 4.2% of the mass and carry 87% of the error. Their image reads 0.08 on average, and their exact value is near 0.96. So removing the mean makes the reads worse (mean abs 0.037 against 0.020), and a mean correction does not apply at full scale. The lab stage, where the shift is optimistic, is a different mechanism. The failure shows in the read itself: an image under 0.5 marks 4.3% of the mass and 88% of the error, and the exact value there averages 0.96 (above 0.9 on 90% of that mass). At levels 4 to 5 the same cut marks 13% of the mass and 80% of the error. A read rule follows: a shifted value under t is a failed read, not a value. Store those boards, or let the search decide. The near-chain boards up to distance 3 all have exact values in keep9999v, so d = 3 (6.70M boards) costs nothing extra to try.

The top scale is different (sq/shifterr_L0.txt, 2026-11-25, after scale 1 landed). Levels 0 to 1, distance 1, one tile at level 6: image minus exact has mean +0.117 and sd 0.089, and the image is above exact on 97.9% of the mass. Distance 2 gives +0.117 (one tile at level 5) and +0.227 (two), and distance 3 gives +0.114, +0.130 and +0.147. So from L0 to L1 the shift is optimistic almost everywhere, by about 0.12. That is a bias, not a tail. Removing the mean leaves 0.037, 0.028 and 0.023 of mean abs error at distances 1, 2 and 3, against 0.124, 0.121 and 0.115 before. The one exception is two 128s at distance 1 (mass 0.015, mean -0.79). An image under 0.5 marks only 1.1% of the mass here, so the read rule of levels 3 to 5 catches little at the top. Two causes are likely, and neither is tested yet: the L1 stage has one free level fewer on the same 16 cells, and it was solved with the content cap 160 of L0 instead of its own 96. At full scale the gap shift therefore needs a per-distance mean correction at L0 to L1, while the deep levels need the failed-read rule.
 The 99.99% three-stage cut at d = 0 plays 0.998639 with 5.17M states.

The union design through the gap shift (blkud --gapcount; the counts match the solver's own state count). The union has 24,643 arrangements in 20 families and 221,511,074,646 states. Only 13,805,648,640 states (6.23%) have every free level from 2 to 128. The other 93.77% can be read one scale lower. Each lower scale is the same design with the chain halved and free tiles below half the size. The top's tile-sum cap carries down as S/2 plus a slack, because an image's tile sum is S/2 + T_low/2. The no-gap states per scale, at 8 bits a value:

| scale | free tiles below | no-gap states, slack 0 | slack 64 |
|---|---|---|---|
| 0 (the union) | 256 | 1.38e10 (6.2%) | 1.38e10 |
| 1 | 128 | 2.05e10 (16.7%) | 2.31e10 |
| 2 | 64 | 1.04e10 (34.2%) | 1.56e10 |
| 3 | 32 | 3.2e9 | 7.3e9 |
| 4 | 16 | 5.1e8 | 2.0e9 |
| 5 | 8 | 4e7 | 2.4e8 |
| chained store | | 4.8e10 states, 48 GB | 6.2e10 states, 62 GB |

Without the carried-down cap, the lower windows would reach free half-sum 160 and the chain would need 95 GB. The chained store fits the 76 GB free on the data disk before any compression. The solver that does this does not exist yet. blkud needs a ranking of the no-gap contents of a layer, gap children read one scale lower, and a bottom-up order over the scales. With the reach cut the store need not be solved in that order at all. Every scale is an ordinary exact solve of its own design, and only the kept boards are written. blkud now does this (--arrin FILE, the arrangement list as --arrout writes it; --keepout IN OUT, the exact value of each kept board; --bagout FILE, the mean value per arrangement and count of each free level over the no-gap states). The scale designs have 2.2e11, 1.0e11, 4.0e10, 1.3e10, 2.6e9 and 2.5e8 states (scales 0 to 5), with 16, 9, 4, 1.6, 0.5 and 0.1 GB of live layers, so each streams like the union itself. The six solves cost 1.7 union solves and write 3.40M kept values plus the bags.

How the ratio moves with size: a 3-row ladder (2026-11-24, 07:40). The same stage on 3 rows: the fixed row 0, the stub on row 1, row 2 free, 7 free cells, G = 4 to 9. The table size here counts only the classes the player looks up (the children of every legal move at every reached state) plus the exceptions.

| G | states | exact value | reached | exceptions, key 1 (share of reached) | looked-up classes, key 1 | full / table, key 1 | full / table, key 2 | full / exceptions, order rule |
|---|---|---|---|---|---|---|---|---|
| 4 | 65,032 | 0.984 | 25% | 3,718 (23%) | 371 | 16x | 9x | 16x |
| 5 | 304,436 | 0.951 | 20% | 17,373 (28%) | 981 | 17x | 10x | 16x |
| 6 | 1,059,424 | 0.693 | 15% | 43,161 (26%) | 2,125 | 23x | 13x | 20x |
| 7 | 3,004,372 | 0.124 | 9% | 65,912 (25%) | 3,968 | 43x | 24x | 37x |

G = 8 (0.00004) and G = 9 (0) are lost stages and say nothing. Two readings. First, the exceptions stay at 23 to 28% of the reached states at every size. Second, the ratio against the full table grows only because the reached share falls, from 25% to 9%. The bag-of-tiles key (key 1) is the best here, because its class table stays tiny (371 to 3,968 numbers). Key 2 leaves fewer exceptions but needs more classes than it saves. On 3 rows the stage gets harder as G grows, so this ladder mixes size and difficulty. The 4-row G = 5 run keeps the difficulty near 9.93 and is queued (math_1124_071900_1192262).

In-class tiebreaks, on key 2. Among moves within delta of the best class value, take the most empty cells (rule 21) or the first in the order Up, Right, Left, Down (rule 31). At delta 0 both leave the same exceptions as the plain class rule, because exact ties of class values do not occur. At delta 1e-3 they remove 0.2% of the exceptions at G = 5 and 6, and add 1 to 2% at G = 4, 12 to 14% at G = 7 and 38 to 50% at G = 8. So what A and data found does not combine with the class value here. The move order and most empties are already worse than the class value on the moves where the two differ.

The frozen stub compresses better. At exact agreement the order rule leaves 18,021 exceptions of 295,752 reached states (233 times the full table, 16 times the reached part). Its value alone is 0.513 against 0.590.

What this says. On a solved scaled stage the exact moves follow no short rule. Four simple rules and a ten-feature list agree with exact play on 77 to 85% of reached decisions. The rest are real losses, not ties: a tolerance of 1e-2 per move still leaves 8% of reached states as exceptions. The large factor is reach, 12 times, and Lemma 151 makes it exact: a table only needs the states its own player reaches. The best combination measured is reach plus a 42,240-class value plus 141,389 exceptions, about 92 times smaller than the full table and exact. Not measured yet: whether the exceptions grow slower than the table from G = 4 to G = 5 (the G = 5 run, math_1124_061959_557161, is queued and waits on the heavy-job order), and the exponent-shift test (idea 4), which needs the G = 5 table.

### 9.96 The row end after the 31744 drop: a spawn on r0c3 is permanent, the shape costs 6 to 27 points in the exact solve, and the Down is still the right move (Lean agent, 2026-11-25)

The question (coordinator 05:10, from tech A's failure study of the base trace c_a81d905e0877, 4,000 games from empty). 3,599 games reach the six-tile chain 16384 8192 4096 2048 1024 512. The shape at that arrival decides a lot. Shape 1 (2048 on the row end r0c3, 1024 512 on r1c0 r1c1) wins 85.4% of 3,414 games. Shape 2 (512 on r0c3, 1024 2048 on r1c1 r1c2) wins 76.0% of 125. Shape 3 (a 2 on r0c3, the 2048 on r2c3) wins 57.9% of 19. Cells are in the turn with the 16384 on cell 0 and the 8192 on cell 1.

Where the bad shapes come from (tech A, drop23.txt). In every shape 2 and shape 3 game the last 2048 was born on r0c3. The move that takes it off is always a Down at the 31744 stage: row 0 is 16384 8192 4096 2048, row 1 is 512 256 128 64 (99 of 120 games), column 3 holds a pair below the 2048, and the board has 0 or 1 empty cells. Up merges that pair and keeps the row. Down merges it too, but drops the 2048 and the tile under it one cell. After the Down, r0c3 is empty, and it is the only empty cell or one of two. So the spawn lands on the row end with probability 1 or 1/2. If it does not, the next Up puts the 2048 back.

What the trace shows after the arrival (sq/shp/shapes.py).
- Shape 2: in 27 of 30 losses the 512 is still on r0c3 at death. Losses come early, at a median tile sum of 32688, and 10% die under 32512, inside the 256 build. All 95 wins go through a late Down at a tile sum of about 32776 to 32790 that drops the 16384 to r1c0. Then the 512 comes down column 3 and the chain forms again in rows 1 and 2.
- Shape 3: r0c3 holds a 2 at all 19 arrivals. By 32512 the 2048 has climbed to r1c3 in 16 of 18 games, under the stub. Losses come late (median 32772) with the small chain built and the 2048 off its slot. The wins also need the late 16384 drop.
- Two 1024s still mean a win in shapes 1 and 2 (99.93% and 100%), but only in 11 of 12 shape-3 games.

Why the spawn is permanent (RowEnd.lean, core Lean, no sorry). Let row 0 be full with no two equal neighbours, as 16384 8192 4096 s is. A move left or right leaves the row as it is (`left_row`, `right_row`). A move up leaves each cell of the row as it is or doubles it, and it doubles only by merging with the first tile below it in its column (`up_row`). A spawn cannot land in a full row. So along any game of left, right and up moves and spawns that keeps the row full without a pair (that is, before the cascade into the row starts), each cell of row 0 holds its first tile times a power of two (`row_doubles`, `row_end_kept`). The stub s on r0c3 never leaves, never shrinks and is never replaced. The 2048 can come back only by merging into s after s has grown to 2048 in place, one doubling at a time, each doubling fed by an equal tile on r1c3. The 4096 on r0c2 can then be doubled only from r1c2, so the chain has to turn down at column 2. Shape 2 is that turn, with the 512 stranded on the row end. Only a Down frees the row end, and a Down also drops the 16384 unless column 0 is full. That is why every win from shapes 2 and 3 goes through the late corner drop.

The exact cost (blkud G 8 from 32512, the 134 arrangements that 150 random shape-1 games and all shape-2 and shape-3 games visit, 7.7e9 states, 375 s on 4 threads, probes on all 65,187 boards of these games in the table).
| arrival shape | games at 32512 | exact value at 32512 | win in play |
|---|---|---|---|
| 1 | 147 | 0.852 | 0.803 |
| 2 | 121 | 0.788 | 0.785 |
| 3 | 18 | 0.584 | 0.611 |
Exits are worth 0, so these are lower bounds in the world of the arrangements these games visit. The bound with exits worth 1 is 0.98 to 1.00 on this narrow list, too loose to use. The solve with one-move excursions of up to two chain tiles (1,005 arrangements, 7.0e10 states) is queued and says whether a wider world saves part of the gap.
Our play converts these values. The move loss of our play after 32512 (exact value minus the value of the move we played, summed over a game) is 0.004 a game for shape 1, 0.011 for shape 2 and 0.001 for shape 3. So the whole cost of the bad shapes is in the position, and it is set before 32512: about 6 points for shape 2 and 27 points for shape 3 against shape 1.

The rule I proposed failed in play. I proposed: at the 31744 stage, with row 0 = 16384 8192 4096 2048 and a pair in column 3 under the 2048, merge with Up, not Down. Tech A's fv6 (tech_1125_043936, 236 board-move rows on 101 distinct drop boards, K 96 paired) gives keep 49.42% against our Down 67.49%, keep minus Down -0.181 +- 0.003. No board favours the keep. By keep move: Left -0.061, Right -0.138, Up -0.334. k = 1 in every row. On the boards with no empty cell, the Down's merge makes the only hole. On the boards with one empty cell, the hole sits in column 3. So the spawn always lands on r0c3, and RowEnd.lean says the row end is then lost for good. Losing it is still better than keeping it on these boards. The drop boards are already squeezed: with a full board and a single column-3 pair, the keep moves leave a worse board than the Down does. So the Down is not the error. The 6 and 27 points are the price of reaching the drop board, and the place to look is the boards before it, where row 1 fills as 512 256 128 64 with no free cell. Tech A's fv7 (the flip: Down against our keep on 240 boards of the same fork where we kept) reads -0.481 +- 0.004 for the Down, with no board positive (row-2 maximum off column 3 -0.509, on it -0.460). So our search is right on both sides of the fork. It drops on the 1.5% of fork boards where the keep costs 0.18 and keeps on the rest, where the drop costs 0.48. No flat rule about the row end holds at this fork. RowEnd.lean describes what the drop costs, and the search already pays it only where it is cheaper.

### 9.97 Growing the arrangement list from real-root exits: one round cuts the weighted miss from 6.28% to 1.34%, and the holes are content-cap cuts (Lean agent, 2026-11-25)

The chained store holds six levels. Level L is the 32512 stage solved with every tile halved L times (G = 8 - L, target 15 - L, two tiles of 2^(10-L) count as won). A board with a gap is shifted to the next level and read there. Data's 2-ply read on the 8,738,303 real roots of 32512 (`opt3/roots32512_plain9999.bin`, data's 99.99% cut of the 32512 closure of real arrivals) found 15.4% of child reads with no value. That count gives the same weight to every root. I weight each read by root weight x spawn probability / empty cells instead (`src/bin/exitarr.rs`). On that measure the miss was 6.28% of the read mass, so most of the unweighted misses sit under roots that are almost never visited.

1. **The holes are content-cap cuts, and nothing else.** A bag class is a canonical arrangement and a count of each free level. Its content half-sum h is the sum over free levels of count x 2^(e-1), so h is a function of the key. The solver enumerates every content with h at or under the cap 2^(G-1) + 32 for every listed arrangement. A listed, in-window, gap-free class is therefore missing if and only if its h is over the cap. All four holes data sent are 1 to 4 over the cap. Measured hole mass: L1 0.0317% of the read mass, L2 0.0005%, the rest under 1e-8. The fix is a higher cap at L1. Cap 104 covers 99% of the L1 hole mass for 12.8% more states (1.18e11 against 1.045e11). The peak memory is unchanged (9.3 GB), because the peak layer (tile sum 16316) sits below the sums the cap touches.

2. **An exit at one level is an arrangement missing at that level.** The gap shift keeps the arrangement's form: chain tiles stay chain tiles and free tiles stay free. So each level can carry its own list. An arrangement moves from level L' to L by adding L' - L to every nonzero nibble.

3. **Round 1.** I added the 179 arrangements that carry 90% of the exit mass at L2 to L5 (24,643 to 24,822) and re-solved those four levels.

   | level | exit mass, round 0 | round 1 | states, round 1 |
   |---|---|---|---|
   | 0 | 0.240% | 0.240% (not re-solved) | 2.22e11 |
   | 1 | 0.688% | 0.688% (not re-solved) | 1.03e11 |
   | 2 | 1.391% | 0.078% | 4.18e10 (+4.5%) |
   | 3 | 1.924% | 0.146% | 1.39e10 (+3.2%) |
   | 4 | 1.82% | 0.145% | 2.66e9 (+2.2%) |
   | 5 | 0.18% | 0.012% | 2.54e8 (+1.5%) |

   Weighted miss: 6.28% to 1.34% of the read mass (exits 1.31%, holes 0.032%). Data's unweighted bag miss: 15.39% to 8.40%. Bag classes: 3,515,468 to 3,572,640. Kept boards are unchanged. The u16 code loss stays at 1.5e-9 a game. The exits spread out after the round: 90% of the L2 exit mass needed 49 arrangements in round 0 and needs 143 now.

4. **Bag classes have no usable bounds.** With `--bagmm` (per-class min and max) at L2, the width max - min has median 0.999, mean 0.76, and only 18.4% of classes have width 0. A class holds boards from lost to won, so only its mean is a usable read. A border bracket must come from the two solves (exits worth 0 and exits worth 1), not from the classes.

Round 2 is in `sq/grow/r2`. L1 gets its own 90% set (26 arrangements) and cap 104. L2 to L5 get 143, 273, 393 and 233 arrangements.

### 9.98 The 32512 squeeze is spawns, and its list bracket is empty (Lean agent, 2026-11-25)

The exact ledger (exitvis ledger2 on solve A, 12,000 traced games) has 9,660 arrivals at 32512 with an exact value. They win 85.47%, against an exact arrival value of 0.8574. The value is calibrated: band 0.8 reads 0.862 and wins 0.860.

1. **Moves cost almost nothing.** Move loss against exact play is 0.00121 a game: 0.03, 0.06 and 0.04 points at 32512, 32640 and 32768 and up. So 14.3 of the 14.5 points lost from the arrival are spawns inside the listed model.
2. **The bracket is empty.** Solve A with list exits worth 1 reads 0.9996 on the same arrivals. An exit is one move away on most boards, so that upper bound says nothing.
3. **The play cap is 0.3 points.** Under uni8q plus the network, data's closure of the real arrivals leaves the list with 0.33% of the mass per arrival. Exits that converted at 1 instead of 0 would be worth at most 0.3 points.
4. The other half of the question goes to the list-width slope: solve A on the list without the lightest 1% and 5% of closure mass, read on the same arrivals.

### 9.99 The frame at the real tightness is the row, and the last carry is set by the last spawns (Lean agent, 2026-11-26)

The lab is the 3 by 4 mini with all 186 chain or block shapes of the four big tiles E D C B, held fixed. MINI_CHAINWIN=1 counts a build only where the cascade can run. Without it, wins on shapes that are not chain paths inflated ED/CB at G=7 (0.840 against 0.747).

1. **Two spare cells (G=7, the real stage's tightness).** The edge row wins 0.782, DE/CB 0.750, ED/CB 0.747, the staircase 0.731 and ED/BC 0.678. From the row the exact player never changes shape. Squares held fixed are a trap at every G (0.46 to 0.48).
2. **One spare cell (G=8).** The order flips: row 0.125, DE/CB 0.389, ED/CB 0.373, staircase 0.330. A square keeps more moves that hold its shape on near-full boards (2.97 against 2.25 for the row). But from ED/CB at G=7 it loses 0.105 early, on boards where only Right and Down move anything.
3. **Our conversion level is the G=7 regime** (0.82 at 30720). So the row is the right frame for us. The record's square edge is not established: +0.05 +- 0.05 in cross-play, and selection does not favour the record.
4. **The last carry (row, G=7, 20,000 exact games).** A board at free sum 120 is lost exactly when it is full with no equal neighbours. The others win 0.76 to 0.88, set by the merges open on the full board. A lost carry is decided by the last one or two spawns: the value is 0.77 twenty moves before the death and 0.34 one move before.

### 9.100 What a list exit is worth, and how a re-solve may value it (Lean agent, 2026-11-26)

A table solved with exits worth 0 gives a mask that never allows an exit. The question was whether valuing exits higher would make a better mask.

1. **A flat exit value above the truth corrupts the table.** st12i re-solved with exits worth 0.99 widened the allowed set on 184 visits a game and lost 5.17 +- 0.86 points in play (architecture: -5.40 whole, -1.47 for the widened part alone, -2.52 for the rest). Its disjoint sets come up on only 0.245 visits a game, and games that visit them win 0.765 +- 0.009, against 0.756 for all games. So the loss sits in the widened sets. The overstated exit value flows back through every value above it.
2. **Real exit values are low (architecture's pools, 17,215 live games, one from each uni6x exit afterstate drawn over its occurrences).** Pooled, the win is 0.2415, against 0.82 for the list's own move. By 64-band of tile sum: 0.47 at 30720, falling to 0.34 by 30975; about 0.16 to 0.30 from 30976 to 31679; 0.10 and 0.08 at 31680 to 31807; 0.005 to 0.018 at 31808 to 31999; 0.04 to 0.30 at 32000 to 32639; 0.37 and 0.45 at 32640 to 32767; 0.92 from 32768. The se is 0.004 to 0.025.
3. **Networks do not rank exits.** Inside the window 30720 to 31743 (10,400 games, real win 0.262), here is how each valuer reads them:

   | valuer | mean | Brier | AUC |
   |---|---|---|---|
   | 64-band mean (leave one out) | 0.262 | 0.185 | 0.594 |
   | networks' x19x map | 0.118 | 0.227 | 0.578 |
   | raw x19x P | 0.030 | 0.244 | 0.579 |

   Inside a band the map's AUC is 0.551. The map was fitted on in-list play and does not carry over to exits. So the band table is the valuer, and a per-board network value adds nothing.
4. **The per-layer exit loop (blkud --exitval).** Before each tile sum s, the solver collects the distinct canonical exit afterstates of s, sorts them, values them, and reads each exit move's value back by binary search. A board missing from the set panics. The modes are flat:C, sums:FILE (a value per band of tile sum, no collection needed) and pipe:CMD (a valuer process gets u64 s, u64 n and n sorted boards, and answers n f32). On st12i from 28416 up (1.31e9 states), all three modes and --outv give the same value checksum, byte-identical masks and the same values on 20,000 probe boards. The collected count at 28416 (3,571,358) is exitcount's count. The per-board path costs 3 times the flat solve (collection 53 s, read-back 62 s, against 56 s). The sums path costs nothing.
5. The uni6x per-sum re-solve with these 33 bands is the exit arm (math_1126_033308). Its gates are the 72 slot-drop boards, lost7, cmpmask with the disjoint and widened counts, the live win at the boards where it admits an exit, and then architecture's pairtest.
6. **An exit worth its band mean can still be a move into death.** On st13c (target the 8192) the first per-sum mask picked R on 1_1609 and 2_1633. R is an exit afterstate with one empty cell where no spawn leaves a merge, so the game ends on the next spawn. On the st13c pool (6,812 live exits) exits with one-spawn survival 0 made the 8192 0.000 of the time (119 exits), partial ones 0.100 (10), the rest 0.571. On the uni6x pool (17,215) the same split reads 0.000 (369), 0.143 (28) and 0.247. The fix is sums1: an exit is worth its band's survivor value times surv1(b2), the exact one-spawn survival (p2 times a merge after a 2, plus p4 times a merge after a 4, and 1 with two empty cells or more). The survivor value of a band is its wins over the sum of surv1, so the pooled exit value is unchanged (4,158.0 wins on uni6x, 4,158.0 after).
7. **sums1 on st13c (30,662,776,631 states, 1,948 s, 2.99 GB peak).** Exits admitted by the mask: 62 boards and none dies on the next spawn (the first mask admitted 44, and 27 of them died). Tech A's gate boards: 6 of 7 value a safe move above the played one (2_1633 L 0.471 against D 0.100; 3_1411 U 0.577 against L 0.100). The seventh, 1_1609, is lost under both moves: D dies on a 2 at the next spawn (0.100), and U survives two spawns, then a 2 on the third ends the game (0.098). So the label "safe" there means safe for one spawn. The set changes on 23.9 visits a game (wider 23.4, narrower 0.36, disjoint 0.14). Games visiting the disjoint boards win 0.758 +- 0.012, all games 0.756.
8. The uni6x per-sum mask has the same flaw: 11 of its 29 admitted exit boards allow an exit that dies on the next spawn (12 of 30 visits). Its sums1 re-solve is math_1126_113135.
9. **sums1 on st12i (target the 4096, 41,821,550,806 states, 4,253 s, 1.71 GB peak).** The pool has 11,601 live exits with V 0.602, and its 158 exits with one-spawn survival 0 make the 4096 0.000 of the time. Exits admitted by the mask: 53 boards, none dying on the next spawn. Tech A's gate passes 8 of 9. On the ninth, 2_3943, the table prefers the played D (0.533) to U (0.490) and R (0.467). D leaves two empty cells, so it does not die on the next spawn. Tech A's horizon survival gives D 0.55 against 1.0 for U and R, so the two disagree on risk against upside, not on a dying move. The set changes on 41.7 visits a game (wider 40.9, narrower 0.62, disjoint 0.15), 4.4 times fewer than the flat 0.99 solve. Games visiting the disjoint boards win 0.740 +- 0.012, against 0.756.
10. **sums1 on st11k (target the 2048 made at home, an away 2048 at 0.5; 1.53e11 states, 6,856 s, 2.66 GB peak).** The exits are coded death, home or away from architecture's pool of 11,117 (homecheck agrees with blku's pattern rule on all of them), and the top bands are set by hand across the jump at 30784 (0.04, 0.43, 0.945). Exits admitted: 17 boards, none dying. Tech A's gate passes only 15 of 33. The 18 failures are boards the table values low under every move, mostly 0.1 or less. The common pattern is at tile sums 30720 to 30724: the played move makes the home 2048 if the next spawn is a 4 (0.100) and dies on a 2, while the safe move survives and then rarely completes the stage (0.054). The live games agree that these boards are lost. Of the 21 first st11k fires, both arms lost 19, the veto gained 2 and lost 0. The away weight is not the cause. In the pool, games from exits whose 2048 came at home won the 32768 0.514 of the time, away 0.203 and death 0.093, so 0.5 if anything favours away. The set changes on 7.6 visits a game (wider 7.4, narrower 0.19, disjoint 0.02).
11. **Where the flat st13c arm comes from.** Tech A replayed the 212 changed outcomes of the st13c sums1 pairtest (-0.01 +- 0.19, 106 gained, 106 lost). 209 first diverge where the widened set admits a move the old set excluded (105 gained, 104 lost), and none at a removed dying move. On the control paths, visits to disjoint sets fall in 40 gained and 23 lost games. So the widening is noise, and the disjoint fixes lean positive. dropstat merge builds the split masks (the new code only where it is narrower than live or disjoint from it, live elsewhere): st13c_nd1, and st11k_nd2, which also keeps live's no-advice states, so it stays at live's size.

### 9.101 The 32512 list is saturated outward (Lean agent, 2026-11-26)

Solve A (956 arrangements, sums 32512 to 32848) gives the exact arrival value 0.8579 on the 9,617 drop1 arrivals. Dropping 1% of its closure mass removes 910 arrangements and costs 0.049. The other direction adds nothing. Solve A plus the 125 arrangements that hold 90% of the closure reach of its exit moves (1,081 arrangements, 6.77e10 states, 2,078 s, 9.2 GB) gives 0.8580 on the same arrivals and 0.8575 against 0.8574 on its own 9,660. The ring's growth rate is 0.0001 for 90% of the outward reach, so the next ring (521, 99%) is not worth its 14 GB. The gap between the exact arrival value and the live win (0.855) is move loss 0.0011 a game and spawn terms. At this stage the list holds the value, and the open loss sits before the arrival.

### 9.102 A 1-ply search replaces most of a cut store (lab, Lean agent, 2026-11-26)

In the lab ladder (G = 5 over G = 4, the 99.99% reach cut, exact value 0.998988), a kept no-gap state can be dropped when a 1-ply search over the rest gives its value within t. Of the 5,949,396 kept no-gap states, t = 1e-4 drops 4,126,900 and stores 1,822,496, which is 3.3 times fewer. Then 2-ply play with shifted leaves reads 0.998540, against 0.998640 for the cut alone, and its move is exact on 90.96% of states. t = 1e-3 stores 1,245,418, which is 4.8 times fewer, and plays 0.998108 (90.12% exact moves). So the search is a rule that stands in for about 70% of the stored values at a cost of 1e-4. 9.95 shrank the table with rules fitted to it. This shrinks it with the search the player already runs.

### 9.103 On a live table the search reproduces the visits, not the table (Lean agent, 2026-11-26)

dropstat (src/bin/dropstat.rs) decodes a mask, searches every stored state with f94, and recompresses the mask with the reproduced states set to code 0. On st13c (every 16th family layer: 297 layers, 1.92e9 states, 5.62e8 stored, 29.2%):

| search | stored states where it plays an allowed move | mask bytes after the drop | advised live visits where it plays an allowed move |
|---|---|---|---|
| 1-ply | 56.9% | 1.06 times smaller | 94.1% |
| 2-ply | 63.6% | 1.16 times smaller | 95.2% |
| 3-ply (1 state in 64) | 66.7% | not measured | 96.1% |

The live visits are 5.52M advised visits in 12,000 traced games from empty (460 a game, on 2.74M distinct boards). The live player picks among the allowed moves with 2-ply, so 2-ply equals its move on exactly the 95.2% where 2-ply's own choice is allowed.

1. Over the whole table the search is a poor rule. It misses a third of the stored states, and its misses are scattered. Dropping its hits breaks the long runs of stored states, so the bitmap of stored states triples (33 MB to 90 MB) while the codes fall from 127 MB to 48 MB. The mask already spends 2.3 bits a stored state, so 1.16 times is all the drop gains.
2. Along real play the search is a good rule. The table overrides 2-ply on only 4.8% of its advised visits, about 22 visits a game. Single-move codes are where the search fails most (L 47%, R 39% at 2-ply). Codes allowing three moves are reproduced 97% to 99.9% of the time.
3. So the compression that keeps the moves is reach first, then the search. Store only the states that real play reaches with some mass, and among those only the ones where 2-ply plays a move the table forbids. The size of that set needs the reach closure of st13c from real arrivals. The traces alone see each board about twice (5.52M visits on 2.74M boards), so they do not cover the reach of new games.

## 11. The technique book (a player made of techniques only: `src/bin/rails.rs`, started 2026-11-17)

No network, no table, no tree search. Each technique is a recogniser and a plan. Versions add them one at a time;
the numbers are the share of 4,000 games from an empty board that reach the 2048 and the 4096.

| technique | when it applies | what to play | effect |
|---|---|---|---|
| 0 the rails | always | up and left are free; right only if the top row stays; down only when nothing else moves; keep the most tile mass in order along the chain | 10%, 0 |
| 1 the forced move | always | prefer the move after which no new tile can take away every rail move | 24%, 0 |
| 2 the sorted register | always | no tile to the right of a smaller one in its row, none under a smaller one | 27%, 0.2% |
| 4 the snake | always | the second row runs back under the top row, its large end under the end of the top row | 39%, 1.9% |
| 5 an answer to every new tile | always | judge a move by the board after the new tile and the best reply on the rails | 66%, 11% |
| 8 the large end at the turn | the second row holds tiles | the cell under the end of the top row holds the largest tile of the second row: two equal tiles of that row are merged toward the turn or lifted into the top row, never away (`2 4 32 32` to the left gives `2 4 64 .`: lost) | 73%, 19% |
| 10 the drop combination | a full board, the second row locked in disorder, the twin of the top row's end one cell away below | down (the end of the top row drops beside its twin), left (the pair merges under its own twin), up (the carry enters the top row): `11 10 8 7 / 4 6 7 6` becomes `11 10 9` | 73%, 25% |

Tried and left out, with what happened:

- A ban on right unless the two upper rows stay (the valve as a ban): 2.5% reach the 2048. A ban on left moving
  the second row: 9%. Bans starve the player of moves and the top row then breaks by force.
- A penalty for a small tile on the entry cell (technique 6): no gain. A penalty for a tile locked behind a
  smaller one in the upper rows (7): +2 on the 4096 at a low weight in v7, nothing in v10. A penalty for an
  inverted turn (9): loses 2 to 7 points on the 4096. The second row packed against the turn (11): loses.
- The combination allowed on every board: the 2048 falls to 36% (a line that ignores the new tiles is too hopeful).
- Looking two or three new tiles ahead with the same techniques: the 2048 in 83%, the 4096 in 24%, the 8192
  never. Calculation does not replace a missing technique.

How the techniques were found:

- By watching the player derail (`--watch`): the move before the order of the upper rows first breaks.
- By a coach (`--coach`): the network marks the player's worst moves and shows its own. The 30 worst marks of v8
  were one picture, the missing drop.
- By the master's games (`--imitate`): its second row is a snake in the middle game; with both upper rows locked
  (62% of its moves) it plays left, right and up in equal shares and down in 1%.

What the deaths of v10 say (8,000 games): the order of the snake is already broken inside the top row in 51% of
the last boards and inside the second row in 49%, never lower. Three ways the top row is lost for good:

- A large tile lifted into the top row behind a small one: `10 8 2 . / 3 2 3 7`, up, `10 8 2 7`.
- The packed staircase: `11 6 1 . / 2 1 . . / 1 . . .` has no rail move; the forced slide gives `. 11 6 1` and a new
  tile may take the corner.
- After a carry in the top row two cells open at its end. In a snake the second row runs the other way, so
  lifting two tiles at once puts them in the top row in the wrong order. The master's late formation has the
  second row parallel to the first (1024 under 16384), where a lift keeps the order. Which rails to use when is
  the next thing to read from the master.

Added the same afternoon. The boards on which the top row is lost for good (`rails --wfatal`):

- The packed staircase: `10 7 6 . / 3 2 1 . / 2 1 . . / . . . .`. End cell of the top row open, every row packed left,
  no pair. Only right and down move, and both move the corner's row.
- The lift behind a small tile when up is the only rail move: `10 9 2 . / 3 5 3 9 / 2 1 4 . / 2 1 . .`.
- The row lock: `11 9 8 7 / 4 5 2 6 / 1 4 1 2 / . . . .`. Three full rows with no pair over an empty bottom row. Down is
  the only move; the formation drops one row and the new tile lands in the top row for certain.

Tried against them and not kept: a wall (full left column, down as a rail move), the second row packed against the
turn at a high weight (forced deaths fall from 22% to 11%, bad lifts rise from 35% to 52%), the reversible slide
of the top row.

Calculation, kept apart from the techniques: with an answer prepared two new tiles ahead the same book reaches
the 2048 in 87%, the 4096 in 45% and the 8192 in 0.75% (one tile ahead: 73%, 26%, 0.1%).

Where the rule player stands at the end of 2026-11-17 and what its wall is. Best book: techniques 0, 1, 2, 4, 5, 8, 10
and 13 (no lift of a tile into the top row behind a smaller one). With an answer prepared two new tiles ahead: the
2048 in 87%, the 4096 in 45%, the 8192 in 0.7%.

- The 8192 is made from a 4096 in 1.7% of the games, the 4096 from a 2048 in 52%. An 8192 leaves three spare cells,
  a 4096 four; the player wastes about two.
- The games die at the carry: half of the games that fail to make the 4096 end with a tile sum of 4,048 or more.
  Every tile of the chain is on the board and the cascade cannot run because the chain is out of order.
- Rules that protect one place move the deaths to another: with technique 13 the fatal lifts fall from 37% to 27%
  of the lost games and the tiles reached do not change.
- Bans always lose (the player runs out of moves). Prices on single features rarely gain. What gained each time
  was a way of looking further at what the move leads to: an answer to the new tile (5), the three-move drop (10),
  two tiles ahead.

Twenty ideas were measured and left out today; the journal of 2026-11-17 lists each with its number.

### 11.6 The worth of things across the stages (2026-11-17 evening)

Three corrections of worth, each measured on 8,000 games with two tiles ahead. Level before them: the 2048 in 87%,
the 4096 in 45%, the 8192 in 0.7%.

| technique | what the player now believes | 2048 | 4096 | 8192 |
|---|---|---|---|---|
| 14. An empty cell has a fixed worth | 8 points per empty cell at every stage (before: 1/64 of the largest tile, so the worth grew with the game and the player paid for room with order) | 88.6% | 55.5% | 4.3% |
| 15. Order is worth twice as much | mass out of order along the snake costs 0.5 of itself (before 0.25) | 88.0% | 55.6% | 5.6% |
| 16. The drop is trusted more | the three-move drop counts for 0.9 of its end value (before 0.8; at 1.0 the player collapses to 64%, 36%, 3.5%) | 87.9% | 57.8% | 6.4% (15 and 16 together, fresh games) |

Why 14 works: early in the game a cell is worth much against tiles of 2 to 64. With a 4096 on the board the same
cell was priced at 64 points, more than a 32 standing out of order, so the player merged for room and scrambled the
chain. The deaths at the carry (every tile present, chain out of order) were this.

**Looking further, again.** With the same book and three new tiles ahead (2,000 games): the 2048 in 92.3%, the
4096 in 70.5%, the 8192 in 15.3%. Looking two tiles ahead only on crowded boards loses at every threshold
(at 8 empty cells or fewer: 56.4% and 5.8%; at 4 or fewer: 43.8% and 2.2%): the second tile matters on open boards too.

Left out on the new base as well: the reopening, close the turn at once, the register price, the inverted-turn
price, a larger or smaller twin bonus, the drop with one empty cell.

### 11.7 The staircase (technique 34, 2026-11-17 night)

Read from the master's boards right after a carry (`4096 128 64 16 / 16 64 32 8`, `4096 256 128 32 / 8 64 32 8`): while
the tail of the top row is small, each tile of the second row stands one size under the tile above it. Such a tile is a
feeder: when it doubles it merges up, the top row stays full, and no cell of the top row opens. With a mature top row
the master stands in the plain snake again.

In the book: a second-row tile exactly one size under the tile above it counts half of its mass. Two tiles ahead: the
4096 from 57.9% to 59.9% (8,000 games). Three tiles ahead: the 4096 from 69.0% to 70.2%, the 8192 from 13.6% to 14.8%
(4,000 games). At a full mass and above the player collapses: it builds feeders in place of the chain.

Background (same evening): the master merges along its full top row 4.0 times per 1,000 moves, our player 17.1 times.
The master grows its top row from below. A price on the open top-row cell did not teach the player that (no gain at
any level); the staircase term does a part of it.

### 11.8 Monotone lines (version 30, 2026-11-18): a book without a formation

After a day of grafting pieces of the master's play onto the snake book (one gain, the staircase; a dozen losses),
the evaluation was replaced by the one of the strongest published rule player (Robert Xiao's 2048 AI, 2014),
written from its description:

- every row and every column is a line;
- a line scores for empty cells and for equal neighbours ready to merge;
- it loses for its tiles being out of order in both directions (the cheaper direction is charged, on exponent^4),
  and for holding large exponents (exponent^3.5), so every merge of large tiles pays;
- a dead board is worth nothing, a live board a large offset per line plus its lines.

No corner, no rails, no path. The snake, the parallel rows and the staircase are all lines in order, and a large
tile that leaves the corner is not a catastrophe. Every legal move is a candidate. Same look-ahead and cache.

| 2,000 games | 2048 | 4096 | 8192 | 16384 |
|---|---|---|---|---|
| snake book, three tiles ahead | 93% | 72% | 15.5% | 0.05% |
| monotone lines, three tiles ahead | 98.1% | 85.7% | 39.5% | 1.15% |
| snake book, four tiles ahead | 92.8% | 73.0% | 21.5% | 0.25% |
| monotone lines, four tiles ahead | 98.8% | 93.4% | 66.3% | 10.85% |

What the snake book taught that still stands: an empty cell has a fixed worth; order matters more than room; the
master grows its large line from below; depth turns order into the next tile. What it got wrong: fixing one corner
and one path, and counting nothing for a chain that is not on that path.

### 11.9 The chain inside the lines (technique 39, 2026-11-18)

Version 30 died as a wedge: every row and column in order, ten or more different tiles, no two neighbours that can
meet (`4096 1024 128 4 / 512 256 64 8 / 128 64 32 4`). Order is not enough; the snake book knew that neighbours must be
one merge apart, and nothing else.

In the book: inside every line, each step of size between two tiles that touch costs a fixed price. Three tiles ahead,
3,000 games per price:

| price per step | 2048 | 4096 | 8192 | 16384 |
|---|---|---|---|---|
| 0 (plain lines) | 97.9% | 86.0% | 40.1% | 0.9% |
| 300 | 98.6% | 90.1% | 49.1% | 1.7% |
| 1000 | 98.2% | 91.5% | 52.1% | 2.5% |
| 2000 | 98.5% | 89.5% | 49.7% | 1.8% |

A bonus for a neighbour exactly twice the size (the staircase idea in this book) did not gain. The price does the
work: it pulls tiles of near size together everywhere on the board, whatever the formation.

### 11.10 Looking deep along the probable lines (the cutoff, 2026-11-18)

An exact look-ahead spends most of its work on lines that will almost never happen (a 4 after a 4 after a 4). The
strongest hand-made players stop a line when its probability falls under a threshold and look much deeper along the
rest. With the hand-set tables of 11.8 and 11.9 (2,000 games unless said):

| look-ahead | 4096 | 8192 | 16384 | 32768 | cost |
|---|---|---|---|---|---|
| exact, four tiles | 97.1% | 75.3% | 16.5% | 0 | 0.59 ms per move |
| exact, five tiles (1,000 games) | 97.2% | 82.1% | 30.5% | 0 | 4.1 ms |
| five tiles, lines under 1 in 100 stopped | 98.4% | 87.9% | 40.4% | 0.5% | 0.26 ms |
| six tiles, 1 in 100 | 98.8% | 91.7% | 52.2% | 1.45% | 0.36 ms |
| five tiles, 1 in 1,000 (500 games) | 99.0% | 94.2% | 60.2% | 2.4% | 2.0 ms |

The first 32768s of the rule player came from this. It is a technique of calculation: where to look, not what to
think of a board.

### 11.11 Learned shapes (2026-11-18, with the networks agent)

The line table of 11.8 can be learned from play instead of set by hand, and other small shapes can be read the same
way: every placement of a 4-cell shape (lines, 2x2 squares, L, T, S) shares one table of 65,536 numbers per stage
of the game. Learned by temporal differences on 1-ply games, read by the same look-ahead:

- five shapes, four stages, three tiles ahead: the 4096 in 99.7%, the 8192 in 96%, the 16384 in 16% (hand-set at
  three tiles: 93%, 57%, 3%);
- restarts of the learning games from the rule player's own late boards: 97.4%, 88.7%, 33.3%;
- more 1-ply learning makes the tables worse for the look-ahead after the 8192, a fourth tile adds almost nothing,
  more boards or steps in the last stage add nothing: what 4-cell shapes hold is the limit there;
- two 5-cell shapes in the last stage only: the 16384 from 24% to about 50% at two tiles ahead (first readings).

For scale: the big network alone (eight 6-cell shapes, 5.6 GB) reaches the 8192 in 99.4%, the 16384 in 97% and the
32768 in about 65%, at half the time per game.

### 11.12 Chains of techniques (the user's point, 2026-11-18)

Testing one technique against a fixed base and dropping it when it loses cannot see techniques that only work
together. In this book: the chain price changed the best order weight (47 to 31, worth 7 points on the 8192); two
ideas that lost gained once the empty cell was priced right; the chain idea lost on the snake book and gained on the
lines; the 32768 came from four things together (lines in both directions, the chain price, the lighter order
weight, the cutoff), none of which makes one alone. From 2026-11-18 additions are tested in combinations
(runs/rails_combo.py: random subsets, single effects and pairs fitted, the best sets confirmed on fresh games).

### 11.13 Stages by tile sum and volume (2026-11-18 evening, with the networks and speed agents)

What took the learned tables from a 32768 in 1% of games to 40% in one day, each step measured:

- "A 16384 is on the board" is several different games (build the 8192 beside it, then the 4096, and so on). One
  set of tables per stretch of tile sum (cuts at 24576, 28672, 30720, 31744 and finer near the end), with two 5-cell
  shapes there. A stage of its own for the 16384 without these cuts made no 32768 at all.
- Learning games that start from boards of that stretch, taken from players that reach it.
- Volume: the same nine-stage layout read 13.7% for the 32768 from 16384 boards after 4.3 million learning games
  and 19.3% after 14.3 million. A plateau announced after five short rounds was wrong.
- The same recipe one stage earlier (the 8192 stage cut at 10240, 12288, 14336, 15360): the 16384 from boards with an
  8192 went from 58% to 91% at six tiles with the cutoff.

From an empty board at six tiles with the cutoff at 1 in 100 (500 games): the 8192 in 96.6%, the 16384 in 88.6%,
the 32768 in 40.4%, with 130 MB of tables. The big network alone: 97% and 70% with 5.6 GB.

What did not work on the way: teaching the tables the big network's values (two forms), learning games played two
tiles ahead, a 6-cell rectangle, 5-cell shapes in the 4096 stage, and more 1-ply learning from an empty board (it
raises the 8192 and destroys the 16384 under look-ahead).

### 11.14 What plays where: the first combination test (2026-11-19 night)

The whole player has three movers: the exact tables where one answers, the big network's 3-ply search elsewhere, and
now a candidate third, the small learned tables with their deep look-ahead.

- On boards of the hand-set player the small tables' move, wherever no exact table answers, gained 4.4 points
  (300 games, error 2.2). On the whole player's own boards the same option gave -0.29 (1,000 pairs, error 1.35).
  The first number measured the network playing arrangements it never makes, not a better mover.
- The exact tables answer 20 to 30% of the moves between the 16384 and a tile sum of about 27,000, and 85 to
  99.9% after. So a third mover has room only in the middle stretch and in the last moves from 32,640.
- A judge that costs seconds: on boards where two movers differ, the share of boards where an exact table allows
  each one's move. By it the network is ahead of the small tables everywhere except in the last stage from 31,744
  (small tables 70.5%, network 53.1%), where the exact tables already play.
- Rule drawn from it: test a mover on the boards of the player it will sit in, and with the judge before any
  play test.

### 11.15 The squeeze before a carry, and why movers do not mix (2026-11-19 night)

- Games of the small-table player die in the squeeze before a carry. Between the 16384 and the 32768, by eighth of
  each band of tile sum, deaths per 1,000 moves: 0.17, 0.44, 0.41 and 3.99 in the last eighth of the four bands
  against 0 to 0.2 in the calm middle of the first three. A stage of its own just before and just after every carry
  took the share of games lost in a squeeze from 14 to 22% down to 8 to 10%; the same recipe in the 8192 stage and in
  the 4096 stage gave 79.9 to 83.2% and 81.6 to 96.5% at two tiles.
- Depth counts more than the cutoff. From 16384 boards (200 start boards, same boards in each arm): six tiles with
  the cutoff at 1 in 100: 46.8%; six tiles at 3 in 100: 43.3% for 0.26 of the cost; four tiles at 1 in 100: 37.3%
  for 0.34 of the cost.
- Movers do not mix. The small tables' move inside the whole player: +4.4 on the hand-set player's boards, -0.29 on
  the whole player's own. The small tables' move in the network's last stage: -4.1 (small tables alone on the
  network's boards from 31,744: 69.5%; the network: 74.6%). A count of how often the exact tables allow a move put
  the small tables ahead and predicted the wrong sign: it does not price the moves that are not allowed.
- The whole player loses on its exact tables' forced moves (54% of its losses at a tile sum of 32,640 or more, a
  single allowed move on 72 to 89% of those boards). Its limit is what the tables were solved for.

### 11.16 The look-ahead on the learned tables: what was measured and closed (2026-11-19)

On the forty-stage tables (200 common boards from the 16384 pool, or one band alone from common boards, paired):

- Cheaper look-ahead in the calm middle of a band: half the cost, but 5 points fewer boards arrive at 31,744. The
  middle is calm in deaths and still decides the squeeze that follows.
- Eight tiles in the last quarter before a carry: -0.6, +0.3, +0.2 in the three bands before 31,744 (errors 0.6 to
  1.3). Nothing. Eight tiles through a whole band: +1.3, +1.7, -0.4 at 2.2 to 3 times the cost. In the last band
  on the thirty-two stages: -0.4.
- No probability cut on boards with at most one empty cell: +1.4 with an error of 2.2 at 1.74 times the cost, and
  the deaths before the carries unchanged. The cut does not hide the accident of the main line leaving the edge.
- On the weaker twenty-two-stage table eight tiles gave +5.6. Depth repairs a weak table and adds little to a
  better one: the stage and capacity changes of the night took what depth was buying.
- Finding: the deaths of a squeeze are prepared earlier in the band, before the board is tight.

Setting kept: six tiles with the cutoff at 1 in 100.

Reading rule learned the same day: one seed of 500 games has an error of 2.2 points. The table of record read
61.0, 55.6 and 52.8 on three plain seeds (57.6% over 1,000 games) and 57.2 in a staged reading. Quote the pool.

Added at midnight: schedule D (eight tiles near the carries, six with 3e-2 in the middle) read +2.1 +- 2.1 on 200 boards
and -3.2 on the network's 500 boards at 16384 (pooled +0.4 +- 1.7). No cut on tight boards read +0.4 there (pooled
+1.0 +- 1.8 at 1.74 times the cost). Both closed.

### 11.17 The table-free player: the network with a depth rule (2026-11-19 evening)

The network f94 plays a 3-ply expectimax: the player's move, the new tile, the player's move, then the value. A depth
rule plays deeper where the board is tight. The search cuts a chance branch to one ply when its probability is below
`--cprob`. Rungs, from the 16384 boards of the network (paired, luck-adjusted, about 1,000 games a seed):

- The rule of the morning (5-ply at two or fewer empty cells, cut 0.2): +2.4 over plain.
- At cut 0.2 the deeper rungs played the same games byte for byte. The cut sends nearly every branch past the first
  new tile to one ply, so the depth labels meant nothing. The cut was the real setting.
- Rung 3 (4-ply everywhere, 5-ply at two or fewer empty cells) by cut: 0.2 70.04, 0.1 70.34, 0.05 70.90 (seed 3).
  At 0.05 over three seeds: +3.71 +- 0.30 over plain, +1.22 +- 0.31 over the morning rule.
- Rung 4 (6-ply at zero or one empty cell on top): +0.15 +- 0.57 over rung 3 at 1.5 times the cost. The climb stops.

From an empty board, rung 3 at cut 0.05: 69.31, 69.31, 69.05 on three seeds: **69.2% +- 0.3, plus 4.4 +- 0.4 over the
plain network** (65.55, 64.38, 64.43). It gains on both sides of 31744: 87.2 to 89.8% arrive there (seed 4), and 74.1
to 76.8% of the arrivals win. Cost 1.43 s a whole game on the GPU flight with two cores.

Inside the whole player the rule adds nothing in the last band (-0.15 +- 0.56 from its 3,686 arrival boards at
31744): the exact tables choose 1.66 of the 1.74 million moves there. From an empty board, three seeds:
76.48 +- 0.36 against 74.84 +- 0.40, +1.64 +- 0.54 luck-adjusted (plain count +0.88 +- 0.70), all of it before 31744
(arrival 91.1 to 92.3%). The rule enters the player's configuration. Correction at 04:00: over six seeds the luck-adjusted
gain is +1.49 +- 0.38 but the plain paired count +0.39 +- 0.49; the adjustment barely cuts the error on the
whole player and leaned the same way on five seeds, so the whole-player gain is quoted from the plain count:
unresolved. The table-free gain (+4.4) is not in question.

What it says: the network's errors are not in its values but in a look-ahead too short to see the squeeze. The
cheap chance branches (a 4 in a corner of a tight board) are where the deaths hide; cutting them at 0.2 removed the
very lines the deeper search needed. The small tables did not gain from the same change (11.16): their errors are
in the values, which depth does not repair once the stages are right.

### 11.18 The finished chain from 31744: freeze, depth, and where the losses come from (techniques agent, 2026-11-20)

Player: f94 at rung 3, table-free, from the 3,832 arrival boards at 31744 (`pl_31744.bin`), 1,000 paired games a seed,
luck-adjusted against the plain player (79.2% and 75.9% plain on seeds 7 and 8).

**The freeze (T1).** `--tfreeze FLOOR:MINLEN:SUM:MAXLEN:SUMHI:REL` in `src/bin/luck.rs`, with the search part in
`src/search.rs` (FREEZE). The four largest ranks, each once, each touching the last, the largest in a corner, are
frozen. A move that changes one of their cells without a merge of 256 points or more is not searched, at the root and
inside the look-ahead, unless no other move is legal. With the option off the bytes are the same.
- Frozen on every board: 54% against 83% (48 games). Up to move 455 of about 470 it plays the same moves at a sixth
  of the leaves. Then it loses in the final squeeze (tile sum 32640 and up). There, the moves that break the line
  carry value in the look-ahead, and in play too: the player wins games by sliding the 16384 out of its corner
  once every tile of the cascade is on the board.
- Frozen below 32640 only: -0.42 +- 0.22 at 0.22 of the cost. The freeze is a pruning rule for the search, nearly
  free in strength.
- Frozen below 32640 plus one ply (5, and 6 at two or fewer empty cells): +0.39 +- 0.24 over two seeds at 0.42 of the
  cost. Plus two plies: +0.24 +- 0.37 at 0.88 of the cost. Plus one ply at cut 0.02: +0.33 +- 0.36 at 0.92 (one seed).
- Deep end search, a second searcher of 6 plies at cut 0.02 from 32256 (`--tend 32256:6:0.02`): +0.65 +- 0.21 over
  two seeds at 3 times the cost. With the freeze below 32640 on top: +0.10 +- 0.36. The gains do not add.

From 31744 depth is worth about half a point, however it is bought. The freeze buys it at under half the cost.

**No wrong moves near the death.** 784 boards from the last 40 moves of the 81 lost games of the trace, every legal
move played on by the player itself 64 times (153,536 games). The played move averages 0.679, the best other move
0.536. Only 8 boards have a better move by more than two errors, which is what noise gives. The played move still
wins 78% of its rollouts 33 to 40 moves before the death (an average arrival wins 79%), 70% at 9 to 16, and 44% at 1
to 8. A lost game is an average game until about 16 moves before its end. It is lost to the new tiles of the last
squeeze, not to a wrong move a rule could name.

**Why the last squeeze is forced.** A board holds at least popcount(tile sum) tiles. Every game passes the sums 32760
to 32766, where at least 12 to 14 tiles are on the board. 60% of the losses come in the last 128 of tile sum (death
rate 13.3% of the games that enter it, against 20.3% from 31744).

**The final box is not a closed problem.** With the chain 16384..128 in two full lines, the other two lines are a
2x4 box where a 128 must form next to the chain's 128, with the moves along the box and toward the chain only (the
move away from the chain breaks it). An exact solve of that box (`tech_box/box.rs` in the scratchpad, analysis only)
gives 0.78 from a nearly empty box, but the player wins 91% of the games from such boards, and 82% even from boards
the box gives under 0.1. The real game escapes the box by breaking the chain when the cascade is near. So the
optimum of the box is not a ceiling, and the freeze must stay off there.

### 11.19 Where the gap to the record player sits, and what the formation is worth (2026-11-20 evening)

These are the findings of techniques agents A, B and D from 15:40 to 17:45. The details and the files are in the journal.

1. **The gap sits in the build steps of the last 3,000 of tile sum.** The table gives losses as a share of games with a 16384. Their depth d is our d+1 ply, so rung 3 sits between their d3 and d4.

   | Tile sum | Ours (rung 3) | Their d3 | Their d4 | Their d8 |
   |---|---|---|---|---|
   | Below 29696 | 3.8% | 20.2% | 8.0% | 1.6% |
   | 29696 to 32767 | 18.6% | 8.7% | 9.4% | 8.9% |

   Our middle game is better than theirs at equal depth. Our cascade (the final merges with all the material on the board) loses 7.89%, against their 7.90% at d8. Every death below 32768 comes while the next chain tile is being built. In 29696 to 31743 that is the 2048 and the 1024. In 31744 to 32767 it is the 512 down to the 64.

2. **The formations differ.** Ours always keeps the 4 largest tiles in a row (95 to 99% of stage entries), and from 24576 the 8 largest fill two full rows (94 to 98%). Theirs keeps the 4 largest as a 2x2 corner block (93% of their deaths) and grows the chain in pairs. Our player never plays a block: block boards are 0.1 to 0.2% of boards and appear only in passing during merges.

3. **What the block is worth, exactly.** The exact solver (tech_form/form.rs) reproduces their README numbers. With the same free tiles, the block beats our row:
   - +1.5 points at the 128 step (0.7983 against 0.7829 over 168 placements);
   - +1.25 points at the 256 step (0.9833 against 0.9708).

   So the block explains roughly 2.5 to 3 of the 9-point gap, counted before the cascade, which is longer in the block. The 512 to 2048 steps are too large to solve. Block-formation training is the test, approved by the user on 2026-11-20.

4. **Our build play inside the row is already right.** The exact model puts the best build cell where our player builds: 0.7583 at the 128 step and 0.710 at the 256 step. A tile off the row line walls in the free area, giving 0.04 or 0.00.

5. **The search already sees every board feature we tested.** None of these added information at equal search value:
   - the steering key at 32640;
   - room, rows 3 and 4, stranded tiles, feeder, build cell and chain-keeping moves at 17 fixed tile sums;
   - the corner-side 4096 in the edge phase.

   Inside a build step, the search value barely predicts a death until the last few hundred points (AUC 0.47 to 0.60). The deaths are decided by the spawns inside the step, unless a deeper search can avoid them, which is techniques agent C's screen.

6. **The 16384 must leave its corner.** In 100% of games the new 16384 moves to an edge cell from 16640 to 20480, and the next chain grows on both sides of it. Freezing the 16384 in its corner from 16384 to 24576 cost -12.78 +- 0.85 points from empty. That part of our middle game is a working tactic.

7. **Method traps found today.**
   - Rollouts with the same player only find one-step improvements.
   - Checkpoints taken at a fraction of a build step mislead, because a dying step is cut short.
   - A key that splits outcomes says nothing until it is checked at equal search value (steering key: 13 points raw, +0.1 +- 0.4 at equal value).

8. **Depth cannot rescue the build deaths (exact survival, agent D, 2026-11-20 18:20).** For the 62 deaths in the 2048 and 1024 builds, survive.rs gives the exact survival under best play over the next n = 4 to 10 tiles.
   - From 11 to 80 moves before death, rung 3's move survives as well as the safest move (gap 0.001 or less). In the last 5 moves the gap grows to 0.016 to 0.049 a move.
   - Best play itself sees nothing coming: 20 to 80 moves before death, its 10-tile failure risk is 0.07% or less. It passes 10% only 3 to 6 moves before death.
   - Agent C's ply-8 and ply-10 judges play rung 3's move at all 13 forced corner exits.
   - The record player's own late losses do not fall with depth either: 8.7% at d3, 9.4% at d4 and 8.9% at d8 of games with a 16384, from 29696 to 32767.

   So the late gap is the plan, meaning the formation and how room is kept, not search depth. The exact block gain at the 128 and 256 steps (+2.5 to +3) is the measured part. The 512 to 2048 steps are too large to solve.

### 11.20 The corner step-out (techniques agent A, 2026-11-21)

The question: in the 1024 build we lose 2.31% of steps, and the record player's d4 loses 1.38%. Is there a move our player refuses that theirs plays? The scripts and numbers are in the journal (2026-11-21, 01:00 to 07:00).

1. **Where the 1024 build dies.** 19 of our 43 deaths come after the loose sum passes 1024. At that point the tiles of the 1024 are all on the board, but the line does not close. That is 1.02 points, against 0.41 for d4, so the join is 0.61 of the 0.93 gap. No board feature tested separates dying steps from living ones in either player: open snake end, empty cells, snake share, snake length and builder distance were all tested.

2. **The rollouts that suggested a tactic.** Rung-3 rollouts from the 19 join deaths, scored on making the 1024, found two clear refusals: deaths 5 and 14, one move before the death. Each time the best move slides the 16384 one cell out of its corner into the gap at the end of its line. It wins 0.99 and 0.79, against 0.07 and 0.12 for the move played. Replaying the first move through runs/player.sh with one layer left out at a time named the refuser: the masked table uni8q, with uni6x giving the same advice when uni8q is left out. The search alone plays the step-out.

3. **Why the step-out fails anyway.** The gate --cornerum (networks agent: play the search's step-out when uni8q or uni6x keeps the corner) lost about 48 points over two seeds. Then the 291 boards where the gate fired were each rolled out 25 times per arm and scored on surviving a tile-sum gain of 400:

   | Arm | All 291 | 62 single (only the 16384 moves) | 229 shove (the 8192 or 4096 moves too) |
   |---|---|---|---|
   | (a) the table's move, then the whole player | 80.6% | 70.8% | 83.3% |
   | (b) the step-out, then the whole player | 22.9% | 26.6% | 21.9% |
   | (c) the step-out, then the search alone to the end of the build | 10.3% | 10.0% | 10.4% |

   (b) minus (a) is -57.7 +- 1.6 points, and (c) minus (a) is -70.3 +- 1.6. On death boards 5 and 14 the step-out also survives the +400 only 8% to 27% of the time. The step-out makes the 1024 but wrecks the board. The corner cell opens, a spawn lands in it, and the 16384 cannot come back. After that every later merge has to happen beside a 16384 that sits in the open. The table that refuses it is right on 4 boards out of 5. The two death boards were cases where both moves were already losing.

4. **Method trap.** A rollout end point that is nearer than the damage misjudges a move. Making the 1024 came within a few moves, but the cost of the open corner shows over the next hundred. The search's own value had the same blind spot: rung 3 preferred the step-out on all 291 boards. The tables carry knowledge the search horizon misses. A second trap: techroll first ran without the table rule of the networks (G2048_SUMSPLIT, G2048_TIGHT, G2048_TMAP from runs/player.conf), so its rung 3 was not the player's. Two of the four flagged errors vanished once the rule was set.

The step-out line is closed. The join gap stays unexplained. Most join deaths fall in the last one or two spawns, and that is consistent with section 11.19 point 8.

### 11.21 The record player's d8 move on our boards (techniques agent A, 2026-11-21)

The 2,000 boards come from our whole player (rung 4, r4_s30009 to r4_s30017), with tile sum 28672 to 31743, which covers the 2048 and 1024 builds. Their 2048b was asked for its d8 move through a board-file mode (MX_BOARDS, binary 2048b.v6, peak 0.55 GB private). Where the moves differ, each afterstate got 10 paired rollouts with our whole player after it, scored on surviving a tile-sum gain of 400.

1. **The moves differ on 61% of the boards** (1,226 of 2,000), and their search picked 1,999 of the 2,000 moves. Mean of their move minus ours over the 1,226 boards: -12.22 +- 0.70 points. Ours survives 99.6% of the time.

   | What their move does | Boards | Theirs minus ours |
   |---|---|---|
   | Moves the 16384 | 263 | -35.9 +- 1.9 |
   | Moves another chain tile (2048 or more) | 115 | -39.7 +- 2.8 |
   | Leaves the chain in place | 848 | -1.17 +- 0.28 |

2. **The chain-keeping differences.** Neither player plays down, away from the chain row. They swap among the three other moves:
   - Ours plays up, toward the chain row, on 37% of these boards, and theirs on 24%.
   - When ours goes up, theirs goes sideways.
   - When ours goes sideways, theirs goes the other way sideways (38% of the boards).
   - Merge sizes, empty cells after the move (3.17 against 3.08) and a monotone second row (82% against 78%) are close.
   - In the sampled boards, theirs more often packs the second row toward the builder side, under the tail. Ours packs toward the 16384.
   None of these moves gains under our continuation. Zero of the 848 boards showed a gain of 30 points or more.

3. **Reading.** A d8 move pays only inside d8's own line. On our row it either shoves the chain, which is the step-out of 11.20 again, or it picks another sideways order that our tables and frames do not follow. That costs about 1 point a move. Their gain against us comes from playing a different formation through the whole build. No single move of theirs transfers. The arm measures "their move, then us", not their plan, so it cannot price the plan.

### 11.22 The record player's block opening, and where a switch would have to start (techniques agent A, 2026-11-21)

Traces: the record player at depth 8 (mx_d8, 713 games with a 16384), agent B's mx_d3_a and mx_d4_a/b, and ours (r4_s30009 to r4_s30017). "Block" means the largest tile is in a corner and the 2x2 square at that corner holds the four largest tiles (block4). Scripts: tech_open/fa.py, fa2.py, fa3.py in the techniques scratchpad.

1. **The first block comes right after the arrival, but it is not yet the plan.** At depth 8 the first block after the 16384 arrival comes at a median tile sum of 16560 (p10 16482, p90 16958), a median 24 moves after the arrival. At depth 3 and 4 it comes at about 16500, 15 to 18 moves after. Every game forms one. At that sum the top 4 are the 16384 and three small tiles (256, 128, 32 or so). The first block holds a median of only 4 boards. In the 20 boards before it, the top 4 most often sit as an L: three on the corner row and one under the corner (canonical cells 0, 1, 2, 4, 24%). The block appears when a merge brings the third tile next to the corner, under the second.

2. **The lasting block is set in the build of the next 2048.** The table gives d8's block share by tile sum, in steps of 2048 from 16384.

   | Tile sum | 16384 | 18432 | 20480 | 22528 | 24576 | 26624 | 28672 | 30720 |
   |---|---|---|---|---|---|---|---|---|
   | d8 block share | 45% | 75% | 76% | 96% | 75% | 97% | 98% | 98% |
   | ours block share | 0% | 0% | 1% | 0% | 1% | 0% | 0% | 0% |

   From the first block on, d8 keeps it on 83.5% of its boards until the 32768 or death. At depth 3 and 4 the share is 66% and 71%, and those players win less (61% and 70 to 74% against 80%).

3. **Ours locks into the row in the same band.**

   | Tile sum | Top 4 a row | Top 4 other | Fewest moves to the block, no spawns |
   |---|---|---|---|
   | 16640 | 3% | 97% | 2 or 3 moves on 26%, 4 or 5 on 33%, over 5 on 41% |
   | 17408 | 12% | 88% | over 5 on 95% |
   | 18432 | 93% | 7% | over 5 on 88% |
   | 20480 and up | 94 to 99% | | over 5 on 82 to 98% |

   No board of ours is 0 or 1 move from the block at any sum. This agrees with the block line (the tie-break never acted, and a leaf bonus formed the block only at a cost, see the note in 9.41).

4. **The opening as a technique.** Put the 16384 in the corner. Build the next large tile next to it on the edge. Keep the third tile under the corner and the fourth beside it, so the top 4 form a 2x2 square. Do not extend them into a line along the edge. In board terms, the L of cells 0, 1, 2, 4 turns into the square 0, 1, 4, 5 by building the third tile in cell 5 rather than in cell 2. The switch has to start at the 16384 arrival, in the tile sum band 16384 to 17408. By 18432 our row is made, and the block is over 5 moves away on 88% of boards.

5. **Can f94 value it there?** On 50 d8 boards 1 to 5 moves before the first block (sum about 16500), f94 picks d8's move on 44% at 1 ply and 50% at 3 ply. When it differs, d8's move is 3.6% below f94's best at 1 ply and 0.66% at 3 ply (medians). So at the arrival f94 does not reject the opening moves, and a tie-break of about 1% at 3 ply would let them through. The early opening is not the hard part. The hard part is keeping the block through 18432 to 32768. There f94 and our tables are trained on the row, and the leaf-bonus test shows them losing survival as soon as the block is forced (-7.9 at a 12% block rate in the 2048 build). The opening alone would leave f94 holding a shape it cannot play, as `--form block` showed from the first 16384 (-14). My odds: an opening tie-break in 16384 to 17408 by itself gains nothing or loses, 90%. The opening is worth testing only together with a network trained on block games (the networks agent's block-formation training), and then from the arrival.

### 11.23 The corner exit after the 16384 arrival is part of the plan (techniques agent A, 2026-11-22)

The question came from the Lean agent's 3x3 reading (9.54, 9.56). On 3x3 the exit from the corner right after the arrival is mostly correct, and the costly exits come later. On 4x4 we measured three things, all with the frozen conf of 01:13.

First, which unit plays the exit. On the 2,688 arrival boards of vm_exit.bin the player takes the 16384 out of its corner on 100%. The frames fire on 0.0% of these games. Dropping the frames or the relabelled st11j table gives the same move on 100%. The 4-ply search alone gives the same move on 100%. The 3-ply search leaves on 77.3%. So the exit is a pure search decision, and the deeper search leaves more often, as on 3x3.

Second, what the exit is worth. We forbade it with --tkeep: the player plays the best-scored move that keeps the largest tile in a corner with the second largest next to it on an edge, and the search move when no move does. From the exit boards, with the window 16384 to 20480 (500 pairs, seed 43), the win rate falls from 78.3% to 25.5%, -52.8 +- 2.2 luck-adjusted. 334 of the 374 lost games die inside the window, at a median sum of 17410 and a median of 444 moves after the arrival. The games that get through play like the base after that. From the 16384 pool with the window 16384 to 32768 the fall is -63.6 +- 2.2. In the window there are about 600 boards a game where no move keeps the corner, so keeping it is often not even possible.

Third, where the 16384 goes. In the base the 16384 is off a corner on 30% of the boards at 16384, 55% at 17408, 83% at 18432, 95% at 19456, and only 7% at 20480. From 20480 to 31744 it is off a corner on at most 1% of the boards. So the 4x4 plan is to leave the corner while the next 8192 is built and to come back by 20480. The costly later exits of 3x3 hardly exist on 4x4 under our player.

Conclusion: the exit is part of the plan, and a corner-keeping rule or a leaf that prefers the corner at the arrival works against it. The second-tile finding of 11.22 (d8 keeps the 8192 next to the 16384, ours does not in 16384 to 20479) is a property of that exit, not a fault to correct by a root filter.

### 11.24 The final cascade is lost to spawns, not to moves (techniques agent A, 2026-11-22)

The cascade is the last stretch from tile sum 32640, when the chain 16384 down to 256 is in place and the small tiles must make the last 128 next to its twin. In the base player 104 of the 890 games that reach it are lost (11.7%), and this is the largest single class of losses after the 16384 arrival (49 of 111 deaths in the exit-board base).

endsolve cannot reach it: from a lost entry board the full solve passes 4 GB of states by sum 32674. The frames can. We solved the frames f94c_g7 14..7 (2.5e8 states, 17 s) and 14..8 chained on it (8.9e8 states, 114 s) in probability mode. A goal 128 next to its twin is worth 1, any other exit 0. The value is the exact best chance inside the frame placements, and it is a lower bound of the true value. A small patch in src/bin/tb.rs (G2048_PROBEOUT=FILE) writes the value of every probe board.

The entry decides little. Won entries have a mean of 0.861 and a median of 0.884. Lost entries have a mean of 0.835 and a median of 0.884. 92 of 95 lost entries in a frame still had a line worth about 0.8 to 0.9. The 3x3 entry class of 9.61 (second tile not next to the largest) holds 3 of 786 won and 3 of 104 lost entries, so it explains 3 losses.

The moves do not lose it either. For each step of the lost games we valued each move as the mean of its spawns' frame values and compared the played move with the best one. Of 4,739 steps, 4,731 have the played move inside the frames. Summed over the lost games, move regret is 2.43 and the spawn loss is 76.10, so moves account for 3.1%. In every lost game the value falls by 0.2 or more in a single step, a median of 2 moves before the death, and the falls are spawns.

Conclusion: inside the frame placements the cascade is played at the optimum, and the cascade hazard of about 11% is the price of the frame shape itself (the frame optimum is about 0.88). A gain in the cascade can come only from placements the frames do not hold (the freedom of the level 9 frame of 2026-11-12 in the journal, which moves the 2048 down in 83% of its games), or from reaching 32640 in a better shape. A move rule inside the cascade has nothing left to win.

Addendum (14:45), the 128 step. The same split one build step earlier (frame 14..8 chained on 14..7, sums 32512 to 32639) gave a move regret of 12.38 against a spawn loss of 9.30, so 57% of the value lost looked like move errors. A play test shows that this is an artifact of the frame placements. With `luck --tbfirst 32512:32768:2` the two frames play about 103 moves a game ahead of the masked tables. From 909 boards at 32512 (3,636 pairs), the win-probability frames lose 3.21 +- 0.35 and the score-mode frames lose 1.79 +- 0.32 against our player. The masked tables and the search often leave the frame placements, and the frames value those moves at 0, so the frame's best move is worse in play than ours. An optimistic pass (exits worth 1) gives upper values of 1.0 at the median, so the bounds do not separate the two causes. Frames are a fair measurement where the player stays inside them (the cascade, 99.8% of played moves) and a biased one where it does not.

Addendum (15:50, corrected 16:20), why the frames misjudge the 128 step. In the chained 14..8 frame the first 128 is valued in the next frame (14..7) when that frame holds its placement, and at half the reference value (about 0.44) when it does not. W = 0 applies to a second 128 made away from its twin inside 14..7. Both undervalue a 128 in the wrong cell. In real play the first 128 lands away from the 256 in 18.8% of games, and those games still win 78.5% (88.3% when it lands next to the 256). The frames' best moves avoid that outcome too hard, and in play they realize their own exact value (0.824 against 0.833 at the first frame board), while our player realizes 0.845 from the same boards. Wider placements (every adjacent tail path under a row or a 2x2 corner block, and macroxue's PDF shapes: 148 and 290 placements, 6.0e9 and 1.7e9 states) give exactly the same values on all these boards, because they share the same valuation of a misplaced 128. A frame used as a measurement in a build step must value a goal tile made in the wrong cell at its measured worth, or chain through a frame that holds it. The cascade reading of 11.24 stands, because it rests on the lost games, and lost games almost never make the last 128 at all (2 of 303 in the base reach an adjacent 128 pair). They die before it, and their value falls by spawns in the last moves.

### 11.25 What a masked exact table is worth in play, and the right bar for a stand-in (techniques agent A, 2026-11-24)

Three paired reads from our 31744 arrivals (2,000 pairs each, plain), on the stage uni8q serves (21 GB of allowed-move masks, eps 0.0002):

| arm | wins | against the live conf | moves outside uni8q's full mask, a game |
|---|---|---|---|
| uni8q's mask replaced by a 4,096-leaf move-order tree plus 85,281 exceptions | 16.46% | -67.00 +- 1.11 | about 24 |
| the same with a 16,384-leaf tree | 16.25% | -68.05 +- 1.09 | about 22 |
| uni8q's mask off, so the search plays alone (strict odd half of the pool) | 82.19% | -0.90 +- 0.80 | 13.14 |

1. A move outside the mask is not a unit of loss. The tree's off-mask moves cost about 2.8 points each, and the search's cost about 0.07. The mask marks every move within 0.0002 of the best. The search's second choices sit just outside that band, at near-equal value. The tree's errors are moves the value function would never pick. So a stand-in for a table is judged by the value it loses, read in paired play, and never by its count of disagreements with the mask.
2. The whole mask is worth under one point from 31744 (-0.90 +- 0.80). The search and the exact table agree in value almost everywhere the table reaches. So the final-stage gap to the record (87.6% against our 76 to 77% from empty) is not in the uni8q mask. It lies on boards that neither our table nor our search reaches well: boards outside uni8q's 956 arrangements (the union's wider list), or the build before 31744.
3. Compression of an exact table into rules is therefore bounded by what the table is worth in play. A compressed uni8q can gain at most 0.9 points over no uni8q, and a list holding 99.9% of the advised mass would read as 0 on any practical number of pairs. The rule trees also fail on the table's own reach (data's 10M closure sample: 4.73% of advised boards played exactly, 92.7% in coarse classes unseen in training, 6% errors even in the gate leaves). So the trees compress our reach, not the table.
4. Where tables can still buy wins: stages with no table at all. The build from 16384 to 28671 has 56% of boards to move uncovered, and the record's d8 loses 2.9 points fewer there. Under the gap shift, one st14-type table (make the 16384 with an 8192 on top) serves three stages: 8192 to 16383 directly, the make-8192 stage beside a 16384 (h = 13), and the make-4096 stage beside 16384 and 8192 (h = 12). The shift lowers only the tiles above the gap, so a shifted solve is as large as an unshifted one at the matching tile sum. The full image stage at G 6 is 1.19e12 states, and the chain cuts it only 1.44x (Lean). So it needs reach pruning on closure weights.

### 11.26 Clear the far end of the wall line: the corner step-out that pays (techniques agent A, 2026-11-24)

Failure study of the live base (c_a81d905e0877_empty_4000_1). Setup: the top tile sits in a corner. The wall line is the corner's row or column, whichever holds more besides the corner. The two opposite moves across that line both merge, and exactly one of them lifts a chain tile off the line.

1. The plain rule "merge toward the wall" loses. A veto that replaced our lift by the wall-keeping merge cost -0.60 +- 0.10 points plain (-0.69 +- 0.10 luck-adjusted) over 8,644 pairs from our 31744 arrivals. That held with a gate letting it act only when the keeping move survives the next 4 tiles at least as well (exact). It acted on 0.33 boards a game. In the two boards read exactly (9852a741c632e311, and game 57 at 6 moves before death) the wall-keeping merge is a one-spawn death (Lean, fillsurv).
2. What the lift buys. Live-player rollouts on 200 veto boards, lift against keep, K 96 paired games each: +0.0153 +- 0.0013 overall. Where the lift moves another chain tile it is +0.0014 +- 0.0008. Where the lift steps the 16384 itself one cell out of its corner it is +0.0292 +- 0.0024 (100 boards). An added equal pair does not explain it (+0.0126 with one, +0.0196 without).
3. The step-outs split by the far end of the wall line, the cell where the chain should continue. On 47 of the 100, a small tile (2^(m-5) or less) sits there, and the lift moves it off the line while the keep leaves it. These are worth +0.0508 +- 0.0044 each. On the 35 where the stray stays either way, the lift gains +0.0042 +- 0.0019. Typical board: 16384 8192 4096 2 / 1024 512 256 16 / 128 2048 128 16 / . 2 4 4. The lift is D: the 16384 steps down, the 16s merge, and the 2 leaves r0c3. The keep is U, which merges the same 16s and leaves the 2 at the row's end, with the 2048 cut off from its slot.

What our player plays here (the clear, where it chooses it): if a small tile blocks the far end of the wall line, and a merge in that end's column can go either way, merge away from the line. That clears the slot even though the corner tile steps out one cell. Where our player chose it, it is worth about 0.05 of a win per occurrence.

4. The shape alone is not a rule. Exact survival (Lean, fillsurv) on the typical board favours the keep up to 8 tiles (0.892 against 0.854 at n 8), so the clear's gain lies in the build. Lean's reach test confirms it (sq/pat1/reachsurv.txt, board 221047b7489a1cde): the chance to have the 16384 back on r0c0 and 2048 or more on r0c3 within 4, 6 and 8 tiles, under play that maximizes it, is 0.522, 0.527 and 0.527 after the lift and 0.006, 0.051 and 0.110 after the keep, because the keep leaves its 2 stuck on r0c3. On 200 random last-stage boards of the same narrow shape where our player kept (the clear leaves the middle wall cells and puts the 16384 one cell from its corner), forcing the clear loses -0.549 +- 0.004 (K 96: the clear wins 21.6%, the keep 76.5%), and no board gains. The decision is large in both directions, and our player makes it right in both. Stray size, an equal neighbour after the keep, a cascade into the stray under repeated keeps, and the number of empties do not separate the two sets. The static f94 value makes the outer split: V(clear) > V(keep) on 89% of the boards where our player cleared and on 15% of those where it kept, carried by the corner-block tuples (cells 012345 and 012456 in the oriented frame), which track where the 2048 sits (beside the wall row on kept boards, at r2c1 under a row 1024 512 256 on most cleared ones). Inside the r2c1 class f94 and its one-spawn look-ahead prefer the clear on all 41 boards, and only the deeper search splits them.

5. The rule on exact values. The union's values (keep9999v_L0) read both moves on 421 base-game boards of this shape in sums 32512 to 32840. In the oriented frame (corner at cell 0, wall on row 0): clear the far end only when the stray at r0c3 is a 2 or a 4 and r2c2 holds 32 or more. In that region (82 boards) the clear is better on 74% (mean +0.071). With a stray of 16 or more it is better on 23% (mean -0.24). On the 315 boards where our player chose between the two, the exact value lost is 4.12 for the rule, 10.12 for always keeping, and 0.15 for our player (0.0005 a decision). The rule agrees with our player on 86%. It carries about 60% of the gap between always keeping and our player, and the search carries the rest.

### 11.27 The free11 feeder: a misaligned feeder marks a weak board, and no move rule fixes it (techniques agent A, 2026-11-26)

Stage: free11 boards (16384, 8192 and 4096 on the board, no 2048), from the live base on own16384 seeds 1 to 3. The snake is the boustrophedon path from the 16384 corner along the chain wall. The tail is the last tile of the halving run after the 1024 (512 256 128 64 ...). The feeder cell is the next cell on the path.

1. Losses and wins hold the same formation. On 30 losses against 30 wins matched at sum and fill, both pin the 4096 in line and build the 1024 pair at the 512 cell. Deaths cluster late: 136 of 204 at tile sum 30720 or more.
2. The feeder state separates them. At equal sums the feeder is aligned (the largest of the next four path cells sits next to the tail) on 0.91, 0.86 and 0.82 of loss boards against 0.99, 0.98 and 0.98 of win boards (sums 30400, 30560, 30640). A misaligned feeder raises the loss risk about 7 times.
3. The moves that misalign it are not the difference. Exposing moves (the feeder tile leaves its cell and the tail stays) come 3.5 times a game in wins and 3.7 in losses, and st11k plays 98% of them. When a repair move exists, losses play it on 69% of boards and wins on 71%. A skipped repair is never better at exact 3-spawn survival.
4. The tail guard loses. G2048_TAILGUARD=0.01 replaces an exposing move by the best non-exposing move within 1% of the search's best value, if it keeps the snake and dies no more often on the next spawn. On own16384 seed 2 (5,930 unstudied games, paired against the live base) it reads -0.18 +- 0.13 luck-adjusted and -0.29 +- 0.18 plain. It fired in 4,945 games (2.8 fires a game), 50 gained and 67 lost. All 985 games without a fire equal the base bytes. Only 20 of the fired games also hold a dvwin fire on the base path.
5. No narrow cell of the guard pays. The 117 flips split by the first fire, the point where the arm leaves the base path (gained, lost):

| first fire | games | gained | lost |
|---|---|---|---|
| tail with an equal tile in line now, or after one move | 43 | 0 | 0 |
| tail with no merge partner | 4,902 | 50 | 67 |
| feeder tile 2 or 4 | 1,283 | 20 | 16 |
| feeder tile 8 and up | 3,662 | 30 | 51 |
| feeder 8 and up, tail is the 1024 (no 512 yet) | 2,665 | 20 | 37 |
| tile sum under 29800 | 3,024 | 27 | 42 |
| tile sum 29800 to 30599 | 326 | 4 | 4 |
| tile sum 30600 to 30699 | 1,503 | 17 | 21 |
| tile sum 30700 and up | 92 | 2 | 0 |

The merge-partner split is empty: a tail on a strict halving run has no equal tile on the board in 99% of first fires, so "no partner" is the guard itself. The best cell, a cut-off feeder of 2 or 4, is +4 against a standard error of about 6. The guard's loss sits where the cut-off feeder is 8 or more and the 1024 is still the tail. There, moving the feeder off the path is the right move, and our search plays it. So the misaligned feeder is a symptom of the spawn sequence, not a move error on the short horizon. The free11 gap must lie on longer horizons, which the exact free11 certificates can read (data agent's policy iteration). Files: /mnt/steamlibrary/g2048math/techA/free11 (tgsplit.py, tgsplit2.py, tg_own2.fires.txt).
6. The long horizon agrees (data's late free11 policy iteration, iteration 4, from 562 roots at 30208 to the 31744 leaf; free11/f11cert.py). Every misalignment board at 30208 and up is in its closure, and our played move is its live move on all 5,564. The best other move beats ours by more than 0.01 under both leaves on 2 of 472 loss boards and 25 of 5,092 win boards (0.004 points of reach x gap). The tailguard fire boards give 38 of 7,741, with the guard's move the better one on 8 (0.005 points). None of these boards holds a certificate: the far-and-both store has 68 free11 certificates in all. The iteration's own value of the live move is 0.672 on the loss boards against 0.740 on the win boards. So a misaligned feeder is a worse position that our player handles near-optimally. Feeder exposure carries 0.018 of the 3.67 points of uncertified free11 deviation mass (devmap, Q_L with cut subtrees at 0). The largest named piece at 30720 and up is cascade timing: the better move merges a pair of 64 or more along the snake and ours does not (0.56 points, 12,447 states; free11/f11dev.py).

### 11.28 A list exit before the 2048 pays only from an ordered board (Lean agent, 2026-11-27)

Stage: st11k boards (16384, 8192 and 4096 on the board, no 2048) at tile sums 30720 to 30804. An exit is a move out of st11k's arrangement list that makes neither the 2048 nor two equal tiles of 128 or more. Sample: all 787 list-exit afterstates at legal moves of advised boards in the round 0 policy-iteration games (11,333 live entry boards at 30528, seed 1127, st11k solved from 30592 on the live-pool bands). Each exit was given one spawn and played out by the live player (player_f256, luck_v41c) to the first new 2048 or death. Value: 1 if the 2048 is made at home (the end board fits bcde), 0.32 if made away, 0 at death. Files: lean_pi/pool0.*, SQ/pi/feat.py, SQ/pi/oos.py.

1. Order decides the exit, and the tile sum hardly does. A line is non-monotone when its nonzero tiles both rise and fall. Mean value by the count of non-monotone rows and columns of the exit afterstate:

| non-monotone lines | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| exits | 103 | 65 | 117 | 202 | 121 | 102 | 47 | 30 |
| value | 1.00 | 0.74 | 0.27 | 0.06 | 0.03 | 0.05 | 0.02 | 0.00 |

   The largest tile in a corner gives 0.60 (305 exits) against 0.045 (482). By empty cells, 1 to 4: 0.06, 0.13, 0.57 and 0.86 (177, 408, 118 and 84 exits).
2. These features predict the exit out of sample, and the tile sum does not. The model is band intercepts plus empty (capped at 4), corner, non-monotone lines (capped at 3) and surv1, clamped to 0..1. It was fitted on half the games and scored on the other half, in two folds. R2 is 0.79 and 0.87, against 0.09 and 0.14 for the two sum bands alone. Predicted against actual by bin: 0.004 against 0.026, 0.138 against 0.107 and 0.736 against 0.720 in fold 0, and 0.005 against 0.018, 0.176 against 0.132 and 0.860 against 0.894 in fold 1.
3. Rule: value an exit before the 2048 by the order of the board it leaves, not by its tile sum. A sum-keyed exit value (band times surv1) averages ordered and broken exits. So it overvalues broken exits, and a solve that maximizes over exits picks them. In round 0, st11k solved on the live pool's bands (0.926 for 30784 and up) took 178 exits in 171 of 11,333 games. The live st11k took 0 of its 257. On those 171 boards the 2048 was made in 0.345 of games, against 0.848 for the live table. Paired over all games that is -1.00 +- 0.13 points. The exits it took did worse than the band average (0.389 success against 0.518 at 30780 and up). The live pool could not show this, because the live policy never takes these exits: its 280 pool exits are moves it does not play.
4. Policy iteration on st11k's exits closes at round 1: the live table sits close to the fixed point. All rounds play the same 11,333 entry boards with seed 1127, paired against the live table (stack4n, 98.48% make the next 2048, so the whole room is 1.52 points).

| round | exit value of the solve | exits taken at 30720+ (in games) | taken at 30784+ | paired against live |
|---|---|---|---|---|
| live | the live table (solved 11-17) | 0 of 257 | 0 | 0 |
| 0 | sum bands times surv1, from the live pool | 178 (171) | 155 | -1.00 +- 0.13 |
| 1 | lin on round 0's own exits (rule 1) | 48 (47) | 10 | -0.08 +- 0.08 |

   Round 1 takes no exit above 30804. On the 47 boards where it takes one, it makes the 2048 in 0.830 of games against 0.872 for live. The exits round 1 took are worth 0.268 against lin's 0.559 (n 48; 0.489 out of sample on the pooled rounds). So the exits a solve picks remain worse than any fitted model says. Every refit lowers them toward live's choice of none. Exits at 30720 and up hold no value that the live table misses. The room in this window is upstream: arriving at 30720 with an ordered board.
   A confound in this table. The top solves of rounds 0 and 1 also counted an away 2048 at 0.32, while the live table counts it at 0.5. The pairs stop at the first 2048 and count an away 2048 as a success, so they do not price that change. Away 2048s per 11,333 games: live 172, round 0 129, round 1 148. So round 1's flat -0.08 is lin and away 0.32 together. Valued at the 32768 rates of 11.29 point 5, its 24 fewer away 2048s and 9 fewer 2048s roughly cancel. The exit finding (the taken exits below lin's prediction) does not depend on the away weight.

### 11.29 Before 30720 the arrival is shaped inside the tables, not by their exits (Lean agent, 2026-11-27)

Sample: the base traces, 12,000 games from empty played by the 11-24 player (c_a81d905e0877_empty_4000_1..3). Files: SQ/pi/room12.py, term12.py, term11.py; lean_pi/rec12L.rec.

1. The live st12i never exits. On its advised boards (tile sum 26880 to 29184, 16384 and 8192, no 4096) there are 9.3e6 legal list exits, and the live player takes 0 of them. It leaves st12i only by the 4096 or the doubled rule (18,480 such moves). An exit value for st12i would price moves that live play never makes. That is the trap of st11k's round 0 (11.28).
2. The shape at the 4096 does not carry downstream. 11,370 games make the 4096 beside the 16384 and 8192. With 0 or 1 non-monotone lines there (52%), they make the next 2048 at 0.984 and the 32768 at 0.800. With 2 or more, the figures are 0.980 and 0.795. The largest tile off its corner (595 games) gives 0.968 and 0.790.
3. st11k reorders the board after the 4096. 48% of 4096 terminals have 2 or more non-monotone lines, but only 13.5% of the 30720 arrivals do. Arrivals with 2 or more lines make the next 2048 at 0.959 against 0.993, and the 32768 at 0.758 against 0.810 (1,525 against 9,777 arrivals). That bounds the value of order at arrival at 0.66 points of all games, as a correlation. Between the st12i entry and the 30720 arrival 1.83% of games are lost (211 of 11,513).
4. At st11k's own terminal, order inside home does not matter. Within home, the 32768 rate is 0.809, 0.821, 0.814 and 0.820 for 0, 1, 2 and 3 or more non-monotone lines. What matters is the place: the cascade off its home row and the largest tile off its corner (point 5).
5. The place of st11k's terminal. On every trace of this conf on disk (57,307 games, SQ/pi/away.py): 54,087 games reach st11k's terminal, all of them by the cascade rule (--dup 7) and all at tile sums 30720 and up. A cascade at home (fits acde, 53,439 games) wins the 32768 at 0.8196 +- 0.0017. A cascade away (648) wins at 0.4861 +- 0.0196, a ratio of 0.593 +- 0.024 against the 0.5 the live table uses. The away cascade lands its 2048 away in 631 of 648 games. The ratio is a correlation. A direct test of 0.75 on st11j (11-16) lost -0.46 +- 0.22. st11k's top was re-solved at --away 0.593, the only change: live's settings reproduce live's 624 of 624 layer files from 30784. It was played on the 11,333 entry boards at 30528, paired against live, and each game was valued at the rates above. The result is -0.008 +- 0.049 points, with the rates' error included. Transitions against live: home to away 38, away to home 11, death to home 18, death to away 11, home to death 14. The 38 new away cascades are disordered: 3.84 non-monotone lines on average and the largest tile in a corner 0.24. On the same boards live's home cascades had 0.79 and 1.00. Live's own away cascades look the same (3.57 and 0.27). So a higher away weight trades ordered home cascades for disordered away ones, plus a few saved deaths, and the trade is flat. The away weight is not a lever: 0.5 stays.

### 11.30 The final squeeze is played inside sq8y's domain to the end, and its loss is the table's own death mass (Lean agent, 2026-11-27)

Sample: the 27 base traces of the 11-24 player (conf a81d905e0877, 57,307 games from empty). 50,948 of them enter sq8y's domain at tile sum 32640 or more. Tools: `dropstat sqexit` (first board without advice), `sqexit2` (first board outside the domain) and `trace2` (every legal move of every advised board) in src/bin/dropstat.rs. Files are in M/lean_sq.

1. Real play almost never leaves the domain. 44,113 games (86.6%) reach the 32768 or the doubled cascade inside it and win 0.9995. 6,778 (13.3%) die inside it. 57 leave it: 30 by a list exit, which win 0.60, and 27 by a spawn into a missing layer, which win 0.26. A move that leaves the list is offered on 19,070 of 10.7 million advised move records, and play takes none of them.
2. A board without advice is not an exit. On such a board every move ties within eps 0.0002, so the mask is 0. The board is inside the domain and the solve values it. Play wins 0.964 after the first such board. A closure that stops at these boards and counts them as exits worth 0 reports exit mass 0.733 and V 0.164 from the stack5 entries, and both figures describe the closure, not the table.
3. The deaths are the table's own deaths. 5,219 of the 6,778 dying games had advice on every board from entry to death. Only 168 ever had a list-exit move on offer. The deaths end at tile sums 32756 to 32774 (quartiles), the window where stack5 loses 23 of its 38 window games.
4. The table plays at its exact value. The real win from 32640 here is 0.867. sq8y's exact value on the 3,490 real boards of 2026-11-17 was 0.8633. The closure's death mass of 0.103 on stack5's 214 entries matches their real loss of 0.107.
5. Consequence: pricing exits cannot move the squeeze, because at most 168 + 57 of 50,948 games touch an exit. That is an upper bound of about 0.4 points, and the real exit rates (0.60 and 0.26) are below staying inside. The open levers are a wider domain at the death sums, and the entry boards.
6. The entry family explains about 1 point, and the main family loses as much as macroxue's block. In the base traces, 50,996 games reach 32640 (lean_sq/fam.txt, S/pi/fam.py). Turned so the 16384 and 8192 make a corner pair, their first board there is in one of four classes. The top row 16384 8192 4096 2048 is whole in 93.0% of games, and they win 0.876. The top row is broken in 6.6%, and they win 0.743 ± 0.008. The 16384 and 8192 are not a corner pair in 0.5%, and they win 0.326. If the last two classes played like the first, the gain would be 1.1 points from 32640. macroxue's logs hold only each game's final board. In the games that reach 32640 and die without the 32768, macroxue dies in 13.7 ± 1.1% at depth 8 and in 11.8 to 13.9% at depths 3 to 7. 123 of its 128 death boards at depth 8 are the 2x2 corner block, and the deaths centre on sum 32772, the same as ours. So a different family, played by other tables and a deeper search, loses the same squeeze. In our broken class, the top row breaks for good at 31744 to 32256 (1,451 games, the carry of the 512), at 32512 to 32640 (1,125, the 128) and at 32256 to 32512 (449). Only 159 break before 31744. In 97% of breaks the 2048 leaves the end of the top row, and a spawn takes its cell.

### 11.31 The top row breaks at the 512 and 128 carries because the exact table chooses it (Lean agent, 2026-11-27)

Sample: the 27 base traces (conf a81d905e0877, 57,307 games). Tools: `dropstat rowbreak` (lean_sq/rowbreak.txt, S/pi/rowb.py) and `sqexit2` on uni8q (lean_sq/u8exit2.txt). The row is whole when, turned with the 16384 in cell 0 and the 8192 in cell 1, the 4096 and 2048 fill the rest of that row.

1. 3,949 games break the row between 31744 and 32640. Each breaks once, and none re-forms below 32640. By window: 1,841 at 31744 to 32256 (the carry of the 512), 626 at 32256 to 32512, and 1,482 at 32512 to 32640 (the 128).
2. 95% of breaks are chosen, because a legal move kept the row. Only 207 are forced, with one legal move, and those games win 0.25 to 0.30. Chosen breaks win 0.690, 0.467 and 0.575 by window.
3. The exact table chooses them. In 3,685 of the 3,742 chosen breaks, uni8q's advice left out every row-keeping move, both afterstates were inside its domain, and its value preferred the break by more than eps. The search broke against an allowed row move 32 times. No table covered 23 boards.
4. uni8q's value can be trusted here. Its terminal is the real win (the 32768, or a doubled board at dup 10, which wins 0.9997 in play), and play rarely leaves its domain: 1,083 of 53,427 games (2.0%). Only 24 of those exits have the row whole. The one mispricing runs against breaks. 887 broken-row exits at 32640 and above win 0.865, and uni8q values them at 0.
5. Consequence: a veto on breaks would overrule an exact table on boards where keeping the row is worse, as other overrides of uni8q did (fill hazard: -1.11 and -0.64). The cause of the broken class lies in the boards that reach the carries, which come out of the stage before 31744.

### 11.32 How the record's program plays from the 16384 to the 32768 (Lean agent, 2026-11-27, source reading only)

Source: M/record/src (game-difficulty/2048EndgameTablebase), read without building or running.

1. Large tiles are anonymous blocks. engine_core/AIPlayer.py line 65 (mask(n)) replaces the n largest tiles by 32768 blocks before any table lookup, so a table does not know which block is the 16384 and which is the 2048.
2. The free tables fix no block. docs_and_configs/patterns_config.json lines 221 to 260 and Config.py lines 372 to 380 define them. free12 has 4 blocks and 12 cells, free11 has 5 blocks, free10 has 6 and free9 has 7, and none of them has a valid-pattern mask, so the target counts anywhere. A top-row break, a slide or a corner exit is therefore an ordinary position of the table. Ours are named tiles on listed arrangements: sq8y has 5,271 and uni8q has 956, with the whole-row family cut to 14.
3. Each stage's goal is the next tile. Success is the target tile made anywhere (engine_core/Calculator.py line 80), and it is worth 1 at that moment. There is no row or home condition and no exit value. Stages chain by a level, the block count plus the target exponent (AIPlayer.py line 294), and 15 is the 32k endgame. At our 32640 squeeze the level-15 tables are free9-256, free10-512, free11-1024 and free12-2048. Inside a stage anonymity is exact, because blocks never merge while the next tile is built. Across stages the play is greedy, because the formation after the target tile is not valued.
4. Dispatch picks the most free valid table first. Readers are sorted by free count (lines 164 and 326). A free table is valid when its n-th largest tile equals its target (lines 265 to 274), and help.md line 683 states the rule.
5. Search takes over in three cases. With two or more certain moves (line 206). Near certainty with a small remainder, which puts the table on a 20-move cooldown (lines 237 to 253). With an immediate merge of the target pieces (line 197). Its search deepens on boards it calls a mess, judged by the cells of the top 4 or 6 tiles (is_mess, line 652; depth 5 to 24 in calculate_step, line 765 on).
6. Reading: the record differs from us in large-tile freedom and anonymity, and its stage goals are greedy where ours run to the 32768. Its 87.67% shows that greediness costs it less than freedom gains. What each part is worth is measured in the laboratory (11.33).

### 11.33 What large-tile freedom is worth in the squeeze: the 3 by 3 laboratory (Lean agent, 2026-11-27)

Model: the 3 by 3 game to 512 solved exactly (src/bin/labfree.rs e7, a copy of lab33; 14.3 million states; optimum 0.736774 from the start; lean_sq/labfree_e7.txt and labfree_e7b.txt). The squeeze region is every state with the 256 and a tile sum at least the chain's: k = 3, 4 or 5 large tiles (256 down to 64, 32 or 16), so 6, 5 or 4 free cells at the chain. Below the region every arm plays the optimum, so all arms share the entries. In the region, a table arm plays its own move where its value is positive and the optimum elsewhere. Values are P(512) given entry, as gaps against the optimum (0.7451, 0.7553 and 0.7698 for k = 3, 4, 5).

| arm | k = 3 (6 free) | k = 4 (5 free) | k = 5 (4 free) |
|---|---|---|---|
| named cut list from the optimum's visits, 99% / 99.9% coverage | -0.02 / -0.05 | -0.23 / -0.00 | -0.07 / -0.01 |
| named cut list from a corner-keeping player's visits, 99% / 99.9% | -0.02 / -0.02 | -0.20 / -0.00 | -0.02 / -0.00 |
| the same plus a one-move ring | -6.79 / -6.56 | -0.18 / -0.19 | -0.17 / -0.15 |
| named, all arrangements | 0 | 0 | 0 |
| record chain (anonymous blocks, next-tile goals, most blocks first), ties by the coarser stages | -2.30 | -0.14 | -0.03 |
| the same, ties by the first move | -65.2 | -60.6 | -57.3 |

1. Coverage is worth little when the table steps aside. A cut list that holds 99.9% of the visits loses 0.00 to 0.05 points, because where its value is 0 the optimum plays.
2. The edge of a list is where a cut table loses. Adding a one-move ring lets the table answer on boards one move outside its core, where its values still treat every further exit as 0, so it keeps play inside at a cost: 6.8 points with 6 free cells, 0.15 to 0.19 with 4 or 5.
3. Greedy stage goals cost the most where the board is open: 2.3 points with 6 free cells, 0.14 with 5, 0.03 with 4. Inside a stage anonymity is exact (11-13), so this is the whole price of the record's design. Its ties need care: with arbitrary tie-breaks it collapses.
4. Entries carry the weight. The corner-keeping player is as good as the optimum from its own entries (0.7451 against 0.7451 for k = 3) and 10 points worse on the optimum's entries (0.6452), where the 256 is not always in a corner.
5. Reading: in the laboratory the record's freedom does not beat a well-covered named table with an exact fallback. The two open differences from the real game are the fallback (ours is search and other tables, not the optimum) and the edges of our lists, where exits are valued 0.
6. With a weak fallback, coverage of the arrivals is everything (labfree e89, lean_sq/labfree_e89.txt). The fallback is a 1-ply player: empty cells, the largest tile in a corner, the second largest beside it. Alone in the region it never makes the 512 (0.0000 for k = 3 and 4). Behind the cut tables built from the corner-keeper's visits, 99% to 99.9% coverage gives -10.1 to -12.3 points against the optimum. At k = 3 the table plays 0.643992, exactly the table's own value, so the weak fallback wins nothing on the boards outside the list. A ring helps a little (-7.9 instead of -10.1 for k = 3), and full coverage gives 0.
7. Weighted by the keeper's own visits, preparing a corner formation upstream is free. Below the region the keeper's moves differ from the optimum's on 4% of its visits (8.1 of 201 expected states for k = 3), all with the largest tile in a corner on both sides, all ties within 0.001 point. By the performance difference identity the optimum loses 0.010 to 0.015 points over a game by playing the keeper's moves below the region.
8. Weighted by the optimum's visits, the keeper's 10 points sit in one class (labfree e9b, lean_sq/labfree_e9b.txt). The keeper's one-step losses with the optimum's moves sum to 9.85, 9.91 and 9.92 points for k = 3, 4, 5, against 9.87, 9.92 and 9.94 measured directly, so the identity checks. Of the 9.85 points at k = 3:
   - 9.07 come from boards where the largest tile is already off the corner (1.8 such divergences per game). The typical case is just below the region (sum 384 to 447): the optimum keeps a 3-step chain from the largest tile and moves only 2s, and the keeper pulls the largest tile into the corner and breaks the chain to 1 step. The optimum gains 0.4 to 0.8 points per visit there.
   - 0.66 come from the optimum moving the largest tile out of a corner (0.44 times per game). The optimum gains only 0.05 points from these moves.
   - 0.12 come from divergences with the largest tile in a corner on all sides (10.9 per game). These are ties.
   - 99.9% of games diverge at least once before the region, but no costly class is ever the first divergence. The first divergences are early ties.
   The same split holds for k = 4 and 5.
9. Move rules for the stage before a formation table, from 6 to 8. (a) With the largest tile in a corner, keep it there, and do not move it out: the optimum gains 0.05 points from its corner exits, and a corner-only table loses 0.64 points on them. (b) With the largest tile off the corner near the table's entry, the right move depends on the table. A corner-only table needs the tile cornered now, even if the chain breaks. A table that lists off-corner chains wants the chain kept and only small tiles moved. Mixing the two habits costs 10 points. (c) So each table's list must cover what the stage before it delivers, or a strong fallback must cover the rest. In the real game: count, per pair of adjacent stages, the arrivals outside the next table's list with the largest tile off its home cell, and how they end. For sq8y this count is already small (11.30: 57 real exits).

### 11.34 Handoffs between the real player's tables (Lean agent, 2026-11-27)
Sample: 28,000 games of the live conf (a81d905e0877) from an empty board, traces/base empty_4000_1 to 5 and empty_500_30010 to 30025. Tool: dropstat handoff (lean_sq/handoff.txt, handoff_sum.txt, handoff_exits.txt; SQ/pi/ho.py, hox.py). A board is in a table's list when the table locates it. The arrival is the first board at the stage's tile sum. An exit is the first board of the stage outside the list after an in-list board. The reference win rate of an exit is the win rate of in-list games still in the stage at the same sum (bands of 32) with no exit before it. Lost points a game = games / 28,000 times (reference minus win). This is an upper bound on what covering those boards could gain, because the games that leave a list are worse boards.
1. Arrivals are almost always in the next list: 12 of 26,348 at 30720 (uni6x), 16 of 25,754 at 31744 (uni8q), 3 of 24,527 at 32640 (sq8y). The lab's mismatch at the handoff (11.33 point 9) does not happen here.
2. The losses are exits inside a stage with the largest tile leaving its corner. Ranked by lost points a game:
   - uni6x's stage, 16384 off the corner at the exit: 171 games, win 0.240 against 0.813, 0.350 +- 0.020.
   - uni8q's stage, the same: 48 games, win 0.104 against 0.843, 0.127 +- 0.008.
   - arrivals outside uni8q's list: 16 games, all lost, 0.047 +- 0.005.
   - sq8y's stage, all exits: 21 games, win 0.476, 0.037 +- 0.008.
   - uni8q's stage, largest tile in its corner: 29 games, win 0.552 against 0.838, 0.030 +- 0.010.
   - arrivals outside uni6x's list: 12 games, win 0.250, 0.024 +- 0.005.
   - uni6x's stage, largest tile in its corner: 290 games, win 0.803 against 0.814, 0.010 +- 0.024.
   - arrivals outside sq8y's list: 3 games, all lost, 0.009 +- 0.002.
   The total is 0.63 points a game.
3. Who plays outside the list: no table (frames, envelope or search) on 100% of the 23,837 boards in uni6x's stage, 91% in uni8q's stage (uni6x 9%), and 100% in sq8y's.
4. Causes of the 171 exits at the top of the ranking: 61 forced (no legal move stays in the list, win 0.148), 80 chosen by the search on boards where uni6x ties (win 0.300), 30 played on st11k's advice, which is asked before uni6x (win 0.267). In uni8q's stage, of the 48: 28 chosen by the search (win 0.107), 18 forced (win 0.111), 2 on uni6x's advice.
5. The mask store u8m_CD in uni8q's place: it holds 99.944% of the 10.2 million boards where uni8q advises in its stage, but not the arrival board in 1,424 games (5.5%). Those games won 0.753 against 0.827, with uni8q's own advice. So their gap is their difficulty, not the store's cost. The store's cost is the value of uni8q's advice against the search's move on the 5,770 boards it loses (0.22 per arrival).
6. The exits at the top of the ranking are right moves (exit probes, 2026-11-27, lean_sq/p1.txt, p23.txt, p3.txt; dropstat hoprobe, maskat, afters; SQ/pi/p1pool.py, p23pool.py, p1pair.py, p23pair.py). On all 80 search exits and all 43 st11k exits uni6x's stored code is 0, so every move is within 0.0002 of the exit's 0: the board is lost in uni6x's model and the tie is a model limit. Play-outs with the live player, paired by seed and game index (--pafter):
   - the 80 search exits: list-keeping moves 0.174 against the exit 0.289, -11.45 +- 0.82 points (4,000 pairs); keeping is ahead on 10 of 80 boards.
   - the 43 st11k exits: list-keeping moves 0.287 against the exit 0.438, -15.12 +- 1.04 points (1,984 pairs); ahead on 4 of 43. Asking uni6x first would change nothing, because it has no advice there.
   - the 61 forced exits with the 16384 off its corner, traced back to the latest board with two or more list-keeping moves (1 board back in 44, 2 to 5 back in 17; chosen by st11k 22, the search 21, uni6x 18). On the 36 where another list-keeping move had a lower chance of a forced exit over the spawn (0.15 against 0.56): the safer move 0.129 against the played 0.214, -8.42 +- 0.93 points (2,304 pairs); ahead on 8 of 36.
7. So the uni6x-stage exit line is closed. Where uni6x is silent its list is a poor guide, and the moves the player makes there are better than staying in the list. The loss of 11.34 point 2 is decided earlier, by how the 16384 comes off its corner.
8. Where the 16384 comes off its corner (dropstat cleave and cleaves, lean_sq/cleave_sum.txt, cleaves_sum.txt, p4.txt; SQ/pi/cl.py, cls.py, p4pool.py, p4pair.py). A leave is a played move that takes the 16384 from a corner to a cell that is not a corner. A build leave is one where a merge making 512 or more follows within 4 moves. A game's first leave is almost always early and harmless: 20,409 games first leave before 23552, and 99.9% of them return to a corner. From 28928 there are 23,766 leaves, 22,582 of them in sq8y's stage, where games win 0.975 to 1.000. Behind the 217 exits of point 2 (the last leave before the exit, with no return in between): st11k chose the leave in 130 (uni6x stage no build 62, build 46, st11k stage no build 22), no table in 52 (38 forced), uni8q in 11.
9. The no-build leaves are right moves. All 919 below 32640 were played out with stack5 (key 5ba50e4da816, both arms on the same conf), the played move against every corner-keeping move, 16 seeds each, 25,728 pairs. Keeping wins 0.320 and the played leave wins 0.404, so keeping costs -8.35 +- 0.26 points. Keeping is ahead on 113 of 919 leaves. By who chose the leave:
   - st11k, uni6x stage: 124 leaves, -21.84 +- 1.06 points.
   - st11k, st11k stage: 60 leaves, -18.52 +- 1.34.
   - uni8q: 196 leaves, -9.89 +- 0.60.
   - uni6x: 337 leaves, -6.75 +- 0.42.
   - no table: 200 leaves, -0.69 to -3.40, on near-dead boards that win 0.003 to 0.116 either way.
   On the 388 leaves with a single corner-keeping move the cost of keeping is -16.35 +- 0.56. Even the best-looking keeping move per leave is -1.84 points, and that number is biased upward. In a split by seed halves, 54 of the 225 cells ahead in one half are also ahead in the other, so a few leaves may truly favour keeping. This agrees with 11-21's freeze test (-12.8): moving the 16384 off its corner is part of good play here, and st11k's leaves are its strongest choices.

### 11.35 Where the rank 1-2 games separate from the rest (Lean agent, 2026-11-27)

Sample: the 28,000 base games of 11.34 (conf a81d905e0877). Cases are the 217 rank 1-2 games (an in-list arrival, then an exit with the 16384 off its corner): 171 in uni6x's stage and 46 in uni8q's. Controls are the 25,800 games that arrive in uni6x's list and never exit (3,000 of them for the move-level files). Tools: `dropstat winfeat` (features of the first board at each tile sum, and the empty cells before each merge) and `dropstat decs` (every move with its source table) in src/bin/dropstat.rs; SQ/pi/sep.py to sep4.py, onset.py, shape.py, onb.py and jam.py; files lean_sq/sep*.txt, onset.txt, shape.txt, onb.txt, jam.txt.

1. Nothing separates the cases before the end of the 2048 build. At 28672, 29696 and every 256 of tile sum from 24576 to 30464, none of eleven features differs with |z| of 2 or more: empty cells, the 16384 in its corner, chain length, order breaks, the place of the 8192 and the 4096, big tiles off the chain, small tiles. The empty cells before every merge making 512 or more agree too. The layout of the six largest tiles, the next three, the empty cells and the small tiles agree within sampling. The same tables play both groups in the same shares. With 171 cases a difference of AUC 0.59 would show at |z| 4, so a smaller one could hide.
2. The uni6x-stage cases separate at the 2048 cascade, at tile sums 30592 to 30847. 155 of the 171 exits fall at 30720 to 30975. The decisive move is the last move that breaks the structure (the 16384 off its corner, the 8192 off its edge, or a stranded tile of 256 or more) with no repair before the exit. 149 of the 172 decisive moves fall at 30592 to 30847. st11k chose 130 of them and the search 42. uni6x chose none.
3. The board is jammed when that move comes. On the 149 decisive boards there are 0.66 empty cells, against 2.76 on control boards at the same tile sum, and 59% sit under the controls' 10th percentile. The cascade is late: the 2048 is not made yet (largest tile under the 4096 at 2^10.02 against 2^10.52), and the chain is still long. The deficit builds over the last 30 moves only: -0.36 empty cells 20 to 29 moves before the decisive move, -1.17 at 10 to 19, -1.73 at 0 to 9, and 0 before that. The cascade from the first board at 30720 to the 2048 takes 22 moves at the median, against 13.
4. The spawns explain the jam. In 30592 to 30719 the cases drew a 4 on 11.49% of spawns, against 9.94% for the controls (z about 5). In every other window the shares agree within 0.13 points. A 4 spawn does not depend on the move, so this is luck. st11k plays 99.6% of the moves in that window for both groups. It is exact at its terminal values, and its away price was checked flat in 11.29.5.
5. The uni8q-stage cases separate one stage later, at the 1024 cascade into the row at 31744 to 31808. The 2048 row is whole at 31776 in 57% of them against 97% of the controls. Their decisive moves are by uni8q (14) and the search (31).
6. The moves at the jam are right (p6, stack5 on both arms, key 5ba50e4da816, 16 seeds per alternative, 8,384 pairs; SQ/pi/p6pool.py, p6pair.py, lean_sq/p6.txt). Every other legal move against the played one: -26.31 +- 0.60 points over 299 boards. st11k's move into the jam -28.60 +- 0.89 (138 boards), its first move on the jammed board -26.60 +- 0.89 (126), the search's decisive breaks -4.41 +- 2.64 (14 boards with an alternative; 27 of the 41 were forced). Some other move is ahead on 52 of 299 boards, the noise level of p4.
7. d8 against us at the same cascade (SQ/pi/casc.py, casc_sum.py, lean_sq/casc_sum.txt; 26,363 of our base games and 934 d8 games from empty reach 30720). We die in 30720 to 31743 in 2.28%, d8 in 0.32% (3 games). Our death rate rises with the 4 spawns of 30592 to 30719: 1.45, 1.78, 2.50 and 3.23% for 4 shares under 0.06, 0.06 to 0.10, 0.10 to 0.14 and over 0.14, a slope of +0.274 +- 0.045 points per extra 4. d8's bins read 0.00, 0.34, 0.00 and 0.91% (slope +0.10 +- 0.12): its worst bin is under our best, and its own sensitivity cannot be measured on 3 deaths.
8. d8's cascade is longer and fuller, not shorter. From the first board at 30720 to the 2048 merge d8 takes 23 moves at the median (p90 29) against our 13 (p90 18). Before the merge making 64 it has 0.32 empty cells against our 1.63, before the 128 merge 0.89 against 2.23. It visits 30.9 full boards a game in 30592 to 30847 against our 13.7, and dies 7 times less. At 30720 both hold about 12 tiles under the 2048, but d8's unbroken run down from the 1024 is 5.95 tiles against our 7.74. Our plan is one snake: 16384 8192 4096 1024 on one edge, 512 256 128 64 back along the next row, and every small tile fed to the single end of that row, so the 2048 needs about 8 merges in one sequence through one feed cell. d8's plan is the 2x2 corner block 16384 4096 / 8192 1024 with two short branches into the 1024 (512 256 along one edge, 128 64 along the other), so a spawn that blocks one branch leaves the other open.
9. Exact cascade solves by plan (SQ/pi/caspool.py, gen2b.py, cas1.sh to cas3.sh, casreal.py; lean_sq/cas1.out to cas3.out). blkud G 6 (tiles of 64 and more listed), arrangements as seen from 30592 on 939 games of each player, target 11 (the 2048) without the dup shortcut, hcap 80, scap 31232, u16, exits at 0, each plan valued at its own 939 real entries (the first board at 30592). The spawn rate comes from G2048_P4. Exits at 1 give 1.000 for every plan, so only the lower bound informs.

   | plan | arrangements | 2048 made, P4 0.1 | P4 0.2 | drop | 2048 made with the 16384 and 8192 as a corner pair, P4 0.1 | P4 0.2 | drop |
   |---|---|---|---|---|---|---|---|
   | ours (snake, one feed cell) | 118 | 0.99037 | 0.96585 | 2.45 | 0.97661 | 0.93077 | 4.58 |
   | ours with two branches from the hub | 210 | 0.99040 | 0.96593 | 2.45 | 0.97662 | 0.93081 | 4.58 |
   | d8 (2x2 block) | 101 | 0.99285 | 0.95703 | 3.58 | 0.99285 | 0.95703 | 3.58 |

   Real play on the same games: ours makes the 2048 in 0.98935 and with the corner pair in 0.97977, d8 in 0.99361 and 0.99361.
10. Reading. The two-branch feed inside our frame is worth +0.003 points at the normal rate and nothing under more 4s: exact play barely uses it. d8's block is not more robust in making the 2048 (its drop is 3.58 against our 2.45). The difference is the corner: d8 never loses the 16384 and 8192 corner pair, while our frame makes 1.4 points of its 2048s away from it at the normal rate and 3.5 points at P4 0.2. So the 4s hurt our frame through the forced corner break when the feed row jams, which is what the decisive breaks of point 2 are. The lists come from 939 games and exits count 0, so the values are lower bounds (real play beats the structure value by 0.3 points); a one-move ring for each plan (5.3e10 and 8.5e10 states) checks the coverage.
11. Plans that keep the corner pair inside our frame (SQ/pi/genvar3.py, cas5.sh, cas5play.sh; lean_sq/cas5.out, cas5play.out). Five plans on the same tile sets, solver and settings as point 9 with the corner-pair win: ref (our snake), a (the 1024 under the 4096), b (the 1024 under the 8192), c (16384 8192 / 1024 4096, d8's block in our frame), d (the 1024 under the free top-right cell). Each list is the plan's top fixed with the real lower tile sets anywhere in rows 0 to 2 (23,780 arrangements, 3.3e10 states). A first version on 5 cells next to the 1024 gave 0.409 on ref against 0.977 on the real list, because 15% of real cascade boards hold a chain tile in row 2; it measured list size and was dropped. The entries are our 938 real entries in the frame with the chain laid largest first along each plan's order (small tiles and empty cells kept). Each mask was played 8 times per entry (dropstat maskplay) and its home end boards checked against uni6x's list.

   | plan | exact, P4 0.1 | played | home end boards in uni6x's list |
   |---|---|---|---|
   | ref | 0.97325 | 0.97295 | 100% |
   | a | 0.92049 | 0.92018 | 65.5% |
   | b | 0.67048 | 0.67791 | 100% |
   | c | 0.45395 | 0.46002 | 0% |
   | d | 0.71165 | 0.69909 | 42.9% |

12. Reading. This family cannot rank the plans. Every variant is played from the snake's entries and the snake's feed order re-laid into its top, so each value mixes the plan with a mismatched entry. The laboratory measured that mixing at about 10 points, and c at 0.454 against d8's own block at 0.993 on its own lists (point 9) is that effect. The P4 0.2 solves carry the same bias, so they were cancelled. The corner-pair line inside our frame closes as not testable from our entries: a plan that keeps the pair needs entries that its own upstream play builds, which means a whole-frame change from much earlier, and the cross-play result rules that out as a local table. The probe tools stay: dropstat maskplay matched the exact value within 0.01 on every plan.
13. Whole-game frames in the exact 3x3 model (src/bin/lab33f.rs, a copy of lab33 with the 4 rate from G2048_P4; lean_sq/lab33f_{8,9}_p0.{1,2}.txt). From an empty board, each frame restricted from the start: a move whose afterstate leaves the frame is not allowed, and a board with no allowed move is lost. Frames on the chain tiles (2^G and more): snake (a non-increasing prefix of the fixed path 0 1 2 5 4 3 6 7 8), chain (one non-increasing line of any shape from a corner that holds the largest: one chain, one feed end), block (the largest tiles in the 2x2 corner block, the largest in the corner, tiles outside only once the block is full and none larger than its smallest, two short branches along the edges). 3x3 to 512 is 14.3 million states and runs in 9 s; no larger model exists in the lab, and a 3x4 one would not fit 3 GB.

   | target, G | frame | P4 0.1 | P4 0.2 | drop | loss growth |
   |---|---|---|---|---|---|
   | 512 | optimum | 0.7368 | 0.5678 | 16.9 | x1.64 |
   | 512, G6 | block | 0.7321 | 0.5525 | 18.0 | x1.67 |
   | 512, G6 | chain | 0.4515 | 0.3211 | 13.0 | x1.24 |
   | 512, G6 | snake | 0.3476 | 0.2123 | 13.5 | x1.21 |
   | 512, G5 | block / chain / snake | 0.7244 / 0.3200 / 0.2482 | 0.5339 / 0.1916 / 0.1127 | 19.1 / 12.8 / 13.5 | |
   | 256 | optimum | 0.9957 | 0.9810 | 1.5 | |
   | 256, G6 | block / chain / snake | 0.9926 / 0.9926 / 0.9360 | 0.9674 / 0.9674 / 0.8846 | 2.5 / 2.5 / 5.1 | |
   | 256, G5 | block / chain / snake | 0.9895 / 0.9219 / 0.8234 | 0.9569 / 0.8698 / 0.6776 | 3.3 / 5.2 / 14.6 | |

   Where the losses happen (512, G6, P4 0.1): every frame loses mostly in the last build, tile sums 448 to 575 (optimum 0.252, block 0.251, chain 0.512, snake 0.451). The snake also loses 0.058 at 256-319 and 0.125 at 384-447 (the carries of the 256 and the 128). Losses where every legal move breaks the frame: snake 0.029, chain 0.008, block 0.0003; the rest are boards with no legal move. Feed-cell 4s (empty cells next to a chain end): for the block a 4 there costs 0.037 against 0.005 elsewhere and carries 11.1 of the 21.1 first-order points; the single-line frames fill most of the 3x3 board with chain, so their feed cells hold under 7% of the spawns and the measure does not compare across frames.
14. Reading. On 3x3 the block absorbs 4s no better than the optimum: it is the optimum's shape there (within 0.5 points at P4 0.1, 1.5 at 0.2) and its drop tracks the optimum's. The single-line frames already lose 28 to 39 points at the normal rate to 512. Their extra fragility under more 4s shows only where their value is high (256, G5: snake 14.6 and chain 5.2 against block 3.3; at G6 chain and block are equal at 2.5). So the lab supports "a frame far from the optimum is more fragile to 4s", not an absorption that belongs to the block. That agrees with point 9 on the real board: d8's own plan is not more robust in making the 2048 (drop 3.58 against our 2.45). The d8 edge is then its value at the normal rate, in point 9 the corner pair it never loses, not its response to 4s. The 3x3 model is a squeeze model (a single line fills the board), so it is weak evidence for or against a frame-level line on 4x4.
15. The targeted ring at the end (sqX: sq8y's top from 32740 with the 501 arrangements that real list-exit moves reach, lean_sq/arrX_all.bin, sq8y's flags; SQ/pi/ring_d.sh). Solve 3,235 s, anon 11.5 GB (layers streamed with the s+4 layer mapped), 5.6 GB of masks. Pair on the 50,948 base-trace entries at 32640, seed 1127, luck_v43b on both arms (the control replayed on v43b is byte-equal to the v41c control), sqX asked before sq8y: 32768 0.8622 against 0.8618, paired +0.033 +- 0.020 points (59 gained, 42 lost); 1,603 games play differently, the first difference at 32740-32775 in 866 (net +4) and at 32776 and up in 737 (net +13). A small positive at 1.7 standard errors; the arm's peak was 4.0 GB against the control's 3.3.

### 11.36 The feed-cell 4 in the last squeeze (Lean agent, 2026-11-27)

Source: data's 301,704 real afterstates at tile sums 32740 to 32767 of the 28,000 base games from empty (S/opt3/xv/aft_top.txt), with sqX's exact value of both spawn children of every empty cell (lean_sq/sqX_xv_probe.txt); SQ/f4/f4a.py to f4e.py. The feed cells are the empty cells beside the end of the chain; "end 2" means the chain ends in a 2.

1. The cost is concentrated. A 4 in place of a 2 on a feed cell at end 2 costs +6.70 points on average (16.5% of the spawns), but 5.5% of these spawns lose 0.8 or more of the value (0.947 to 0.026) and carry 5.0 of the 6.7 points.
2. What separates them is burial: the 4 takes the last free cell beside the end 2 (no other empty cell and no 2 beside it) and has no 4 beside it. Burial without a merge for the 4 holds 6.34 of the 6.70 points.

   | board after the 4 | share of the end-2 feed spawns | drop | kills (drop 0.5+) | carries |
   |---|---|---|---|---|
   | buried, the 4 cannot merge, board full, no other merge (certain death) | 0.0395 | +88.8 | 0.950 | 3.50 |
   | buried, the 4 cannot merge, one hole left, no other merge | 0.277 | +5.3 | 0.054 | 1.48 |
   | buried, the 4 cannot merge, board full, another merge | 0.153 | +8.0 | 0.056 | 1.22 |
   | buried, the 4 cannot merge, one hole left, another merge | 0.090 | +1.6 | 0.001 | 0.15 |
   | buried, the 4 merges with a 4 beside the hole, board full | 0.286 | +1.1 | 0.002 | 0.32 |
   | the 2 keeps a way (another empty cell or a 2 beside it) | 0.152 | +0.2 | 0.002 | 0.03 |

   The first row is pure board logic: an afterstate with one empty cell, no two equal neighbours and no 4 beside the hole dies on a 4 (a full board with no equal neighbours has no move), so its exact value is 0.9 V(with the 2). Proved: MATH.md Lemma 152 (Burial.lean `full_dead`, `burial_corner`).
3. No earlier move avoids them inside the list. The played moves in the domain are sqX-optimal (summed regret 0.004 points a game over 297,953 decisions). The certain-death afterstates are 3,550 visits in 3,314 of the 23,871 games of the domain; the game ends there in 9.7% (1.44 points of the win per game of the domain, 13% of its losses); the played move was worth 0.76 and the best other move 0.10. Back from the first such visit the exact board value is 0.906 at 12 moves, 0.885 at 6 (the domain's level), then 0.881, 0.871, 0.860, 0.848, 0.836 and 0.784 at the move. The worst spawn is the last one before the move in 68% of the games; it is a 4 in 61% (base rate 10%) and a 4 away from the feed cells in 50% (base rate 5.8%). So the certain-death afterstate is the forced answer to a 4 that landed away from the chain end 1 to 5 spawns earlier.
4. The other moves at those decisions are valued truly (SQ/f4/f4f.py, f4g.py, p7pool.py, p7pair.py; lean_sq/p7_*). Of the 4,489 other legal moves at the 3,432 joined decisions, 4,488 stay in sqX's list and 1 leaves it, so the 0.10 is no list exit at 0. On the 1,321 distinct boards, 987 other moves are valued exactly 0; board logic proves 798 of them dead (one hole, no equal neighbours, neither a 2 nor a 4 beside it). The rest were played for real against the played move (stack5 on both arms, 16 seeds, 17,232 pairs): moves valued 0 by sqX and not proven dead win 0.000 (3,024 games); moves valued under 0.3 win 0.088 against sqX's 0.089; moves at 0.3 to 0.7 win 0.508 against 0.516; the played move wins 0.640 against sqX's 0.643. Real play of the other move against the played one: -44.46 +- 0.44 points. So sqX's values hold in real play in every band, also where a tile of 256 or more shifts inside the list.
5. A list rule does not shrink the stores (dropstat rulecov; lean_sq/rulecov.txt; 8,000 base games). Rule: the target move if one exists, else every move that stays in the arrangement list. Its set equals the table's allowed set on 12.5% of the visits for sqX, 4.7% for sq8y and 16.7% for uni8q; the table chooses among the rule's moves on 84.1%, 94.1% and 83.3% of the visits (76.6%, 91.3% and 81.4% of the distinct boards). These lists fix only the tiles of 256 and more, so nearly every legal move stays inside, and a board with an empty cell always has two legal moves or more: the tables' knowledge is the choice among moves of the small tiles.

### 11.38 The last squeeze as a small game: safe moves, the price of the fourth, and what sqX's ring holds (techniques agent A, 2026-11-27)

Reads of existing traces and exact values only (no play was launched). Files: /mnt/steamlibrary/g2048math/techA/sqx. Samples: the 28,000 base games (conf a81d905e0877), 944 d8 games, Lean's ring pair (ring0b = stack5 with sq8y, ring1 = sqX asked first, the same 50,948 entries at 32640), Lean's f4_path.pkl, data's entry values.

1. The holes are not a property of our layout. At tile sum s a board needs at least popcount(s) tiles. Debt = tiles minus popcount(s), the material not merged yet. In 32736 to 32767 we hold a debt of 2.25 and 1.76 holes, d8 2.37 and 1.63. We stand on a one-hole afterstate 14.8 times a game in 32640 to 32767, d8 16.0 times. With the chain end 2 beside the hole: 3.05 against 3.37. Certain death by a 4: 0.243 against 0.203 a game. (holes.py, debt.py; ours 12,000 and 8,000 games.)
2. On the certain-death boards nothing else can be played. Of the 3,550 boards before a certain-death afterstate, 4 have a legal move that shifts a large tile. 2,767 have two legal moves, 451 three, 332 four. Both large rows are full. The best other move's 0.10 is an in-list value. (k1look.py.)
3. The entry decides 1.2 points. Exact sq8y value by the arrangement of the 7 large tiles at 32640: main family (16384 8192 4096 2048 / 1024 512 256, free cell beside the 256) 84.4% of entries, 0.8767 (real 0.8757). Free cell beside the 1024: 9.5%, 0.867. Free cell in the top row: 3.2%, 0.63 to 0.66. All entries: 0.8645. No listed arrangement leaves a free 3 by 3 square. (fam.py.)
4. The exact small game of the last build (mini.py and mini2.py, two programs, same value on the frozen strip). The 7 large tiles stand still, the other 9 cells hold a 128 beside the 256 and must make the 256, spawns 0.9 and 0.1.

   | free cells | moves allowed | P(256 made) |
   |---|---|---|
   | strip (2 by 4 and the cell beside the 256) | all four, large tiles as walls | 0.99657 |
   | 3 by 3 square | all four, large tiles as walls | 0.99574 |
   | strip | only moves that shift no large tile (L, U, R) | 0.78226 |
   | 3 by 3 square | only moves that shift no large tile (L, U) | 0.00000 |

   The shape of the free cells does not matter: with four moves both are won 99.6%. The count of safe moves is everything: four moves 0.997, three 0.782, two 0. A move is safe only if every line that holds a large tile is packed against the wall the move goes to. Eight tiles fill two rows at most, so three safe moves is the maximum for any layout, and our strip has them. The square squeeze is closed on this mechanism.
5. The fourth move is worth 21 points in the small game, and each use costs a column. The table reads 0.877 on real entries, 9.5 points above the frozen strip, and it buys them with moves of large tiles. In real play these are escapes and not there-and-back excursions: 0.32 shifts a game before 32768, back on the same arrangement within 4 moves in 4.5%. 80.5% of games never shift a large tile and win 0.883. One shift: 14.9%, 0.859. Two to four: 3.8%, 0.636. Five or more: 0.9%, 0.49. The reason is geometric. A move away from the large rows packs every tile down, so every hole afterwards lies in a cell that a large tile left, and the spawn must take one. That column stays shifted. (excur.py, 12,000 games.)
6. What sqX adds to sq8y. 1,603 of the 50,948 games differ. In 1,215 the arm never stands on a new arrangement: arm 1,039 wins, control 1,042. Those are reorderings of near-equal moves inside sq8y's list. In 388 the arm steps onto a new arrangement: arm 377, control 357, net +20, the whole gain. 340 of these steps merge two 128s (189 games, net +15) or two 256s (151, net +4) at tile sum 32768 or more. 49 of the 501 new arrangements are used, 10 of them carry 299 steps, and 281 stretches off the list last one move. The first different move comes 4 moves before the step at the median: sqX first brings the pair together, then merges. (sqdiv.py, sqdiv2.py, sqexit.py.)
7. The plain rule is not sqX. "From 32768, merge the two 128s or 256s where they stand" is on offer on an unlisted arrangement in 9,366 control games. In 8,384 of them neither arm plays it, and both win all but 10. The merge pays only where the list has no winning line left. Telling those boards apart needs a value, or a forced-win search to the doubled 1024 with the large tiles free. So a small store for sqX's gain = its masks on the 49 arrangements real play steps onto and on the boards up to 4 moves before the step. (casrule.py.)
8. Every carry is the same squeeze. Deaths by final tile sum in 20,000 base games cluster in the 512 around each carry: 172 games (0.86%) at the 16384 carry, 169 at 24576, 188 at 28672, then 417 in 30720 to 31743, 875 in 31744 to 32639 and 2,411 from 32640. The 69 deaths at the 16384 carry in 8,000 games are strip boards without the 16384, with one hole on each of the last 12 boards. No squeeze table plays there. (carry16.py.)

Reading. Inside the strip the last build is solved, and d8's square faces the same holes. The lever that is left in the squeeze is not a move inside the list. It is the entry (point 3) and the stages before, where the same squeeze kills at every carry.

### 11.37 A square-frame table plan from d8's real boards (Lean agent, 2026-11-27, sizes only, no solve)

Source: d8's 976 games from empty (macroxue/run/mx_d8_n*.bin); SQ/d8/d8pools.py, d8size.sh; lean_sq/d8size.txt, d8_30720.bin, d8_31744.bin, d8_32640.bin and their entry files.

1. d8's frame. The four largest tiles hold the 2x2 corner square: `16384 8192 / 4096 1024` at 30720, `16384 8192 / 4096 2048` from 31744. The next tile sits beside the 8192 on the top row or under the 4096 in the first column, each in half of the games (the 512 at 30720 and 31744; at 32640 the 1024 and 512 fill the third row in 51.6% and the third column in 48.3%).
2. Our lists hold none of it: uni6x holds 217 of d8's 955,891 boards from 30720, uni8q 0 of 503,076 from 31744, sq8y and sqX 0 of 110,987 from 32640. The frames differ in the cells of the 4096 and the 2048 (second row against the top row), so no slide of a nearly full board converts one into the other: a square table cannot hand over to our squeeze tables, and the mixing cost of 11.33 is the whole value. The square needs its own tables to the end.
3. Sizes, each with the flags of our table of the same stage and exits at 0:

   | stage | list | arrangements | states | memory |
   |---|---|---|---|---|
   | cascade, G 6, 30592 to the 2048 | d8's real list | 101 | 3.4e9 | 0.5 GB |
   | the same with a one-move ring | | 1,185 | 5.3e10 | 7.2 GB |
   | endgame, G 6 from 30720 (uni6x's flags) | seen 3 times or more (99.98% of the boards) | 857 | 2.1e10 | 1.0 GB |
   | the same with uni6x's ring 3000 8 | | 21,458 | 6.9e11 | 29 GB |
   | last stage, G 8 from 31744 (uni8q's flags) | all seen | 104 | 2.3e10 | 1.1 GB |
   | final squeeze, G 8 from 32640 (sq8y's flags) | all seen | 63 | 1.1e9 | 0.1 GB |
   | the same with a one-move ring | | 881 | 2.1e10 | 1.7 GB |

   For comparison our uni6x has 28,234 arrangements and 1.1e11 states, uni8q 956 and 2.8e11, sq8y 5,271 and 1.8e11. d8 plays a much narrower set of arrangements, so its exact tables are 10 times smaller. All 977 boards of networks' pool_d8_30592.bin are in the cascade list.

### 11.39 Sizes of an exact squeeze table at the 16384 carry (Lean agent, 2026-11-27; numbered 11.38 in the messages of 16:50 to 16:54)

Source: our boards without a 16384 from tile sum 14336 in 8,000 base games from empty (SQ/c14/c14pool.py, c14size.sh; lean_sq/c14_pool.bin, c14_ent.bin, c14size.txt). The 16384 is made in 98.14% of the games; 83 of 8,000 (1.04%) end without it from 15360 (14 at 15360 to 15871, 33 at 15872 to 16383, 36 past 16384 in tile sum).

| form | list | arrangements | states | live memory | time on 4 cores |
|---|---|---|---|---|---|
| as st13c: G 6, cap 80, from 15360 (1024 under the carry), target 14, doubled 512s win, scap 16896 | seen 10 times or more (99.95% of the boards) | 650 in 72 families | 6.0e10 | 4.1 GB | about 55 min |
| the same, seen 3 times or more (99.98%) | | 918 | 8.0e10 | 5.5 GB | about 70 min |
| as st12i and st11k: from 14592 (1792 under the carry), doubled 256s win | seen 10 times or more | 898 in 106 families | 1.4e11 | 4.1 GB | about 2 h |
| from 15360 with st11k's ring (8 tiles may move) or a narrow ring (4 tiles) | | 55,130 or 31,561 | 6.0e12 or 4.7e12 | about 300 GB | does not fit |

For comparison st13c has 420 arrangements and 3.07e10 states, st12i 476 and 4.2e10, st11k 15,769 with its ring and 1.5e11. The board holds no parked large tile at this carry, so the chain has more layouts; a ring must be cut to the most seen arrangements to fit.

Prediction, written before the solve (coordinator's order, from measured analogues in JOURNAL 2026-11-15 and 11-16):

| table | pairs | deaths in the stage, without and with | paired reach | paired win |
|---|---|---|---|---|
| st13c, carry at 24576, from the boards at 23552 | 16,224 | 1.98% and 1.33% (reach 25600) | +0.65 +- 0.14 | +0.43 +- 0.19 |
| st12a, carry at 28672, from the boards at 27648 | 7,940 | 2.15% and 1.41% (reach 29696) | +0.74 +- 0.20 | +0.63 +- 0.19 |
| st12i over st12a, from 26880 | 9,930 | | +0.13 +- 0.08 | +0.16 +- 0.07 |
| st14a, carry at 16384, from the boards at 15360 (the same table as this one, solved 11-15 on fewer games: 2.33e10 states; deleted 11-16) | 6,078 | 1.25% and 1.02% (reach 16896) | +0.23 +- 0.18 | -0.87 +- 0.57 |

st14a was closed on its win line, whose error was three times that of the later squeezes; inside a stack of four squeeze tables it read -0.49 +- 0.25 on reaching 24064. Its own stage read was positive and never tested with enough pairs. The later squeezes cut a third of their stage's deaths; st14a cut 18% (a third is within one error). Today 1.04% of the games end without the 16384 from 15360. Prediction: +0.2 to +0.35 points on making the 16384 from 15360 (central +0.25); on the win at most that times the 0.77 win rate from there, about +0.2, if the saved games are average afterwards.

Test, written before the solve: paired play from our real entries at 15360 with --stoptile 14 (the game stops when the 16384 stands), live player against live player plus the table. Entries: the first board at 15360 without a 16384 of each of the 28,000 base games (about 27,770), two seeds each, about 55,500 pairs. The st14a test gives a paired sd of 14.0 points a pair on the stage outcome (0.18 at 6,078 pairs), so the expected error is 0.06 points and the central prediction reads at 4 errors. Then both arms continue to the end from their own first board with the 16384, on the pairs whose stage outcome or 16384 board differs. The st14a test gives 44 points a pair on the win, so 55,500 pairs give an error of 0.19: the win line can confirm a sign, not a size of +0.2. Tech A's death boards at this carry are probed in the solve as gate boards.

### 11.40 Every carry is the same squeeze: the carry tax (techniques agent A, 2026-11-27)

Reads of the 20,000 base games (conf a81d905e0877, empty_4000_1 to 5) and an exact small game. Files: /mnt/steamlibrary/g2048math/techA/carry (collect.py, fam16.py, shifts.py, chosen.py, spawns.py, intable.py, gate14.py) and techA/sqx/mini3.py. A death "at a carry" has its final tile sum within 512 of it: 172 at 16384 (0.86% of games), 169 at 24576, 188 at 28672.

1. The strip sets the tax. With two full rows of large tiles, the other 8 cells must build the last tile of the chain. Exact small game with the large tiles frozen (three safe moves, the free cells start empty, spawns 0.9 and 0.1):

   | the 8 free cells must build | where it happens | P(built and merged), large tiles frozen |
   |---|---|---|
   | a second 32 | no carry (shown for the slope) | 0.99894 |
   | a second 64 | every carry from 16384 to 32640: the 8 largest tiles go down to the 64 | 0.98293 |
   | a second 128 | the last squeeze only: the 8 largest tiles go down to the 128 | 0.78226 |

   One more tile in the strip multiplies the loss by 13. Real play loses 0.86% at the 16384 carry, 0.85% and 0.94% at the two tabled carries after it, about 1.5% at each carry of 31744 to 32639, and 12.4% in the last squeeze. So at every carry our play is under the frozen bound, with a table or without one. The escapes (moves of a large tile) pay the difference.
2. The search-played carry dies like the tabled ones. Share of 4s in the last 5, 10, 20 and 40 spawns before the death: 0.33, 0.25, 0.19 and 0.15 at 16384 (search and frames), and the same at 24576 (st13c) and 28672 (st12i). The base rate is 0.10. Holes: 1.4 to 1.9 forty boards before the death, 1.0 five boards before.
3. At the 16384 carry the top row breaks late and by choice, and the choices are escapes. The four top tiles are in one edge line at the death in 102 of 172 games, 40 boards before in 135, 100 boards before in 151. In the last 120 moves, 107 deaths have no shift of a tile of 1024 or more, 54 have a chosen shift first (a legal move kept the row) and 11 a forced one. Passing games shift the top row in 9.4% of the 120 moves before the 16384. Exact chance to still have a move after the next 3 spawns: in the death games the shift 0.890 against 0.455 for the best row-keeping move, in passing games 0.999 against 0.818. Keeping is safer by 0.05 or more on 1.6% and 0.5% of the chosen shifts. A rule "never open the top row while a move keeps it" would trade a jammed strip for nothing.
4. Deaths outside the tables at the tabled carries. The death board's arrangement (tiles of 64 and up) is in the table's list in 149 of 169 deaths at 24576 and in 176 of 188 at 28672. Of the 20 outside at 24576, 16 were outside for more than 20 boards: most die after the 8192 is made, on the unmerged small tiles the squeeze left, in the gap before st12i starts at 26880.
5. The list a squeeze table at the 16384 carry needs (tiles of 256 and up, boards at 16128 to 16447 of 1,965 passing games): 4 arrangements hold 90% of the boards, 26 hold 99%, 75 hold 99.9%. The main one is the snake that turns back under the 1024 (8192 4096 2048 1024 / . . 256 512), 72.9%. 73% of the death boards are on the 99% arrangements. Lean's list for the solve (G 6, from 15360) has 650 arrangements.
6. What an exact table at this carry can show. Gate boards for Lean's solve: the last 60 moves of the 172 deaths (10,200 boards) and 23,258 boards of 300 passing games, each with the move played (techA/carry/c14_gate.txt). The read will be the regret of the played move under the exact table, deaths against passing games. Points 1 to 3 predict a small regret.

Reading. The losses before the last squeeze are a tax of about 1% a carry, paid at the same build each time, and set by the count of safe moves (11.38). The last squeeze pays 12% because its strip must make one more tile. A move rule for the search has no mistake to remove at the 16384 carry on these reads; the exact regret will confirm or refute that.

### 11.41 The square build: d8's method as laws, where our games can turn onto it, and a root rule for our search (techniques agent A, 2026-11-27)

Reads of traces (techA/square: look.py, walk.py, around2.py, frame.py, band.py, laws.py, badspawn.py, arrival.py). Sample: the 60 d8 games of mx_d8_n90001.bin (159,607 moves from the board where the 8192 first stands beside the 16384 to tile sum 30720), 300 of our base games for the arrival and 20 to 60 for the move counts. The same counts on all 1,014 d8 games wait in the planner for memory (tech_1127_170654). No play was run.

Words. The giants are the 16384 and the 8192. The frame: the 16384 in a corner and the 8192 beside it on the edge. T is the cell under the 16384 and S the cell under the 8192: the four cells are the square. The buffer is the two other cells of the giants' row. The band is the two columns under the giants (T, S and the four cells below them). The yard is the other six cells. Moves in the frame: W and N go toward the corner, E goes away along the giants' row, S goes away from it.

1. The method, as a player could follow it.
   - The giants never move. 0 shifts in 159,607 moves. The frame holds on every board.
   - Fill T and S at once and build there. After the 8192 the largest other tile first stands on T within 12 boards (median) and stands there for good within 110 (90% within 934, tile sum 26,668). From 27136 the third tile is on T on 98% of boards and the fourth on S on 96%. The tiles on T and S grow by merges and do not leave: they leave or shrink on 0.7% of moves.
   - Keep the buffer filled with small tiles. The giants' row is full on 88% of boards, and the two buffer tiles together are worth 155 on average, against 2,194 for the tile on T. The buffer is not part of the chain. Its job is to lock the row.
   - Play E only when the giants' row is full: 26,760 of 26,760 E moves, and the row under it is full too on 99.6%. On the 27,779 boards where E would shift a giant, d8 played it 0 times.
   - Play S only when the band is full: 24,845 of 24,845 S moves, none of which shifts a band tile. On the 52,293 boards where S would shift a giant, d8 played it 0 times. The band is full on 77% of boards.
   - With both locks all four moves are in use: W 0.335, N 0.342, E 0.168, S 0.156. The fourth move keeps the square on 60% of boards. Ours uses three: W 0.29, N 0.35, E 0.36, S 0.003, and S keeps our giants on 10% of boards.
   - Below T and S no order is required. The band reads in ladder order (T, S, then the pair under them, then the last pair) on 37% of boards.
   - The cascade. The ladder is T, S, then the pair under them. When that pair merges, its tile stands under T. d8 walks it under S with E and W on the two lower rows (the two upper rows are full, so they do not move), lifts it into S with N, and merges S into T with W. The 4096 is made on T this way, and later the 2048 on S.
2. The exceptions.
   - E that changes T or S: 342 of the 20,437 boards where it was possible (1.7%). The tile on T steps one cell aside, a small tile spawns on T or S (134 times in 60 games, 11 of them a 4), and the cell holds a head tile again after 10 moves at the median (75% within 22).
   - A large tile in the buffer. Just after the 8192 the largest other tile stands on the giants' row on 43% of boards, and the buffer holds a tile larger than S's on 10% of all boards. d8 does not move it. A tile of the same size is brought under it and lifted into it with N, so the buffer feeds the chain later.
3. Why it pays: the fourth move again (11.38). In our row frame the four largest tiles fill the top row, each column has a giant on top, and S needs all four columns full. In the square the giants top two columns only, and the two locks need two buffer tiles and a full band. So d8 has four usable moves on 60% of boards during the builds, and we have three. At the last squeeze d8's eight largest tiles also fill two rows, the fourth move is gone, and it loses 14.2% there against our 11.5%.
4. Where our games can turn. On the board where the 8192 first stands, our games are in the frame on 94% (99% 100 moves later), with 6.4 empty cells and no other tile above 64 (mean 15). d8's are in the frame on 100%, with 3.7 empty cells and no other tile above 64. So every one of our arrivals is a square start, and nothing has to be undone. The frames part in the next 100 moves: by then our largest other tile (128 to 256) stands on the giants' row in 74% of games and never on T, and the tile on T is worth 10. d8's stands on T in 48% and the tile on T is worth 98. After 400 moves ours is a 512 on the row in 100%. A later turn is still d8's own practice: in 22% of its games the largest other tile is still on the row after 400 moves, and it is absorbed as in point 2. The cost of the turn is downstream: our tables from 26880 on are row lists and hold no square board, so the square is played by the search until square tables exist (Lean).
5. The root rule for our search (spec, not coded): G2048_SQUARE=FR[:HI[:KT[:KB]]], defaults FR 0.02, HI 30720, KT 6, KB 7. Off by default, the same bytes when off.
   - Gate. The board holds exactly one 16384 and one 8192 and no 32768. The 16384 is on a corner c0 and the 8192 on an edge neighbour c1. Tile sum under HI. T = the other neighbour of c0. S = c1 + (T - c0). B1 = c1 + (c1 - c0), B2 = B1 + (c1 - c0). The rule runs before every other source of moves (as G2048_F12 does), so that a row table cannot answer first.
   - For each legal move m with afterstate a: keepG = a[c0] is the 16384 and a[c1] the 8192. keepTS = b[T] < 2^KT, or (a[T] >= b[T] and a[S] >= b[S]). line = max(a[B1], a[B2]) >= 2^KB and max(a[B1], a[B2]) > a[T]. head = a[T] is the largest tile of a under the 8192. second = a[S] is the second largest. rowfull = a[B1] and a[B2] are not empty. bandfull = the six band cells under the giants are not empty.
   - Choice. sc = the search's root scores (s.scores(b, ply)). M1 = the legal moves with keepG; if none, the rule does nothing. M2 = M1 with keepTS, or M1 if none. M3 = M2 without line, or M2 if none. From M3 drop the moves whose next-tile death chance is 0.5 or more if another stays (the dvwin test). best = the top score in M3. Among the moves of M3 with sc >= best - FR |best|, play the one with the largest (head, second, rowfull, bandfull), ties by score.
   - Log "square g moves board nd flags" when the move differs from the search's own, srclog code 17, and a count line at the end. A game with no fire must equal the base bytes.
6. The test, written before any run. Pool: our own boards at the 8192 arrival (techA/square/own8192arr.bin, from the 20,000 base games; its extraction waits in the planner). Both arms on one binary, live conf, stop at tile sum 30720. Reads: the share of boards in the frame with the head on T and the share of S moves (the rule works if they approach d8's 98% and 0.16); the deaths before 30720 against the control's (our row games lose 2.47% of games in 24576 to 30719, d8 1.88%); and the exact value of the boards the arm hands over at 30720 on Lean's square tables against the control's boards on uni6x. The value function was never trained on square boards, so the death rate of the arm is the open number.

### 11.42 The gap to the record is at the carries, and the carry ledger (mathematics agent, 2026-11-27)

Files: /mnt/steamlibrary/g2048math/math2 (cp_ours.npy, cp_d8.npy, free8_64_values.txt, lad_*_values.txt), scripts in scratchpad math2 (carrypool.py, between.py, ledger.py, ledger2.py, failread.py, ladder.sh). Samples: 8,000 base games of conf a81d905e0877 from empty (76.00% win) and 1,016 d8 games (79.23%).

1. The record's own stage budget (its manual, S/dl2048/gd_help.md section 7.1, the first 32K progression chain of 1,500 games). After the 32768 the record goes on, and every further stage is the same kind of pass as the first: it ends with 14 tiles on the board. Success by stage: the 32768 from empty 1,315 of 1,500 (87.67 +- 0.85%); the 16384 beside it 1,144 of 1,315 (87.00 +- 0.93); the 8192 1,000 of 1,144 (87.41 +- 0.98); the 4096 864 of 1,000 (86.40 +- 1.08); the 2048 760 of 864 (87.96 +- 1.11). The five stages hold 8, 7, 6, 5 and 4 carries (cascades with 13 tiles on the board) and one final squeeze each. Regression of the loss on the number of carries: slope 0.00 +- 0.32 points a carry, constant 12.7 +- 0.45. So the record loses about 12.7% in the final squeeze and nothing measurable at the carries or between them.
2. The final squeeze is a law. Ours loses 11.55% of its entrants after the 128 is made (9.93 points of games), d8's 13.90%. The anonymous exact bound on our boards with the 256 just made is 0.868 (journal 2026-11-15). The record's 12.7% covers its whole stage. So no player is shown to pass the final squeeze better than we do, and the whole gap to the record (11.5 points) is before it.
3. Our budget around the carries. A carry at tile sum c (16384, 24576, 28672, 30720, 31744, 32256, 32512, 32640) is the cascade that makes the lowest tile of c. Its window starts at the first board whose tiles of 64 and more are exactly the binary expansion of c - 64, each once (8 tiles). In points of all games:

   | carry | lost before the window, more than 256 under the carry | lost before the window, within 256 | lost in the window or overdue | d8: before the window | d8: in the window |
   |---|---|---|---|---|---|
   | 16384 | 1.10 | 0.25 | 0.51 | 0.59 | 0.59 |
   | 24576 | 0.99 | 0.31 | 0.39 | 0.59 | 0.59 |
   | 28672 | 0.93 | 0.24 | 0.46 | 0.39 | 0.59 |
   | 30720 | 0.36 | 0.39 | 1.24 | 0.10 | 0.49 |
   | 31744 | 0.51 | 0.50 | 1.06 | 0.00 | 0.30 |
   | 32256 | 0.04 | 0.41 | 1.14 | 0.39 | 0.89 |
   | 32512 | 0.00 | 0.34 | 0.80 | 0.30 | 0.59 |
   | 32640 | 0.00 | 0.50 | 1.61 | 0.30 | 1.28 |
   | all | 3.93 | 2.94 | 7.21 | 2.66 | 5.31 |

   Final squeeze after the 32640 carry: ours 9.93 points, d8 12.80. Every game passes each window on a standard board (0 of 8,000 pass a carry without one).
4. One table for all eight carries. With the 8 tiles of 64 and more as anonymous blocks, the window of every carry is the same game: 8 blocks, 8 free cells, build a second 64 (`blk 4 6 8 --sym`, 2.81e9 states, 94 s, 1.2 GB). Its value is an upper bound of "carry made" from the board. Value from the empty region: best layout XXXX/XXXX 0.99864, median layout 0.98565, worst 0.93241. Our window boards stand on XXXX/XXXX in 92 to 99%.
5. The ledger: failure from the window board in %, real against exact bounds, on the boards in XXXX/XXXX.

   | carry | real, all boards | real, XXXX/XXXX | blocks frozen | top row fixed | corner square fixed | all free |
   |---|---|---|---|---|---|---|
   | 16384 | 0.52 +- 0.08 | 0.33 | 0.67 | 0.67 | 0.31 | 0.14 |
   | 24576 | 0.40 +- 0.07 | 0.26 | 0.64 | 0.64 | 0.28 | 0.13 |
   | 28672 | 0.49 +- 0.08 | 0.36 | 0.64 | 0.64 | 0.28 | 0.13 |
   | 30720 | 1.32 +- 0.13 | 1.18 | 0.67 | 0.67 | 0.30 | 0.14 |
   | 31744 | 1.16 +- 0.13 | 0.92 | 0.69 | 0.69 | 0.32 | 0.14 |
   | 32256 | 1.26 +- 0.13 | 0.91 | 0.66 | 0.66 | 0.29 | 0.14 |
   | 32512 | 0.90 +- 0.11 | 0.54 | 0.66 | 0.66 | 0.30 | 0.14 |
   | 32640 | 1.84 +- 0.16 | 1.48 | 0.91 | 0.91 | 0.43 | 0.18 |

   "Corner square fixed" keeps the blocks of cells 0, 1, 4, 5 (the two largest and the two under them) and lets the four others move. "Top row fixed" equals "frozen", because a block of the second row cannot fall without the top block above it. Summed over the carries in points of games: real 7.21, all-free bound 1.57. d8, on its own boards: real 5.31, all-free bound 2.69, and with its square fixed 0.41 to 0.55% a carry, which is what it plays (0.31 to 0.61% at the five carries to 31744).
6. Reading.
   - The freedom that pays at a carry is the right half of the top row. Fixing the corner square costs 0.15 points a carry against full freedom, and fixing the top row costs 0.5.
   - At the three early carries our play is at the bound with the corner square fixed (0.26 to 0.36 against 0.28 to 0.31). At the four carries from 30720 to 32512 it is at 0.5 to 1.2, worse than optimal play with every large tile frozen (0.66 to 0.69). The early carries are played by the search and by st13c and st12i, the late ones by st11k, uni6x and uni8q.
   - The games that fail a window die without a second 64: 0 of 41 at 16384, 2 of 85 at 31744, 3 of 91 at 32256 made one. They die 21 to 25 moves after the window board, 6 to 12 of tile sum past the carry, on a full board with the two large rows still in place. The boards they started the window from were good (anonymous failure 0.7 to 6.7%).
   - d8 plays its carries at the exact bound of its own frame. Its edge over us in the windows is at 30720 and 31744 (0.49 and 0.30 against 1.24 and 1.06).
7. What is at stake. If the four late carries were played at the level of our own early carries (0.3%), the windows would give back about 2 points of games. If every window were played at the all-free bound, 5.6. The losses before the windows (6.9 points, d8 2.7, the record about 0) are the other half and are not yet split by cause.
8. Why the late windows fail: the table values the escape low, it does not lack it (coordinator's question 2; scratchpad math2/failboards.py, escape.py; M/math2/fb_*.txt and fb_*.probe from `dropstat probe`). A shift is a legal move that changes the cells of the tiles of 64 and more. Boards of the window phase, games that fail the window and as many that make the carry:

   | carry | table | a shift is legal (failed / made) | every shift leaves the list | the table forbids every shift | a shift is played |
   |---|---|---|---|---|---|
   | 30720 | st11k | 92.8% / 94.6% | 1.7% / 0.0% | 74.1% / 79.6% (st11k silent on 20.1% / 15.2%) | 1.7% / 0.1% |
   | 31744 | uni6x | 95.4% / 91.8% | 0.1% / 7.0% | 91.5% / 91.7% | 2.3% / 0.1% |
   | 32256 | uni8q | 92.6% / 94.9% | 43.4% / 46.0% | 83.3% / 92.7% | 2.4% / 2.1% |
   | 32512 | uni8q | 91.4% / 97.2% | 35.9% / 45.1% | 87.1% / 95.8% | 2.4% / 1.3% |

   On the last 12 boards of the failed games a shift is legal on 88 to 94% of the boards and the table forbids every shift on 78 to 92%. At 30720 and 31744 the shifted board is inside the list (the one-move ring) and the table still forbids it. Its value there is low because the list ends one move further, at 0 (the edge effect of 11.33 point 2). At 32256 and 32512 the shift leaves uni8q's list on about 45% of the boards. The entry board explains almost nothing: the failed games' window boards have an all-free failure of 0.7 to 3.8% against 0.15 to 0.19% for the others, which accounts for under 5% of the failures. So the late-window loss is the list depth of the tables: excursions of the large tiles need at least two moves of list.
9. Where the 6.86 points before a window fall (coordinator's question 1). By stage they are in the table of point 3. By the kind of board the game dies on (K = the number of tiles of 64 and more on the last board): K = 7 holds 4.04 points (a 64 stands and a second is being built 2.95, no 64 yet 0.95, two equal large tiles 0.14), K = 6 1.16, K = 5 0.82, K = 8 with two equal tiles 0.45, K of 4 and less 0.37. Every death of the sample, anywhere in the game, is a board where the tiles under 64 jam before they make a 64 (their sum at the death has median 68 to 104). So the game is 512 rungs of 64 of tile sum, and rung m is the anonymous game "K = popcount(m) blocks, 16 - K free cells, make a 64". All deaths by K, in points of games: K = 9 (one rung, the last) 10.1, K = 8 (9 rungs: the eight windows and 32640 to 32704) 7.4, K = 7 (36 rungs) 4.1, K = 6 (84 rungs) 1.2, K = 5 0.8, less 0.4. d8: 12.1, 6.0, 1.8, 0.2, 0.2, 0.5. The exact bound for the K = 7 rungs is one more table (`blk 4 6 7`, 1.48e10 states, 5.7 GB), queued.
10. The ceiling (coordinator's question 3). After the 32640 carry our games convert 88.45%. With every window at the all-free bound (1.57 points lost) and nothing lost before the windows, 98.43% of games reach that point and 87.1% win. The record's 87.67 +- 0.85 is that number. With the windows at the bound and the losses before the windows as they are, 81.0%.

### 11.43 The drawbridge: the square rule in play, why our late carries cost twice the early ones, and how macroxue's road is built (techniques agent, 2026-11-27 evening)

Files: scratchpad tech2 (patch_sq.py, bl44sq, bin/luck_sq1, sqtest2.sh, sqread.py, run1.sh to run5.sh, trlib.py, winshift.py, winwho.py, wintail.py, holes.py, deaths.py). Samples: seed 1 of the stack5 control (fork replay on architecture's traces), the 20,000 control games for death sums, macroxue's source in M/macroxue/src.

1. The square rule in play (the test of 11.41 point 6). G2048_SQUARE is coded as specified and is byte-equal to the control when off (250 games). On 250 pairs forked at tile sum 24576, rule active to 30720:
   - Full rule (FR 0.02): head on T in 74% of games at 25600 and 94% at 28672, giants' row full in 94%. Reach 26624 62.4% against 96.8%. Reach 30720 20.4% against 94.8% (-74.4 +- 2.8). Win 0.4% against 76.4%.
   - Pin only (a move that shifts the 16384 or the 8192 is dropped, the search's best of the rest is played): 52 of 667,733 moves filtered. Reach 30720 95.6% against 94.8% (+0.8 +- 1.1), win +1.2 +- 1.65. This arm plays 24576 to 30719 by the search alone, because the rule answers before the tables.
   - Pin plus "the tile on T or S does not leave or shrink": reach 28672 48.4% against 96.0%. Plus the line ban: reach 26624 51.6%.
   - Reading: f94 values a row. Pinning the giants costs it nothing. Every constraint that turns the row into the square kills. With networks' retention test (f94 wins 1.64% from d8's boards) this is one fact: the square needs its own value. The rule is a frame builder and a behaviour policy, not a player.
2. Death census by carry (20,000 control games, death sum within 128 of the carry): 16384: 0.66%, 24576: 0.55%, 28672: 0.72%, 30720: 1.40%, 31744: 1.31%, 32256: 1.27%. Carries one level under a main carry (7 tiles of 64 and more): 22528: 0.20%, 26624: 0.25%, 31232: 0.23%, 32000: 0.24%, 14336: 0.22%. Before 16128 we lose 1.08%, spread over 12288, 14336, 15360 and 15872.
3. Our games walk into every carry on a full board. Mean empty cells on the first board at C - 128: 0.8 to 1.2 at the seven carries from 16384 to 32512 (1,000 games). At C - 16: 1.1. The counter needs 10 tiles there. We hold 15.
4. The drawbridge. Inside a carry window (11.42: the 8 tiles of 64 and more are those of C - 64) our play moves a block before the second 64 is made in 10.1% of windows at 16384, 24.8% at 24576, 46.0% at 28672, and in 1.2% at 30720, 2.5% at 31744, 1.5% at 32256, 1.6% at 32512, 4.1% at 32640 (2,000 games). The move is one column dropping by one cell. At 24576 and 28672 the blocks that move are the fourth tile of the top row and the tail under it, (1024, 64), in 56% and 78% of the escapes. Example: 16384 4096 2048 1024 / 512 256 128 64 / 4 8 32 4 / 2 2 8 4, the right column drops, 16384 4096 2048 2 / 512 256 128 1024 / 4 8 32 64 / 2 2 8 8. The tail now stands in the yard row. The yard's 64 merges into it sideways. The cascade runs along the second row, climbs into the top row through the third cell, and eats the dropped 1024 on the way. The new tile of the vacated corner ends as a small tile beside the new 8192.
5. Why the drawbridge is free at the early carries and closed at the late ones. It needs two chain tiles at the end of the top row: the dropped one, and the third cell through which the cascade climbs back. At 24576 the row ends 2048 1024 and at 28672 it ends 2048 1024 again. At 30720 it ends 4096 1024: one chain tile. At 31744 it ends 4096 2048: none. A drop then leaves the made tile under a dead corner cell for the rest of the game. That is our "open top row" class (6.2% of entries at 32640, win 0.766). The anonymous block bound of 11.42 does not see this price.
6. Where the tail stands at the window start (1,000 games): under the largest tile at 16384 (96%) and at 30720 (98%); under the fourth tile at 24576 (94%), 28672 (94%), 31744 (97%) and 32640 (85%); under a middle tile at 32256 and 32512 (65%). At 30720 st11k's list lays the tail under the 16384, where no column can drop.
7. The lock law, for any frame: a move is safe for a large tile if and only if the tile's line along that move is full, or the tile is packed against the wall it moves to. A row of four giants has three free moves and no drawbridge. A 2 by 2 corner square has two free moves, buys the other two with four lock cells each, and keeps the two end cells of the giants' row for chain tiles at every carry. So the square is the frame in which the drawbridge never closes. This is the reason for macroxue's road, in one sentence.
8. How macroxue plays the road (source reading: tuple.h, 2048.cc, node.h, plan.h). At the root it asks two exact tables, then searches.
   - Tuple11 (24.6 GB): five fixed cells, the square and the cell beside the 8192. The cell under that fifth one is the growing tile. The other ten cells are free with every tile up to 512. The table stores the exact chance to bring an equal tile beside the growing tile, with new tiles in the ten free cells only. Its move is played when the chance is above 0.1. The rank limits are relative to the smaller of the fourth and fifth tile, so the same table plays every carry and every carry under a carry.
   - Tuple10: the 3 by 2 block fixed, ten free cells, the exact chance to lay a ready chain of three under the block. Played when the chance is above 0.
   - Elsewhere: a depth search on a line score (per row and per column, rank times value, 12 times the drop for a rise, a bonus for equal neighbours), with a pass score that cuts weak lines.
   - Our road tables fix 7 or 8 chain tiles on listed arrangements. macroxue fixes 5 or 6 cells and solves the rest exactly. That is the measured gap of 11.42 in table form.
9. Two closed lines (2026-11-27 evening). (a) The search alone in the mid-game: pin arm at 2,000 pairs (search with pinned giants in 24576 to 30719, no table, frame or envelope): reach 30720 -1.40 +- 0.52, win -0.85 +- 0.65. The mid-game tables are worth 1.4 points of reach. (b) macroxue at depth 4 (tables and search) from 802 of our own 8192-arrival boards: win 74.6 +- 1.5% against 80.3 +- 1.4% for our control from the same boards. It loses 3.2% before 28672 and then passes 30720 to 31744 better than we do (1.7% lost against 2.7%). A hybrid would need its depth 8.
10. The tail's cell as an exact small game (tech2/mini_c.c, about 2 s a solve; frozen strip equal to tech A's 0.78226 on 1,379,606 states). Seven tiles frozen on the top row and three cells of the second row, the tail on the fourth cell of that row, new tiles in the nine free cells, empty yard at the start.
   - Road carry (a 64 on the slot, make the 128): tail at either end of the second row 0.98293 (failure 1.707%). Tail on either middle cell 0.99312 (failure 0.688%).
   - Last squeeze (a 128 on the slot, make the 256): end 0.78226 (failure 21.77%), middle 0.79466 (failure 20.53%). The last squeeze is tight by count (8 tiles in 9 cells), not by delivery.
   - Whole step (a 2 on the slot, the slot must reach 64 by merges on its own cell): slot at the end fails 0.159%, slot one cell in 0.004%.
   - Why. A tile in yard row 2 lands under a tail in column j after a slide only with exactly j tiles on its left (slide toward the 16384's side) or 3 - j on its right. Under a tail at the end the corner cell of the yard is the delivery cell, so it must be clean and the 64 must be the last tile of its row. Under a tail one cell in the corner cell is a parking cell: any small tile there stops the 64 on the right cell, and the other slide delivers too. Rule in one line: park in the corner, deliver beside it.
11. Where every lost game ends, by the state of the 64 level on its last board (tech2/census.py, 4,000 games of seed 1, 23.43% lost). A second 64 is being built with 9 tiles of 64 and more on the board (last squeeze): 8.78% of games. With 8 (the main carries): 6.62% (32640: 1.55%, 31744: 1.05%, 32256: 0.98%, 32512: 0.95%, 30720: 0.73%, 28672: 0.60%, 24576: 0.43%, 16384: 0.35%). With 7 (one level under a carry): 2.23%. With 6 or fewer: 0.78%. No 64 on the board yet (the first 64 of the next step is being built): 2.92%. Two equal tiles of 64 or more unmerged: 2.08%.
12. How the good row arises, as a move rule: on the last two cells of the second row, merge toward the end. Two equal tiles there merged toward the end leave the larger tile at the end, and the next smaller one then stands one cell in. With the second row laid from the 16384's side the late game runs 512 256 64 128 (31744), 1024 256 64 128 (32256), 1024 512 64 128 (32512), and the cascade of 32512 leaves 1024 512 . 256, which is already the good form for 32640 (1024 512 64 256) and for the last squeeze (1024 512 128 256). Each cascade ends with the new tile at the 16384's side of the second row, where it stays. The exact worth of each row is in the next section (mathematics).

### 11.43 The tail rule: at a late carry the 64 of the second row belongs one cell in from the end (mathematics agent, 2026-11-28, with the techniques agent)

Files: /mnt/steamlibrary/g2048math/math2 (abA_<c>.txt, abB_<c>.txt, nw_31744_*.txt, nl_31744_*.txt, p[AB]_<c>.probe); scripts in scratchpad math2 (mk_ab2.py, ab2.sh, nw2.sh, nw3.sh, nw4.sh). All solves are blkud, G 6, named tiles, the true cascade to the carry tile, exits at 0, tile sums from the carry minus 64 to the carry plus 96, on the real window boards of the 8,000 base games (THEORY 11.42). The tail is the 64 of the second row. Row A has the tail at the end of the row, as our lists lay it. Row B is the same row with its last two tiles exchanged, so the larger tile is at the end and the tail one cell in.

1. With every large tile frozen, the same yards under both rows:

   | carry | second row A | failure | second row B | failure | B in the live lists |
   |---|---|---|---|---|---|
   | 30720 | 64 128 256 512 (tail under the 16384) | 2.43% | 128 64 256 512 | 0.67% | no (st11k and uni6x silent on 400 of 400 boards) |
   | 31744 | 512 256 128 64 | 2.46% | 512 256 64 128 | 0.69% | no (uni6x silent on 400 of 400) |
   | 32256 | 1024 256 128 64 | 2.41% | 1024 256 64 128 | 0.66% | yes (free tiles of uni8q) |
   | 32512 | 1024 512 128 64 | 2.47% | 1024 512 64 128 | 0.66% | yes |
   | 32640 | 1024 512 256 64 | 2.95% | 1024 512 64 256 | 0.89% | no (uni8q and sq8y silent on 400 of 400) |

   B's failure is the anonymous frozen value of 11.42 to the third digit. So with the tail one cell in the delivery of the second 64 costs nothing, and with the tail at the end it costs 1.8 points a window. The cost is the same on almost every yard (1.5 to 2.0 points between the 5th and 95th centile at 31744). Reason (techniques): under B a small tile parks in the corner cell of the yard and the 64 slides against it, both slide directions deliver. Under A the yard's own chain must end exactly in the corner cell under the tail.
2. Real play agrees where it has the choice. At 32256 and 32512 the 128 and the 64 are free tiles of uni8q, play lays B in 64% and 59% of the windows, and those windows fail 0.54% and 0.38% against 1.63% and 0.72% for A. At 30720, 31744 and 32640 the lists hold only A, play lays A in 98%, 97% and 85%, and these are our three worst windows (1.24, 1.06 and 1.61 points of games).
3. What the shifts of the large tiles are worth for row A at 31744 (list: the 119 arrangements our play showed twice or more in its window boards, shifts included). Failure of A: 0.49% if the 1024 may be made anywhere, 1.30% if a 1024 made away from home counts 0.85 (the open top row of 11.30: 0.743 against 0.876), 2.46% if it must be made with the top row whole and the 1024 at home. So every gain of A over the frozen value is a carry completed away from home. One-move rings add nothing (0.49% with 914 and with 2,428 arrangements): a shifted board needs two more moves of list to be worth its real value. B needs no shift: 0.69% at home under all three prices.
4. With the second row still to lay (boards at 31488 to 31519 with 512 256 at home, 4,570 boards; lists: our arrangements, and the same plus their copies with cells 6 and 7 exchanged). Failure to make the 1024, at home or 0.85 away: A alone 1.81%, A and B 1.57%. At home only: 3.39% and 2.48%. Anywhere: 0.84% both. These B lists are mirror copies and hold none of B's own excursions, so they are a lower bound of B's worth.
5. How the row arises (techniques): on the last two cells of the second row, merge toward the end. The rows the lists need: 512 256 64 128 at 31744, 1024 512 64 256 at 32640, and at 30720 the second row laid from the 16384's side as 128 64 256 512 or its mirror.
6. In the final squeeze the tail's cell is worth less (techniques, exact small game): frozen failure 21.77% with the tail at the end against 20.53% one cell in. The squeeze is tight by count, not by delivery.
