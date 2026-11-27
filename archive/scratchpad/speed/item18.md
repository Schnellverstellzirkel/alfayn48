### 18. tdlines --play K: fresh band sums and the fast look-ahead (src/fasttd.rs `Bands::play`, runs/speed_apply_tdplay.py)

For the owner of tdlines.rs: `python3 runs/speed_apply_tdplay.py src/bin/tdlines.rs` (on the tdlines.rs of 06:42,
the one with --play), build, then `runs/speed_check_tdplay.sh OLD NEW`. On that source: ALL SAME (07:16).
src/fasttd.rs was swapped at 07:08:52 and 07:16:30; the trainer as it is gives the same bytes on the new file.

A fault found first. `--play K` reads its band sums through `Bands::v_sums`, which keeps a sum in a table of its
thread. That table was written for tables that do not change (--eval). In a learning game the weights change at
every move, and the sums stayed: the look-ahead read sums that were up to a whole run old. Proof: the trainer's
own loop with the sums kept without limit (`--playplain --playkeep 4000000000`) writes the bytes of the binary
before; with the sums read again at every move it writes other bytes. Size of the fault, counted on the
fine-tuning command (five shapes, four stages, `--load` the table after round 2, `--play 2 --target search
--beta 0.3 --restart 0.5`, 8 games, about 35,000 moves, G2048_PLAYAUDIT):

| sums kept | moves that differ from fresh sums | value lost per move | the number of the picked move is off by |
|---|---|---|---|
| 1 move | 0.38% | 0.02 | 12.7 |
| 4 moves | 0.78% | 0.11 | 31.6 |
| 16 moves | 1.24% | 0.26 | 48.5 |
| without limit (the binary before) | 1.70% | 0.41 | 52.0 |

The play is close to the fresh one. The number of the picked move is the learning target with `--target search`,
and it was off by 52 on average: the networks agent can say if that matters against its learning steps.

What the script does. (1) The sums are read again at every move (`Bands::new_move`). (2) The look-ahead is
`Bands::play`: the last level reads the three band sums along the lines once per direction and asks again only the
bands that the new tile and the move change; the levels above keep their values in a table of the move.
(3) The band sums of `play` are read from a copy of the weights by the plain index of the four cells, so the
table of shared entries is not read first; `Bands::learned(p)` after each of the two learning steps of the game
loop copies the entries of p again. A new learning step in that loop needs the same call. G2048_MIRRORCHECK=1
compares every band sum of the copy with the weights and stops at a difference.
Options: `--playplain` (the trainer's own loop on fresh sums), `--playkeep K` (a sum read up to K moves ago is still
used; default 0), G2048_PLAYAUDIT=K (every move made as with --playkeep K and again on fresh sums, counted; one
line on stderr), G2048_NOMIRROR=1.

Checks (runs/speed_check_tdplay.sh, one thread): without --play the same OUT bytes and --eval line as before
(1-ply learning on five shapes with stages, --tiles 2 on lines and squares); with --play the fast look-ahead
and the trainer's own loop on fresh sums write the same OUT bytes for K = 1, 2, 3, both targets, five shapes with
stages, three shapes, lines and squares, with two rounds and --eval, with the copy compared with the weights at
every sum, and without the copy. Also: 0 of 300,000 boards differ between the band sums of the trainer and of rails
(shapecheck). With several threads the trainer was never reproducible; `learned` is then called by the thread
that made the step.

Speed, the fine-tuning command, 12 games, 50,057 moves, one thread, fast lane (07:08 to 07:20; the same binary
varies by 3% between jobs):

| look-ahead of the learning games | CPU s | per move | against the binary before |
|---|---|---|---|
| the binary before (sums kept without limit) | 5.80 | 116 us | 1 |
| the trainer's own loop on fresh sums (--playplain) | 6.14 to 6.35 | 125 us | 0.93 |
| fast look-ahead, fresh sums, read from the weights | 5.00 to 5.55 | 107 us | 1.1 |
| fast look-ahead, fresh sums, read from the copy (the default of the script) | 5.06 to 5.27 | 103 us | 1.13 to 1.25 inside one job |
| fast look-ahead, --playkeep 4 | 3.46 to 3.51 | 70 us | 1.66 |
| fast look-ahead, sums kept without limit | 3.54 | 71 us | 1.64 |

Prediction: 2 to 2.5 times for the exact look-ahead. Got 1.2. The prediction was wrong because the cost is not
the look-ahead's structure: it is the 1,573 band sums that must be read from the weights at every move, since no
sum of the move before can be used.

Where the time of a learning game goes (perf, the default of the script): 46% the band sums read from the weights
(1,573 per move, 19 placements each, about 290 instructions per sum), 41% the look-ahead (moves, the table of the
move, the asks), 4% `learned`, 4% the learning step and the two values of the game loop. So:
- the updates of the 113 placements are 4% of the time: batching them by table cannot give more than that;
- the value of the played afterstate reused from the search: 2 of 226 reads per move, under 1%;
- keeping sums between moves is the only large lever on the sums, and it gives 1.45 times with any limit from 4
  moves up (the sums of a move are mostly new boards: 908 of the 1,573 sums are read from the weights even with no
  limit). It changes the play in 0.8% of the moves at 4 moves. It is an option, not the default;
- half of the look-ahead's work is the first new tile being a 4 (weight 0.1). A look-ahead on the 2 alone would
  be about 1.9 times cheaper. It is another learning target: the networks agent's choice.
Dead: the copy of the weights by plain index was predicted at 1.3 times and gives 1.05 (L1 misses fall by 31%,
the time by 5%: the band sum is bound by its instructions, not by the misses). Kept, because it is a measured gain.

