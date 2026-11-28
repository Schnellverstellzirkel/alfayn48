# SPEED.md: ledger of the hardware and speed agent

Order of 2026-11-17: make the machine feel like an ASIC for 2048. Target 100 times. 6.4 times were done before this file.
Every result here is measured. Every speed change gives the same output as the code before it.

## How I measure

- Instructions (`perf stat -e instructions:u`) are the first number. They do not depend on what the other agents run.
- CPU seconds on pinned cores (`runs/qrun.sh speed 2 1 --smt -- ...`, reference and new binary back to back) are the second.
- Cycles and wall time on a busy machine are noise. The same binary gave 13.2e9 and 21.8e9 cycles ten minutes apart.
- Equality: `runs/speed_check.sh REF NEW 24` plays twelve configurations with both binaries and compares the bytes.
- My builds go to `target_speed/` (`CARGO_TARGET_DIR=target_speed cargo build --release --bin railsx`). They do not lock `target/`.
- `src/bin/railsx.rs` is my copy of `src/bin/rails.rs` (snapshot of 20:53, with --soft) with the speed changes applied.

## Benchmarks

| workload | command | baseline | now | factor | date |
|---|---|---|---|---|---|
| rails, 2 tiles ahead, instructions | `rails 100 9 --v 13 --ahead 2 --w11 0 --margin 1000` | 1.690e9 per game | 0.414e9 per game | 4.08 | 11-17 21:12 |
| rails, 2 tiles ahead, CPU time | same, 200 games, 4 threads on 2 pinned cores | 32.2 s user, 8.1 s wall | 9.1 s user, 2.3 s wall | 3.54 | 11-17 21:20 |
| rails, 3 tiles ahead, CPU time | same with `--ahead 3`, 24 games | 140.4 s user, 36.5 s wall | 10.1 s user, 2.67 s wall | 13.9 | 11-17 21:20 |
| rails, 2 tiles ahead, whole machine | `rails 1000 9 --v 13 --ahead 2 --w11 0 --margin 1000`, 16 threads, benchmark window | 10.83 s wall, 168.3 s user | 3.05 s wall, 47.4 s user | 3.55 | 11-17 21:27 |
| rails, 3 tiles ahead, whole machine (the working depth) | `rails 400 9 --v 13 --ahead 3 --w11 0 --margin 1000`, benchmark window | about 157 s (13.9 times the cached time) | 11.29 s wall, 173.8 s user, 1.193e6 instructions per move | 13.9 | 11-17 21:27 |
| rails, 4 tiles ahead with --no4 2 (the test depth) | `rails 200 9 --v 13 --ahead 4 --no4 2 --w11 0 --margin 1000`, benchmark window | not run without the cache | 7.87 s wall, 117.5 s user | | 11-17 21:27 |
| planner, short job on a full machine | `runs/qrun.sh speed 1 1 --short -- sleep 1` | a 2-core job waited 6 minutes (21:04) | 1.24 s | about 300 | 11-17 21:27 |
| planner, benchmark on a full machine | `runs/qrun.sh speed 8 1 --quiet -- CMD` | an 8-core request never started (20:59) | starts at once, the others pause (36 s for the window above) | | 11-17 21:27 |
| luck, network search, f94 from the 31744 boards | `luck NET 8x6 3686 SEED 3 --pool ... --lazy` on 4 cores | 47 s per seed (the networks agent's run A, on small pages by chance) | untouched | 1 | 11-17 20:58 |
| luck, same test, 1,200 games, 8 threads one per core, benchmark window | `luck NET 8x6 1200 3 3 --pool ... --lazy` | on 2 MiB pages (the default when the kernel has them): 9.23 and 9.26 s wall, 69.5 and 69.3 s user | with `G2048_HUGE=0`: 7.61 and 7.70 s wall, 48.1 and 48.6 s user, same output file | 1.44 in CPU time, 1.21 in wall time | 11-17 21:48 |
| the 3-ply search alone on the same boards (no load time) | `hugebench NET 8x6 POOL 1200 150 MODE`, 8 threads | 2 MiB pages: 58,540 moves per second, 110.1e9 cycles | 4 KiB pages: 93,992 moves per second, 67.4e9 cycles (same 88.0e9 instructions, same checksum) | 1.61 | 11-17 21:48 |
| GPU, whole games, 3-ply, f94 from the 31744 boards | `gpu_eval NET 11 3 3686 --pool ... --stopwin` | CPU luck: 47 s on 4 cores | 1.7 M moves in 17 s (100,000 moves per second), 22 s wall with the load, 1 core. Float sums, no luck columns | | 11-17 21:45 |
| luck plain test on the GPU, same output bytes | `gpuluck f94 8x6 3686 SEED 3 --pool f94_3ply_31744.bin --out O`, 2 CPU threads and the GPU | luck: 47 s per seed on 4 cores, about 188 s of CPU | 11.2 s per seed (7.0 s for the games, 243,000 moves per second), 6.2 s of CPU | 4.2 in wall time, 30 in CPU | 11-17 22:38 |
| full player, page size | `runs/player.sh 256 31 OUT leaf_f94_16384.bin`, 4 threads | network on 2 MiB pages: 1.78 s per game per core, 404 s of CPU | `G2048_HUGE=0`: 1.59 s per game per core, 370 s of CPU, same output file | 1.12 | 11-17 22:28 |
| rails, 3 tiles ahead, specialised copies | `rails 24 9 --v 13 --ahead 3 --w11 0 --margin 1000`, 2 pinned cores | 10.87 s of CPU (with the cache) | 9.60 s | 1.13 | 11-17 22:25 |
| rails, 4 tiles ahead --no4 2, specialised copies | same with `--ahead 4 --no4 2` | 15.6 s of CPU | 13.85 s | 1.125 | 11-17 22:25 |
| full player through the GPU, games as coroutines, --luck2 in one batch | `runs/speed_check_luck.sh REF NEW 256 256 gpuflight plain fold`, 2 cores | 474.0 s wall, 3.42 s per game per core | 113.1 s wall, 0.75 s per game per core, same output bytes | 4.2 in wall time, 4.6 on the play | 11-18 00:30 |
| full player on the CPU, --luck2 in one batch, then with --fold | same check, variants plain and fold | 3.42 s per game per core | 2.76 s, then 2.41 s, same output bytes | 1.24, then 1.42 | 11-18 00:42 |
| luck --gpuflight on the late boards, coroutines | `luck f94 8x6 1200 3 3 --pool f94_3ply_31744.bin --lazy --gpuflight 256`, 2 cores with both threads | 9.6 s for the games (one thread per game, as merged at 23:23) | 2.9 to 3.0 s | 3.2 | 11-17 23:59 |
| full player through the GPU, one thread per game (item 5) | `runs/speed_check_luck.sh REF NEW 256 256 gpuflight` (player.conf, --luck2, --plyempty 0:4,1:4), 4 cores | 247.4 s wall, 857 s of CPU | `--gpuflight 256`: 95.4 s wall, 202 s of CPU | 2.6 in wall time (3.4 on the play) | 11-17 23:09 |
| full player, weights relabelled, CPU only | same script, variant fold | 3.37 s per game per core, 247.4 s wall | `--fold`: 2.46 s per game per core, 191.8 s wall, same output bytes | 1.37 | 11-17 23:12 |
| 3-ply search, weights relabelled | scratch crate lab, 1,200 games of 150 moves, 8 threads, 4 KiB pages, window | 94,685, 94,846, 92,420 moves per second | 124,466, 122,293, 123,158 | 1.31 | 11-17 22:52 |
| rule player since the morning, 3 tiles ahead | `rails 6 9 --v 13 --ahead 3 --w11 0 --margin 1000`, `--slow` against the fast code, 2 pinned cores | 222.75 s of CPU | 3.04 s | 73 | 11-17 22:59 |
| GPU move server, bench | `gpubatch_bench NET 8x6 POOL 3686 30`, 8 CPU threads | CPU search on the same boards: 41,535 moves per second on 8 threads | 123,560 moves per second (collect 0.45 s, GPU 0.42 s, combine 0.02 s for 109,118 moves) | 2.97 | 11-17 21:48 |

The reference of the first three rows is the snapshot of rails.rs of 20:53 (`rails_ref`). The cache was merged into
src/bin/rails.rs by the coordinator at 21:20 (300 games on 4 threads: 12.18 s to 2.77 s).

## Rule player: standing benchmark and the count toward 100 times

Run with `runs/speed_bench_rails.sh BINARY G3 G4 G5` (seed 9, `--v 13 --no4 2 --w11 0 --margin 1000`). Per thread: 2 pinned
cores, 4 threads, CPU seconds per game. Whole machine: a benchmark window, 16 threads, games per second.

| depth | CPU s per game, 20:53 (fast path, no cache) | CPU s per game, now (cache, specialised copies) | factor since 20:53 | whole machine now | date |
|---|---|---|---|---|---|
| 3 tiles ahead --no4 2 | 1.698 | 0.172 | 9.9 | 110.8 games per second (800 games in 7.22 s) | 11-17 23:18 |
| 4 tiles ahead --no4 2 | 26.445 | 0.598 | 44.2 | 27.3 games per second (400 games in 14.63 s) | 11-17 23:18 |
| 5 tiles ahead --no4 2 | not run (about 400 by the trend) | 2.201 | | 7.09 games per second (100 games in 14.10 s) | 11-17 23:18 |

Six tiles ahead with --no4 2 (00:03, 8 games, fast lane, shared cores): 6.1 CPU s per game, 2.8 times the cost of
five tiles. By that ratio the whole machine plays about 2.6 games per second: 2,000 games in about 13 minutes.
Each tile deeper has cost 3.5, 3.7 and 2.8 times (3 to 4, 4 to 5, 5 to 6 tiles).

Since the morning of 2026-11-17, measured directly: the morning code is still in the binary (`--slow`, the reference
path, which has no --no4). Same games, same output, CPU time on 2 pinned cores (22:59):

| depth, every tile | morning code (`--slow`) | now | factor since the morning |
|---|---|---|---|
| 2 tiles ahead, 40 games | 35.99 s | 1.85 s | 19.5 |
| 3 tiles ahead, 6 games | 222.75 s | 3.04 s | 73 |

The factor grows with the depth because the cache removes the repeats of the tree (53% of the leaves at 2 tiles, 86%
at 3). At 4 tiles ahead the morning code is not measurable in reasonable time; the fast path of 20:53 alone is 44
times slower than now there.

Version 30 (line scores, the base since 02:00 on 2026-11-18). Run with `runs/speed_bench_rails30.sh BINARY G3 G4 G5`
(seed 9, `--v 30 --no4 2`). Source of rails.rs of 02:42. "Before" is the general path (the build of that source),
"now" is the same source after runs/speed_apply_v30.py (Ready to merge, item 10). Same output bytes at every depth.

| depth | CPU s per game before | CPU s per game now | factor | instructions per game before, now | whole machine now (window of 02:46) |
|---|---|---|---|---|---|
| 3 tiles ahead --no4 2 (48 games) | 0.590 | 0.393 | 1.50 | 4.60e9, 3.02e9 | 41.2 games per second (400 games in 9.70 s) |
| 4 tiles ahead --no4 2 (6 games) | 5.83 | 3.74 | 1.56 | 47.3e9, 31.7e9 | 4.35 games per second (96 games in 22.09 s) |
| 5 tiles ahead --no4 2 (2 games) | 21.8 | 12.4 | 1.76 | 261e9, 176e9 | 0.45 games per second (16 games in 35.35 s, one game per thread) |

Version 30 costs 2.3 times version 13 per game at 3 tiles (0.393 against 0.172) and 6 times at 4 tiles: the games are
longer (4,300 moves) and every legal move is a candidate (3.5 scored moves per new tile). 2,000 games at 3 tiles on
3 cores: 184 s before, about 123 s now.

Depths that matter (4, 5 and 6 tiles ahead, 2026-11-18 04:00 to 04:15). Run with
`runs/speed_bench_lines.sh BINARY "FLAGS" G4 G5 G6` (seed 9, --no4 2). Binary: the source of 03:51 with
runs/speed_apply_v30.py and runs/speed_apply_v31.py. Version 31: the learned table lsp.bin of 03:28 (lines and
squares) four times, `--lstages 11,12,13`. CPU s per game on the two threads of one core, both busy (a thread
alone on its core is about 1.6 times faster: the 12.4 s at five tiles in the table above was measured that way).

| depth | version 30 | version 31, squares and 4 stages | whole machine, measured | whole machine, by the count (16 threads / CPU s per game) |
|---|---|---|---|---|
| 3 tiles ahead --no4 2 | 0.37 (24 games) | 0.80 (24 games; 1.03 before the new leaf) | v30 41.2 games per second (window 02:46) | v30 43, v31 20 |
| 4 tiles ahead --no4 2 | 3.64 (4 games) | 7.16 (4 games; 9.23 before the new leaf, 1.29 times) | v30 4.35 games per second (window 02:46); v31 2.52 (96 games in 38.04 s, window 04:13:35 to 04:14:13) | v30 4.4, v31 2.2 |
| 5 tiles ahead --no4 2 | 20.1 (2 games) | 39.5 (2 games) | v30: 16 games in 35.35 s, one game per thread (window 02:46) | v30 0.80, v31 0.40 games per second |
| 6 tiles ahead --no4 2 | 151 (2 games) | 282 (2 games) | not measured (the window of 03:53 was lost on it) | v30 0.106 games per second (2,000 games in 5.2 hours), v31 0.057 (9.8 hours) |

Each tile deeper costs 5.5 times from 4 to 5 tiles and 7.5 times from 5 to 6 (the games get longer too: 4,300
moves at 3 tiles, 5,000 to 6,000 at 4 to 6). Version 31 costs twice version 30 at every depth.

The three players with and without the cutoff (cycle 13, 2026-11-18 06:10 to 07:26). ms per move, and CPU s per
game in brackets; 2 games each, seed 9, two threads of one core, both busy. Version 30 with its defaults of 05:35;
lines and squares = lsp.bin four times with `--lstages 11,12,13`; five shapes = my table of 12,000 learning games
with four stages. The games do not have the same length (2 games each), so the cost per move is the number to
compare. Scripts: cost.sh and cost4.sh of the speed scratch directory; binary: rails with the scripts of items 10,
13, 16 and 17.

| look-ahead | version 30 | lines and squares, four stages | five shapes, four stages |
|---|---|---|---|
| exact --ahead 4 --no4 2 | 0.59 (6.5) | 0.97 (7.2) | 3.70 (19.8) |
| exact --ahead 5 --no4 2 | 4.10 (28.2) | 7.07 (37.6) | 26.77 (137.2) |
| --ahead 5 --pcut 1e-2 | 0.26 (3.0) | 0.42 (2.7) | 1.34 (6.8) |
| --ahead 6 --pcut 1e-2 | 0.36 (2.5) | 0.47 (2.6) | 1.57 (7.2) |
| --ahead 5 --pcut 3e-3 | not run | not run | 5.03 (27.8) |
| --ahead 6 --pcut 3e-3 | 1.50 (21.4) | 2.17 (14.9) | 7.29 (39.1) |
| --ahead 5 --pcut 1e-3 | 2.03 (20.8) | 3.46 (27.0) | 13.58 (74.5) |
| --ahead 6 --pcut 1e-3 | 3.69 (40.4) | not run | 24.79 (136.4) |
| --ahead 5 --pcut 1e-4 | 7.48 (68.0) | not run | 57.46 (251.8) |
| --ahead 6 --pcut 1e-4 | 26.54 (391.9) | not run | 177.18 (989.4) |

Lines and squares cost 1.6 times version 30 at four tiles and five shapes 6.3 times. With P = 1e-2 every player is
cheaper than its exact four tiles: 1.6 times (version 30, --ahead 6), 2.1 times (lines and squares), 2.4 times
(five shapes). With P = 3e-3 every player costs more than its exact four tiles (five shapes: 5.03 and 7.29 against
3.70 ms). So on cost alone the only setting under the exact four tiles is P = 1e-2.

What P = 1e-2 looks at. Tiles ahead on the line where every new tile is a 2, by the number of empty cells (the
probability of that line is (0.9 / empty cells) per tile; a line with a 4 stops one or two tiles earlier):

| empty cells on the board | 2 | 3 | 4 | 5 | 6 | 8 | 10 |
|---|---|---|---|---|---|---|---|
| --ahead 5 --pcut 0.01 | 5 | 4 | 4 | 3 | 3 | 3 | 2 |
| --ahead 6 --pcut 0.01 | 6 | 4 | 4 | 3 | 3 | 3 | 2 |
| --ahead 6 --pcut 0.003 | 6 | 5 | 4 | 4 | 4 | 3 | 3 |
| --ahead 6 --pcut 0.001 | 6 | 6 | 5 | 5 | 4 | 4 | 3 |

(By the count, with the number of empty cells taken as constant along the line.) P = 1e-2 is two or three tiles
deep on open boards and four to six on boards with 4 empty cells or fewer. It is not the exact four tiles on open
boards. P = 1e-3 is at least four tiles deep up to 8 empty cells and costs 3.7 times the exact four tiles on five
shapes. The setting to test in play for the five-shape readings is
`--ahead 6 --pcut 1e-2` (1.57 ms per move, 2.4 times cheaper than exact four tiles): the play decides if depth on
tight boards replaces depth on open boards. If it does not, the exact four tiles stay the cheapest reading of
that strength.

The factor since the first morning (2026-11-17), for the record. Measured directly on version 13, with the
morning code still in the binary: 19.5 times at 2 tiles and 73 times at 3 tiles (table above). At 4 tiles the
morning code cannot be run; the fast path of 20:53 alone is 44 times slower than the code of 23:18. The later
players did not exist that morning. Their gains since their first build, same bytes: version 30 1.50, 1.56 and
1.76 times at 3, 4 and 5 tiles (item 10); lines and squares with stages 1.29 times at 4 tiles (item 13); five
shapes: the reader was built band by band from the start (item 16). With the cutoff at P = 1e-2, if the play is
confirmed: 1.6, 2.1 and 2.4 times more for the three players against their exact four tiles.

## Ready to merge

### 1. Exact look-ahead cache for rails (src/fastmemo.rs)

What it is. A per-thread cache of three pure functions of the rule player: `score4(board)`, `leaf(board, skip4)` and
`ahead_f(board, n)`. Inside one move choice the same boards are asked again and again (a new tile on any open cell of a
packed row, then a slide along that row, gives the same board; two new tiles in different lines commute with the slides).
Measured on `--ahead 2`: 53% of the leaf calls of one move repeat a board (86% with `--ahead 3`), and 86% of the scores
(97% with `--ahead 3`). The cache returns the stored f64, so every sum has the same terms in the same order.

Files: `src/fastmemo.rs` (new, with a unit test), `pub mod fastmemo;` in `src/lib.rs` (already added).

Call-site change in `src/bin/rails.rs`, three edits (or run `python3 runs/speed_apply_memo.py src/bin/rails.rs`, which does
exactly these and stops if a line is not found):

1. Rename the body of `score4` to `score4_0` and add the wrapper in front of it:
   `#[inline(always)] fn score4(&self, a: Board) -> f64 { g2048::fastmemo::cached(self as *const Player as usize, g2048::fastmemo::SCORE, a, || self.score4_0(a)) }`
2. Rename the body of `leaf` to `leaf_0` and add:
   `fn leaf(&self, a: Board, skip4: bool) -> f64 { g2048::fastmemo::cached(self as *const Player as usize, g2048::fastmemo::LEAF + skip4 as usize, a, || self.leaf_0(a, skip4)) }`
3. Rename the body of `ahead_f` to `ahead_f_0` and add:
   `fn ahead_f(&self, a: Board, n: usize) -> f64 { if n <= 1 { self.ahead_f_0(a, n) } else { g2048::fastmemo::cached(self as *const Player as usize, g2048::fastmemo::AHEAD + n, a, || self.ahead_f_0(a, n)) } }`

The bodies stay as they are. The calls inside them (`self.score4`, `self.leaf`, `self.ahead_f`) reach the wrappers by name.

What the owner must keep true: `score4`, `leaf` and `ahead_f` depend only on the board, on n or skip4, and on the player's
parameters, and the parameters do not change after the first move. A new technique inside these functions needs nothing
more. A technique that reads something else (the move number, the history, a random number) must not sit behind the cache.
`--slow` does not use these functions and stays the reference.

Check after the merge: `runs/speed_check.sh OLD_BINARY NEW_BINARY 24` must print ALL SAME.

### 2. The network on 4 KiB pages for the 3-ply search

Instruction for the networks agent (it owns luck.rs and its run scripts). Verified on `luck --lazy` (1.44 times less
CPU) and on the full player (1.12 times per game per core), same output files both ways.

1. Now, no code: put `export G2048_HUGE=0` in the scripts that run `luck ... --lazy` on the network alone (n31.sh and
   the like). Same output file, 1.44 times less CPU, and the same speed at every run.
2. For every tool, in src/net.rs: in `load_f32` and in `load_f32_tables`, replace the line
   `advise_huge(w.as_mut_ptr(), n);` by `advise_small(w.as_mut_ptr(), n);` and add next to `advise_huge`:
   `/// the network stays on 4 KiB pages: on 2 MiB pages its reads collide in the cache sets (SPEED.md, "Ready to merge" 2). G2048_NETHUGE=1 gives the old behaviour.`
   `pub fn advise_small<T>(p: *mut T, len: usize) { if std::env::var("G2048_NETHUGE").map_or(false, |v| v == "1") { return advise_huge(p, len); } let a = (p as usize + 4095) & !4095; let e = (p as usize + len * std::mem::size_of::<T>()) & !4095; if e > a { unsafe { madvise(a as *mut _, e - a, 15); } } }`
   (15 is MADV_NOHUGEPAGE: the kernel never gives or builds large pages there, whatever the system setting.) The exact
   tables (src/tb.rs, src/envtab.rs) keep their large pages. Then the page size of the network no longer depends on
   what ran before.

Measurements (benchmark windows of 21:47 and 22:10, quiet machine, 8 threads one per core, alternating):

| | 2 MiB pages | 4 KiB pages |
|---|---|---|
| `luck f94 8x6 1200 3 3 --pool f94_3ply_31744.bin --lazy`, wall | 9.23 s, 9.26 s | 7.61 s, 7.70 s |
| the same, CPU (user) | 69.5 s, 69.3 s | 48.1 s, 48.6 s |
| search alone (hugebench 1200 150), moves per second | 58,540, 55,563, 56,346 | 93,992, 77,100 |
| user cycles (same 88e9 instructions) | 113.3e9, 112.6e9 | 80.6e9 |
| page faults | 155,757 | 656,524 |
| page walks (second-level TLB misses) | 5.3e6 | 1.46e9 |
| lines fetched from memory by a prefetch | 329.7e6 | 327.9e6 |
| lines fetched from memory by a read | 339.7e6 | 82.6e6 |

The full player both ways (22:24, `PLAYER_BIN=luck bash runs/player.sh 256 31 OUT pools/leaf_f94_16384.bin`, 4 threads one
per core, other jobs on the other cores, one run each): default 122.4 s wall, 404.3 s of CPU, 1.78 s per game per core,
with all 5.6 GB of the network on 2 MiB pages (read in the process at 45 s); `G2048_HUGE=0` 115.3 s wall, 370.2 s of
CPU, 1.59 s per game per core, 0 MiB on 2 MiB pages. The two output files are the same bytes (74.73% +- 2.03
luck-adjusted in both). Gain 1.12 times in play, 1.06 in wall time (the load of the tables is about a third of this
short run). Smaller than on the late boards: from the 16384 boards the reads spread over nine tables, and 4 threads
share the L3 where 8 did. `G2048_HUGE=0` also took the large pages away from the exact tables in that run.

Artefacts ruled out. The timed part of hugebench starts after the load, so page faults, zeroing and compaction of the
load are outside it, and the loss is in user cycles with the same instruction count. The 2 MiB run has fewer page
faults, not more. Both runs read the same file from the page cache before the timed part. The output files and the
checksums are the same.

The cause: cache sets, not the TLB. The address of a weight is its 6-tuple index, whose digits are tile exponents.
Their distribution is far from uniform, so the address bits 12 to 19 take few values. On 2 MiB pages these bits go
unchanged into the physical address, which picks the set of the L2 (bits 6 to 16) and of the L3 (bits 6 to 19): the
hot weights crowd into a fraction of the sets and push each other out. On 4 KiB pages the kernel hands out scattered
frames, so bits 12 and up of the physical address are as good as random and the same weights use all the sets. The
counters show it: the same number of lines is prefetched from memory in both cases, but on 2 MiB pages 257e6 more
lines come from memory again at read time. A model of the three cache levels fed with the real addresses of the
search (src/bin/setsim.rs, 1,500 boards, L3 shared by 8 threads) gives the same picture: lines from memory per 1,000
reads 44.9 on 2 MiB pages, 20.3 on 4 KiB pages (measured ratio of all lines from memory: 1.63; model 2.2).

The test that separates the two causes (src/bin/hugebench.rs, mode `split`, 22:33, 400 games, 150 moves, 2 threads,
counters of the process): the network is loaded on 2 MiB pages, then one 4 KiB page inside every 2 MiB block is made
read-only, which makes the kernel map all 1,275 blocks with 4 KiB entries while the memory stays where it is.

| | mapping | physical frames | page walks | lines from memory (read + prefetch) | moves per second |
|---|---|---|---|---|---|
| default | 2 MiB | contiguous 2 MiB | 2.1e6 | 132.1e6 + 133.9e6 = 266.0e6 | 13,647 |
| split | 4 KiB | the same contiguous frames | 389.8e6 | 75.3e6 + 197.1e6 = 272.4e6 | 13,031 |
| small | 4 KiB | scattered | 507.6e6 | 33.9e6 + 153.3e6 = 187.1e6 | 16,086 |

With the same 4 KiB mapping, the contiguous frames cost 46% more lines from memory than the scattered ones, and the
speed follows the frames, not the mapping. So the cause is the placement of the weights in the cache sets. The page
walks of the 4 KiB mapping cost less than that (split is 4.5% slower than default).

What the model says next (not confirmed on the machine): with the lines of each table relabelled by a mixing
function (a one-to-one map of the 20-bit line number, the 16 weights of a line stay together) the count falls to 9.7
on 2 MiB pages and 9.4 on 4 KiB pages, half of today's best case, and on 2 MiB pages without the 1.46e9 page walks.
A relabelling that keeps the 64 lines of a 4 KiB page together gives 20.9 on 2 MiB pages (the 4 KiB behaviour without
the walks). The values do not change (same weights at other addresses). First try on the machine (src/bin/leafseq.rs, a replay
of the leaf groups of 3,686 boards, values equal to Net::v in every mode, window of 22:31): not conclusive, and
against the model as far as it goes. Per leaf and thread: file order 76 ns on 4 KiB pages; all bits mixed 210 ns on
4 KiB and 140 to 147 ns with a third of the buffer on 2 MiB pages; pages mixed 143 ns. The kernel had 2 MiB blocks
for 900 to 1,100 MiB of the 2,560 only, the mixing function itself costs about 1 ns per line (as much as the whole
replay in file order), and a replay that repeats the same boards is not bound by memory as the search is. To redo
with a mixing that costs two operations (a shift and a xor folded into the index code) and inside the search.
The measurements of 2026-11-10 (journal line 701) gave no number for the page size alone: the large pages came in
together with the single-copy load.

### 3. Specialised copies of the look-ahead of rails (runs/speed_apply_spec.py)

Apply with `python3 runs/speed_apply_spec.py src/bin/rails.rs` after the cache is in (item 1). No hand edit. The
script stops if a line it needs is not found.

What it does. `leaf_0` and `ahead_f_0` (with `kept` and `score4_0` inlined in them) are compiled 10 times from the
same source: the general code, one copy that assumes every flag of the list off, and one copy per flag of
soft, wto, wdef, feed, lift, w9, reg, off1 with that one flag left free (a race changes one flag at a time). The list
is: v = 13, feed, lift, reg, need_mx, soft, wto, wdef, w9, w16, w18, wemp off, off1 = 1, --when not set. Each copy
starts with `std::hint::assert_unchecked` on its conditions, so the compiler removes the tests of those flags. The
player picks its copy once at start (`spec_pick`): a copy is taken only if all its conditions are true for this run,
so the assumptions are facts. `--nospec` forces the general code.

Why it is safe when techniques are added. The body of the code is not edited. A flag the script does not know keeps
its test in every copy, so a new technique works at once, it only gains nothing until its flag is added to FLAGS in
the script. Two or more listed flags on: the general code runs.

Measured (snapshot of rails.rs of 22:08 with the cache, 2 pinned cores, 24 games, twice each, alternating):
- `--ahead 3`: 10.87 s to 9.60 s of CPU (1.13 times), 29.76e9 to 25.11e9 instructions (1.185 times).
- `--ahead 4 --no4 2`: 15.6 s to 13.85 s (1.125 times).
- `--ahead 3 --soft 1` (the copy with soft free): 11.7 s to 10.84 s (1.08 times).
- General code after the script (`--nospec`): 1.2% more instructions than before (the dispatch).
- Build time of rails: 6.6 s. Binary 84 KB larger.
Equality: `runs/speed_check.sh REF NEW 24` now has 23 configurations (each free flag, two flags together, --nospec,
v 10, v 14, 3 and 4 tiles ahead): ALL SAME.

### 4. gpuluck: the plain test of luck on the GPU, same output file (src/bin/gpuluck.rs, src/fastgpu.rs)

Instruction for the networks agent. For the plain test (the network alone, 3-ply, no other option of luck), replace
`luck WEIGHTS 8x6 GAMES SEED 3 --pool FILE --out OUT [--lazy]` by
`gpuluck WEIGHTS 8x6 GAMES SEED 3 --pool FILE --out OUT` with the same G2048_SUMSPLIT, G2048_TIGHT and G2048_TMAP, through
the planner with the GPU declared: `runs/qrun.sh net 2 4 --gpu 6800 -- ...` (2 cores are enough; about 6 GB on the GPU;
under 3 GB of memory, and none once the weights are on the GPU). Build: `cargo build --release --bin gpuluck`. Its
last line starts with `luck |` and has the same fields as luck's, so `grep "^luck"` and runs/luckfit.py work as before.
It refuses any other option, G2048_LEAFMIN and a depth other than 3: those stay with luck. Nothing changes in luck.rs.

Measured (22:38, f94, the 3,686 boards of pools/f94_3ply_31744.bin, 2 CPU threads on shared cores and the GPU):
- seed 3: 11.2 s wall, 6.2 s of CPU; the games themselves 7.0 s (243,000 moves per second). Seed 4: 11.0 s.
- luck on the same test: 47 s per seed on 4 cores, about 188 s of CPU (the networks agent's run A of 20:58).
  So 4.2 times less wall time on half the cores, 30 times less CPU. The rest of the 11 s is the load of the weights,
  the compile of the kernels and the upload (about 4 s per run).
Equality: the --out files of gpuluck for seeds 3 and 4 are the same bytes (cmp) as the networks agent's own files
scratchpad/n31_A_3.out and n31_A_4.out, written by luck at 20:59 (3,686 games each, 67 numbers per game). Also the
same bytes as luck on 200 games, seed 3. Underneath: 0 of 4,592,474 chance nodes, 0 of 4,592,474 leaf values and 0 of
145,249 3-ply scores differ from the CPU search (src/bin/gpucheck.rs).

Several seeds in one run (00:05): `gpuluck WEIGHTS 8x6 GAMES 3,4,5 3 --pool FILE --out run_SEED.out` loads the weights
and compiles the kernels once (about 4 s saved per further seed) and writes one file and one summary line per seed.
Checked: the three files for seeds 3, 4 and 5 are the same bytes as n31_A_3.out, n31_A_4.out and n31_A_5.out.

How it works: the games of a chunk of 256 advance in lockstep on one CPU thread; per move of the chunk, one request
to the GPU with the distinct afterstates two moves down (`fastgpu::batch3`); the two upper layers and the luck terms
are computed on the CPU with luck's operations in luck's order. One run at a time on the GPU (5.9 GB of weights).

### 5. luck --gpuflight K: the searches of luck's game loop on the GPU (runs/speed_apply_gpuflight.py)

Instruction for the networks agent. `python3 runs/speed_apply_gpuflight.py src/bin/luck.rs` (five edits, stops if a line
is not found), build, then add `--gpuflight 256` to a luck command and declare the GPU to the planner (`--gpu 6800`).
Without the option luck is the same program as before (the wrapper passes every call on).

What it does. K games are in flight at once, each on its own thread (the rayon pool gets K threads). The search
object of a game is wrapped in `g2048::fastgpu::GS`. For `scores`, `choose_v`, `choose`, `state_v`, `state_vp` and
`after_v` it walks the tree of the call down to the chance nodes of depth 1, asks the batcher (`Flight`) for the ones
it does not hold and sleeps; the batcher sends the nodes of all sleeping games to the GPU in one request; the upper
layers are then computed on the CPU with the operations of Search::fbest and Search::fchance in their order. Any
depth of 2 plies or more goes this way (so --plyempty 0:4,1:4 too). The frames, the exact tables, the envelope table
and --luck2 run on the CPU as before. A pruned search (--cprob), a squeeze table (--sq) and G2048_LEAFMIN are not
taken: with them the wrapper passes every call to the CPU search.
The game loop of luck.rs is not restructured. One line is added before the lucks of a move so that all new tiles of
the chosen afterstate are asked in one request when a table chose the move.

Checked so far, on the late boards (pools/f94_3ply_31744.bin, f94, luck before the script against luck after it):
- plain 3-ply, 200 games: same --out bytes; 2.4 s of CPU against 7.1 s.
- `--plyempty 0:4,1:4` (4-ply on boards with 0 or 1 empty cell), 80 games: same --out bytes; 2.0 s of CPU against
  about 15 s. So 4-ply through the GPU is bit-equal on these games.
The check on the full player (23:03 to 23:14, `runs/speed_check_luck.sh REF NEW 256 256 gpuflight fold foldgpu`:
runs/player.conf with --luck2 weights/x19x.bin --plyempty 0:4,1:4, 256 games from pools/leaf_f94_16384.bin, seed 31,
4 cores one thread each, REF = luck before the scripts, NEW = luck after both scripts built in a full copy of the crate):

| run | wall | CPU (user + system) | --out file |
|---|---|---|---|
| CPU player (REF) | 247.4 s | 823.6 + 33.6 s | 77.69% +- 2.07 luck-adjusted |
| `--gpuflight 256` | 95.4 s | 136.3 + 65.3 s | the same bytes |
| `--fold` (item 6, CPU only) | 191.8 s | 576.5 + 36.9 s | the same bytes |
| `--fold --gpuflight 256` | 103.3 s | 146.5 + 73.0 s | the same bytes |

**2.6 times in wall time on this 256-game run, 4.3 times less CPU**, with the 4-ply of --plyempty and the second luck
column in the run. The play itself: the CPU run reports 3.37 s per game per core, that is 215.7 s of play
and 31.7 s of load; the --gpuflight run then has 63.7 s of play (the start of the GPU, about 7 s, included): 3.4
times on the play of this run, and about 3.8 times on a long run where the 7 s do not count (derived, not read from
a summary line: a rerun for that waits behind a 20 GB job). 8,897 requests went to the GPU, 25,086 chance nodes each. --fold adds nothing on top of the GPU
(the reads it speeds up are no longer on the CPU): use --gpuflight alone when the GPU is free, --fold when it is not.
To check after the merge: `runs/qrun.sh net 4 22 --gpu 6800 -- runs/speed_check_luck.sh OLD_LUCK NEW_LUCK 256 256 gpuflight`.
Notes for use: declare 2 GB more memory than for the CPU run (the CUDA context and the upload sit in host memory; a
lazy 2.5 GB test was killed at a 4 GB cap and passed at 6 GB). One --gpuflight run at a time (5.9 GB of the 8 GB of
the GPU). The two scripts can be applied in either order (the result is the same file). The summary line stays the
last line of the output. K = 256 was the only value tried.

### 6. luck --fold: the weights relabelled in memory so that they spread over the cache sets (runs/speed_apply_fold.py)

Instruction for the networks agent. `python3 runs/speed_apply_fold.py src/net.rs src/bin/luck.rs` (stops if a line is
not found), build, then add `--fold` to a luck command. Works with or without --gpuflight (the GPU gets the weights
back in file order). Without --fold nothing changes: a network in file order is read with a shift of 63, which is the
identity on a table index.

What it does. After the load, the weight of table index i is moved to i ^ (i >> 7) inside its pattern block (a
one-to-one map; the 16 weights of a cache line stay in one line: line L goes to L ^ (L >> 7)). `Net::index`, `Net::v`
and `Net::v_batch_k` apply the same map (two operations per index), so every value is the same f32. The move costs
1.7 s for the 2.5 GB of a lazy load on 2 threads. Only luck relabels, and only with --fold: code that reads `net.w`
by itself (src/gpuleaf.rs, tools that save a network) never sees a relabelled network.

Why. The digits of a table index are tile exponents and are far from uniform. In file order the low address bits of
the hot weights take few values, so they use few sets of the L2 and L3 caches (item 2) and few sets of the TLB. The
fold brings the high digits into the low address bits.

Predicted first with the cache model (src/bin/setsim.rs, lines from memory per 1,000 reads, L3 shared by 8 threads):
file order 44.9 on 2 MiB pages and 20.3 on 4 KiB pages; L ^ (L >> 7) 10.4; L ^ (L >> 10) 11.1; a full mixing function
9.7; the bits of L reversed 76.0; three or four folds xored together 19 to 24 (worse than one fold).

Measured (scratch crate scratchpad/speed/lab: copies of net.rs and search.rs with the fold; benchmark window of 22:52,
quiet machine, 8 threads one per core, 1,200 games of 150 moves from the 31744 boards, 4 KiB pages, three runs each,
alternating, same checksum of the boards played):
- file order: 94,685, 94,846, 92,420 moves per second.
- relabelled: 124,466, 122,293, 123,158 moves per second. **1.31 times.**
- page walks 1.05e9 to 1.40e9 against 0.49e9 to 0.59e9; lines from memory 300e6 against 208e6.
On 2 MiB pages (benchmark window of 00:51 on 2026-11-18, same test, the kernel gave 1,796 to 2,068 MiB of the 2,560
on large pages): relabelled 127,235 and 123,930 moves per second on 2 MiB pages, 124,473 and 123,981 on 4 KiB pages;
file order 58,998 on 2 MiB pages and 88,452 on 4 KiB pages. So the relabelled network no longer loses on large pages
(prediction right) and gains nothing from them either (my prediction of 1.1 to 1.3 times was wrong: the page walks
fall from 0.59e9 to 0.01e9, the lines from memory rise from 205e6 to 240e6, the two cancel). With --fold the speed
of a run no longer depends on which pages the kernel gives, and G2048_HUGE=0 is not needed: 1.40 times over the file
order on small pages and 2.1 times over the file order on large pages in this window.

Measured on luck itself (the two scripts applied to a full copy of the crate, 23:02, plain test, 1,200 games, seed 4,
2 pinned cores, 4 KiB pages): luck before the scripts 28.07 s wall and 49.9 s of CPU; after the scripts without an
option 28.30 s and 53.1 s; with --fold 22.74 s and 40.6 s (the 1.7 s of the relabelling included): 1.23 times in
wall time on this short run. The three --out files are the same bytes. With --fold --gpuflight 256 on 200 games: the
same bytes too.

Measured on the full player (the table of item 5): 3.37 to 2.46 s per game per core (**1.37 times**), 247.4 s to
191.8 s of wall time, 823.6 s to 576.5 s of CPU, same --out bytes on 256 games.

### 7. luck --luck2 in one batch per move (runs/speed_apply_luck2batch.py)

`python3 runs/speed_apply_luck2batch.py src/bin/luck.rs` replaces the block of the second luck column: all afterstates
of all new tiles of a move go through the second network in one `Net::v_batch` call (weights prefetched) in place of
one `Net::v` call per afterstate. Same f32, same order of the maxima and of the sum. Built in a copy of the crate on
top of the live sources (which have items 5 and 6 since 23:23). Verified on the full player, CPU only (00:36, variant `plain` of
the check of item 8, 2 cores): 3.42 to 2.76 s per game per core (**1.24 times**), 474.0 s to 370.5 s of wall time,
811.6 s to 663.7 s of CPU, the same --out bytes on 256 games. Also inside the --gpuflight run of item 8.

Also changed in src/fastgpu.rs since the merge of item 5 (the live file, swapped with mv after each check on the late
boards: plain and --plyempty 0:4,1:4 give the same --out bytes as the CPU): a batch leaves when half of the live games
wait (G2048_FLIGHT_FRAC, default 0.5; it was all of them), the wrapper reuses its buffers and its reply channel, the
report line gives the time since the GPU was ready and the time the GPU was busy. On the plain late test (1,200
games, 2 cores with both threads, shared): 9.6 s to 8.5 s for the games. The GPU is busy 40% of that time there:
the CPU side is the limit on this test. The full player is to be measured with the same check.

### 8. luck --gpuflight with the games as coroutines (runs/speed_apply_cogames.py, src/fastgpu.rs: par_games)

`python3 runs/speed_apply_cogames.py src/bin/luck.rs` (after item 5; two edits: the parallel loop over the games
becomes `g2048::fastgpu::par_games(games, flight, |g| { ... })` with the same closure). Without --gpuflight the games
run on the rayon pool as before.

What it does. With one thread per game (item 5) every move costs a sleep and a wake-up of a thread: about 13
microseconds of system time per move, more than what is left of the search on the CPU. Now each CPU of the process
runs one worker thread, and each worker runs K / CPUs games, every game on its own 2 MiB stack (glibc swapcontext, a
guard page under each stack). A game that needs values leaves its list of nodes and the worker switches to its next
game in user space; when all its games wait, the worker sends one request for them and resumes them. The workers
overlap with each other and with the GPU. The code of a game is luck's closure, unchanged.
Also in this version of src/fastgpu.rs: the 3-ply search of a board is one flat record (scores, the state value
after every new tile) in place of hash tables, and the per-game tables are cleared at each new board.

Measured on the late boards (pools/f94_3ply_31744.bin, f94, 2 cores with both threads, shared machine):
- plain 3-ply, 1,200 games: the games take 2.9 to 3.0 s against 7.1 to 7.3 s with one thread per game and the same
  search code, and 9.6 s for item 5 as merged at 23:23 (**2.4 times and 3.2 times**). 160,000 moves per second. Whole
  run 6.6 s (3.6 s are the load, the compile of the kernels and the upload) against 28 s for the CPU on 2 cores.
- The GPU is now the limit: the four workers wait for it 65% of their time. K = 64: 4.6 s. K = 1024: 3.0 s.
- Same --out bytes as the CPU: 300 plain games (seed 5), 60 games with --plyempty 0:4,1:4, 60 games with two exact
  tables (--umask sq8y --umask uni8q, so the lucks are computed tile by tile) and --plyempty, and the same file as
  every earlier version on 1,200 games.
Verified on the full player (00:20 to 00:30, `runs/speed_check_luck.sh REF NEW 256 256 gpuflight plain fold`, REF = luck
before every script, NEW = the live sources with items 7 and 8 applied in a copy of the crate, 2 cores one thread
each, runs/player.conf with --luck2 weights/x19x.bin --plyempty 0:4,1:4, 256 games from pools/leaf_f94_16384.bin):

| run | wall | CPU (user + system) | play, per game per core | --out file |
|---|---|---|---|---|
| CPU player (REF) | 474.0 s | 767.7 + 43.9 s | 3.42 s | 77.69% +- 2.07 luck-adjusted |
| `--gpuflight 256`, coroutines, --luck2 in one batch | 113.1 s | 102.1 + 47.3 s | 0.75 s | the same bytes |
| CPU only, --luck2 in one batch (item 7) | 370.5 s | 641.5 + 22.2 s | 2.76 s | the same bytes |
| CPU only, --luck2 in one batch and `--fold` (items 6 and 7) | 331.1 s | 578.2 + 26.5 s | 2.41 s | the same bytes |

**4.2 times in wall time and 4.6 times on the play, on 2 cores** (item 5 as merged gave 2.6 times in wall time on 4
cores). The remaining 113 s: about 17 s of load and GPU start, 96 s of play.
src/fastgpu.rs is live with this version since 00:30 (swapped with mv; the live sources build; gpuluck rebuilt on it
gives the same bytes as n31_A_3.out and n31_A_4.out). To use it: apply runs/speed_apply_cogames.py (and item 7) to
src/bin/luck.rs and rebuild. Memory: this run peaked at 19.0 GB under a 19 GB cap: declare 21.

### 9. The soft chain of rails without powf (runs/speed_apply_softtable.py)

`python3 runs/speed_apply_softtable.py src/bin/rails.rs`: the factor 0.5^(P * k) of `--soft P` is read from a table of
16 numbers filled at start with the same expression, in place of a powf call at every break of the order. Same f64,
same scores. Measured on the source of rails.rs of 00:10 (6 games, instructions, same output): 3 tiles ahead --no4 2
--soft 1: 13.64e9 to 12.65e9 (1.08 times); 5 tiles ahead: 106.3e9 to 99.9e9 (1.06); 3 tiles ahead, every tile,
--soft 0.5: 20.46e9 to 18.72e9 (1.09). Worth merging only if --soft is in the base. A per-row table for the whole
soft chain would change the order of the f64 sums (see the dead ideas).

### 10. The leaf of the look-ahead for version 30 (src/fastline.rs, runs/speed_apply_v30.py)

For the owner of rails.rs: `python3 runs/speed_apply_v30.py src/bin/rails.rs`, build, then
`runs/speed_check30.sh OLD_BINARY NEW_BINARY` (12 configurations of version 30, 6 of version 31 with test tables made
by the script, and the 23 older ones; it must end with ALL SAME). Checked on the source of 02:42: 41 of 41 the same
bytes, ALL SAME (and 35 of 35 on the source of 01:38 with the first form of the script). src/fastline.rs and its
line in src/lib.rs are in the tree since 02:45 (the form with version 31 since 03:04); the script adds three short
pieces to an unpatched rails.rs (copy 30 of the look-ahead when v == 30 or v == 31 without squares, copy 31 when
v == 31 with the squares; `--nospec` still runs the general code).

Version 31 (learned lines, --ltab). Without the table of the squares it is the leaf of version 30 on the learned
table: the same gain. With the squares (131,072 numbers) the nine square reads per moved board stay, and the gain is
small: 24 games at 3 tiles on a table that plays like version 30, 1.317e11 to 1.222e11 instructions (1.08 times),
15.70 to 15.44 CPU s (1.02 times), same bytes. Next step if the squares become the base: the squares that the new
tile does not touch are those of the moved afterstate (3 to 6 of the 9 per move), read once per direction.

What it does. Counted per game of 4,300 moves at 3 tiles: 3.9 million leaves asked, 1.85 million computed (the cache
answers 52%, and a larger cache answers no more: the rest are new boards), 8.8 million new tiles, 31 million moved
boards scored. Before, every moved board cost a cache probe, a transpose and eight table reads. Now a leaf reads the
table values of the moved lines of its afterstate once per direction; a new tile changes one line, so a moved board
costs one move-table read, five line reads and no transpose (its crossing lines are the transposed moved afterstate
with one cell replaced, by one pdep). The eight values are added in the order of rails, so the f64 are the same.
Measured: 1.50, 1.56 and 1.76 times at 3, 4 and 5 tiles (table above). Predicted 1.5 times in instructions: 1.53.

Tried and closed for version 30 (48 games at 3 tiles, instructions): the same leaf with a loop over the directions
1.953e11 (the general path is 2.264e11); one compiled copy per direction and line with a table of results 1.778e11;
the four directions written out 1.594e11; with a bit mask for the lines that move 1.444e11 (kept); selects in place
of the small array 1.623e11; one compiled copy per line index 1.462e11. Larger exact caches: 2^13, 2^14, 2^16
entries give 1.769e11, 1.764e11, 1.760e11 against 1.778e11 and more cycles (9.16e10, 9.63e10, 10.5e10 against
9.12e10); at 4 tiles 2^14 gives 1.827e11 against 1.894e11 and 1% in time. The cache stays at 2^12. The table as
f32 or fixed point: not done, the sums would change and a tie could turn.

### 11. luck --tracex, luckcol, the two-stage test with the paired fit

- runs/speed_apply_tracex.py FILE (for the owner of luck.rs): `--trace FILE --tracex` also writes the afterstate of
  every move and the last board. Without --tracex nothing changes. Check: runs/speed_check_tracex.sh OLD NEW. Result
  at 03:11 on the luck.rs of 02:35: ALL SAME (the same --out and trace bytes without the flag; with it the same
  --out, and on 24 games and 9,963 moves every afterstate is a move of its board and every next board one new tile).
- runs/speed_split.sh with SPLIT_BCOL=1 (in runs/ since 03:21): stage B writes its trace with --tracex, luckcol adds
  the win network one tile deeper in bands of 128, the fit takes it (--bsuffix _b_v2.fcol), the trace is removed.
  Run end to end at 03:20 on 64 games with a build of luck that has --tracex (0.5 s of GPU for 348 continuations).
  The fit needs a few hundred games of stage A: with 64 games its own weights are noise (worth 2.6 against 5.4 to
  6.0 with 784). Not done: weights fitted on another, larger run.
- src/bin/luckcol.rs (in the tree since 02:48): any luck column after the games, on the GPU.
- runs/speed_splitfit.py PREFIX M --pair PREFIX2 (in runs/ since 02:48): two players with the same N, SEED, SUM, M and
  POOL, paired by game of stage A. Measured on the player without the table sq8y against the player (784 games each,
  seed 41): 76.53% +- 0.57 and 76.65% +- 0.57, difference +0.12 +- 0.15 paired and luck-adjusted (+0.04 +- 0.19
  plain paired, +- 0.81 not paired). The known value of sq8y is +0.23 +- 0.13 (11,058 paired games from the arrival
  boards). The two stage A files are the same lines (the table acts from 32640), 76 of 4,374 continuations change
  their outcome (39 gained, 37 lost).

### 12. The pruned search (--cprob) as a pure function, on the CPU and with the games in flight

Found at 00:56: with --cprob the CPU search gave other --out bytes with 1 thread than with 2. Its table kept a chance
node under (board, depth), and the value of a node of depth 3 and more depends on the probability of the path that
reached it (which branches below it are cut), so the stored value was the one of the first visit.

- runs/speed_apply_cprobkey.py FILE (for the owner of src/search.rs). With cprob > 0 a node of depth 3 is kept under
  (board, 3, which of its two kinds of children are cut), a node of depth 4 to 7 under (board, depth, path
  probability), deeper nodes are not kept. Depth 1 and 2 do not depend on the path. Without --cprob the key is the
  depth as before. Check: runs/speed_check_cprobkey.sh OLD NEW (48 late games). Result at 03:14: without --cprob the
  same bytes as the old binary (3-ply, and 5-ply at 0 or 1 empty cells); with --cprob 0.2 the new binary gives the same
  bytes with 1 thread, with 2 threads and with 2 threads again; the old binary differs between 1 and 2 threads.
  Old against new with --cprob: 26 of 48 games have another line, no game another outcome. CPU time with 1 thread:
  4.78 s old, 5.33 s new (1.12 times: fewer table hits at depth 3). The gain of a pruned rule measured with the old
  binary has to be measured again.
- src/fastgpu.rs: the search wrapper of the games in flight carries the path probability and uses the same keys, so
  --gpuflight now takes --cprob (0 < cprob <= 1; G2048_GPUCPROB=0 sends pruned searches back to the CPU). No change to
  luck.rs. Check: runs/speed_check_gpucprob.sh NEW (the binary with the script above applied), CPU against GPU, 48
  late games each, ALL SAME at 03:14:

  | search | CPU, 2 threads | --gpuflight 64 |
  |---|---|---|
  | 5-ply at 0 or 1 empty cells, --cprob 0.2 | 4.1 s | 3.5 s |
  | 4-ply, --cprob 0.2 | 6.2 s | 3.8 s |
  | 5-ply at 0 to 2 empty cells, --cprob 0.05 | 14.5 s | 6.9 s |
  | 6-ply at 0 empty cells, --cprob 0.3 | 2.8 s | 3.1 s |
  | no --cprob, 5-ply at 0 or 1 empty cells | 14.5 s | 7.0 s |

  (Each time holds about 2.5 s of start. Pruning at 0.2 makes the 5-ply rule 3.5 times cheaper on the CPU, so the
  GPU has little left to gain on it; it gains where the pruning is weak.)
- Order for the owner: apply runs/speed_apply_cprobkey.py to src/search.rs, build, run both checks. With the new
  src/fastgpu.rs and an unpatched search.rs, --gpuflight with --cprob still gives fixed values (its own keys), but
  they are not the bytes of the CPU run.

### 13. The leaf for version 31 with squares and stages (src/fastline.rs `Tab31`, runs/speed_apply_v31.py)

For the owner of rails.rs: `python3 runs/speed_apply_v31.py src/bin/rails.rs` (on a rails.rs that has
runs/speed_apply_v30.py applied), build, `runs/speed_check30.sh OLD NEW`: 12 configurations of version 30, 6 of
version 31, 9 of version 31 with stages (stages at small tiles too, so that boards change stage inside a leaf), the
tables kept as f32, and the 23 older ones. Checked on the sources of 03:26 and 03:51: 50 of 50 the same bytes, ALL
SAME. The player gets one field (`lt`, the tables per stage, built once).

What it does. The stage of a board is given by its largest tile, and a move after a new tile raises the largest tile
only by merging two of them. So every board of a leaf is at the stage of the afterstate, unless the afterstate
holds its largest tile twice and the next size starts a stage: those leaves are scored board by board in full. The
other leaves use the leaf of version 30 on the stage's tables, and the nine squares are read with one pext each
(the index of a square is two cells of two rows next to each other).

Measured on a learned table (lsp.bin of 03:28, 4,061 moves per game; the same table four times for the run with
stages), 24 games at 3 tiles, 2 threads of one core, same bytes:

| version 31 | before | now | factor |
|---|---|---|---|
| squares, four stages (the general path before) | 1.810e11 instructions, 24.79 CPU s | 1.291e11, 19.28 s | 1.40, 1.29 in time |
| squares, one stage (the leaf of cycle 7 before) | 1.595e11, 20.2 s | 1.270e11, 19.2 s | 1.26, 1.05 in time |

Predicted 1.4 and 1.6 times in time: wrong. Version 31 is bound by the cache, not by instructions: 272 million
L1 misses per game against 96 million for version 30 (9 per moved board against 3), instructions per cycle 1.6
against 2.0. A moved board needs 5 new line reads and 4 to 5 new square reads, each in another cache line of a
512 KB table. Version 31 costs 0.80 CPU s per game at 3 tiles against 0.39 for version 30.

Tried for version 31 and closed:
- The tables as f32 (the file holds f32 and rails widens them, so widening at the read gives the same f64; kept
  behind G2048_LT32=1): 5.37e9 L1 misses against 6.61e9, but 1.614e11 instructions against 1.281e11 (a widening per
  read) and 3% more time. No gain.
- The squares that the new tile does not touch taken from the moved afterstate (36 reads per leaf, then a copy and 3
  to 6 new reads per board): 2.426e11 instructions against 1.595e11. Those reads were L1 hits already; the copy
  costs more than it saves.
- The stage test per board inside the fast leaf (in place of the split by leaf): 1.918e11 instructions.
What would make it as fast as version 30: fewer reads that change per move. That is a choice of the features, not
of the code: for example squares only on the two rows next to the largest tiles, or 16-bit table entries (4 times
more entries per cache line; the learner would have to round its tables, and then the sums are exact in any order).

### 14. Learning games several tiles ahead for the trainer (src/fasttd.rs, runs/speed_apply_tdtiles.py)

For the owner of src/bin/tdlines.rs: `python3 runs/speed_apply_tdtiles.py src/bin/tdlines.rs`, build,
`runs/speed_check_td.sh OLD NEW`. It adds `--tiles N`: the learning games are played N new tiles ahead (tile 2
only), by the rule of --ahead2 carried deeper (the best reward + value over the moves, a dead board 0, the mean over
the empty cells; --obj reach as --ahead2 does it). The tables, the learning rule and the report are not touched.
`--tiles 1` plays the same games as `--ahead2`.

Where the trainer's time goes (read from the code, one thread): a value is 17 reads through two index tables (line
and square to their shared entry), a transpose, and the stage from a loop over the 16 cells. One move of a 1-ply
game is about 6 values and one update (17 entries, three arrays). One move of --ahead2 is about 74 values. So
depth is paid in values of boards after a new tile, which is what the leaf code of rails makes cheap.

What src/fasttd.rs does: the last level reads the lines of the moved afterstate once per direction (a new tile
changes one line; the stage is taken once per afterstate, with the plain loop for the afterstates whose largest
tile is there twice when the next size starts a stage), and the levels above keep their values in a table that is
emptied at every move (the weights change between two moves). The f32 sums are in the trainer's order.

Check at 04:04 (one thread, the trainer is reproducible with one thread only): without --tiles the same OUT bytes
as before (1-ply, and --ahead2 in five forms: squares and stages, lines only, squares, --obj reach, --restart);
`--tiles 1` the same OUT bytes as the old `--ahead2` in the five forms; the shared reads the same bytes as the
plain loop at 2 and 3 tiles in four forms. ALL SAME.

Cost, one thread, untrained tables (games of about 1,000 moves):

| games played | CPU time per move | 200,000 games of 1,000 moves on the whole machine |
|---|---|---|
| old --ahead2 | 2.6 microseconds (200 games in 0.61 s) | about 35 s |
| --tiles 1 (the same games) | 1.6 microseconds (0.37 s): 1.65 times faster | about 20 s |
| --tiles 2 | 32 microseconds (12 games in 0.36 s) | about 7 minutes |
| --tiles 3 | 417 microseconds (4 games in 1.98 s) | about 90 minutes |

The whole-machine column is CPU time divided by 16 threads, not measured. Games of a trained table are 3 to 4
times longer. Each tile deeper costs 13 to 20 times. Next steps if --tiles 2 or 3 is used: tables read without
the two index tables (every image written at the update: about 1.3 times), and the level above the last with the
shared moves of rails.

### 15. The band reader for any set of shapes, in the trainer's --eval (src/fasttd.rs `Bands`, runs/speed_apply_tdbands.py)

Built at 04:57 when the screening showed that the shape L pays (lines, squares, L: 71% reach the 8192 at 2 tiles
ahead against 25.5% for lines and squares). For the owner of src/bin/tdlines.rs:
`python3 runs/speed_apply_tdbands.py src/bin/tdlines.rs`, build, `runs/speed_check_tdbands.sh OLD NEW`.

Two forms, both in `--eval` only (kept values are right only while the tables do not change):
- Default, exact: per band the values of its placements are kept and put back at their places in the trainer's
  order, then added in that order. The f32 of Net::v, so the same games. Check at 05:03, one thread: the same OUT
  bytes and the same --eval line with five shapes and four stages at 2 tiles, three shapes at 1 tile, five shapes
  at 3 tiles, lines and squares at 2 tiles; the learning games (--tiles, --ahead2) unchanged. ALL SAME.
  Gain: small. 8 evaluation games with five shapes at 2 tiles, one thread: 10 s to 8 s. The 113 values are still
  moved and added one by one. With lines and squares alone it is slower than Net::v, so the script uses it only
  above 17 reads. Predicted 3 times: wrong.
- `--evalsums`: the value is the sum of the 6 band sums, one table read per band seen before. Same run: 3 s
  (0.16 ms per move against 0.53 ms, 3.3 times; the rest is the look-ahead around the value). It is not the f32
  of Net::v: the same numbers added in another order. With G2048_BANDCHECK=1 every value is compared with the exact
  one and agrees within 2e-6 of the total size of its terms on the checked run (the terms are thousands and
  cancel: one value was -2.6691 against -2.6689). The games differ from the exact ones (mean score 46,755
  against 49,285 on 4 games: other games, not a measured difference of strength).
This is point 3 and point 6 of the design below, measured: the exact form buys little, the band sums buy the
factor. For the reader of rails and for the trainer's value itself, the decision is the owner's: define the value
as the sum of the band sums.

Also at 05:04: src/fastline.rs, one line. The leaf of version 30 stopped (a panic) when --ltab held several stages,
because it asked for a table of exactly 65,536 numbers where rails reads the first 65,536. My fault, in the tree
since 02:45. Found at 04:49 by reading my own code, no run of another agent is known to have hit it. Check:
runs/speed_check30.sh with one more configuration for this case, 51 of 51, ALL SAME.

### 16. rails --lshapes: the reader of any set of shapes, band by band (src/fastline.rs `Shapes`, runs/speed_apply_lshapes.py)

For the owner of rails.rs: `python3 runs/speed_apply_lshapes.py src/bin/rails.rs` (on a rails.rs with the scripts of
items 10 and 13 applied), build rails and shapecheck, then `runs/speed_check_lshapes.sh RAILS SHAPECHECK` and
`runs/speed_check30.sh OLD NEW`.

Use: `rails N SEED --v 31 --ltab FILE --lshapes lines,squares,L,T,S [--lstages 11,12,13] [--llayout F]`. The list
names the tables the file holds per stage, in the order of the file (65,536 f32 each). Any subset the layout
knows is read. The placement lists come from eval/tdlines_layout.txt (--llayout F for another file; the path is
taken from the directory rails is started in). Without --lshapes nothing changes.

The value of a board (the definition, written at the top of the code): 6 bands, the pairs of rows (0,1), (1,2),
(2,3), then the pairs of columns (0,1), (1,2), (2,3). A placement belongs to the first band that holds it, rows
before columns. Band sum = its table entries in the order of the shapes of the list and of their placements in
the layout, added from 0f32. Value = the band sums in order, added from 0f32, with the tables of the stage of the
board. It is the order of the trainer's --evalsums (src/fasttd.rs Bands::v_sums). The points earned on the board
are in the lines table of the file, as before; rails compares f32 values widened to f64.

Checks (05:11 to 05:30):
1. Bit for bit against the trainer's band sums on the same file (src/bin/shapecheck.rs: the rails reader from the
   tables, the rails reader through its table of band sums, and Bands::v_sums with its own parse of the layout):
   300,000 boards on five shapes with four stages (my table of 12,000 learning games), 200,000 on the networks
   agent's lines, squares, L table, 100,000 each on lines and T and on lines and squares: 0 boards differ. The
   boards are those of games played with the table plus random boards with tiles up to 8192. The leaf against a
   plain leaf: 0 of 32,770 differ. runs/speed_check_lshapes.sh repeats this on 8 tables made by the script
   (stages at small tiles too) and compares the fast leaf with the general look-ahead on 7 runs: ALL SAME.
2. With only lines and squares in the list the games are not the bytes of today's version 31: today's reader adds
   the 17 entries as f64 in the order of the file, the new one adds f32 band by band. 2,000 games each at 2 tiles
   ahead, same seeds, the networks agent's table scr_lines_squares.bin:

   | reader | 2048 | 4096 | 8192 | moves per game | CPU s |
   |---|---|---|---|---|---|
   | version 31 today | 99.60% | 93.00% | 29.05% | 3,985 | 193 |
   | --lshapes lines,squares | 99.65% | 93.05% | 31.15% | 4,038 | 601 |

   The difference at the 8192 is +2.1 points with a standard error of 1.45 (two samples of 2,000): the two
   readings agree. For lines and squares alone the old mode is 3 times faster and stays the one to use.
3. runs/speed_check30.sh on the other modes: 51 of 51, ALL SAME.

The leaf. A board after a new tile and a move is the moved afterstate with one line replaced: the 1 or 2 bands
along the line and the 3 across are asked from a table of 2^16 band sums per thread (1 MB), the other band sums
come from the moved afterstate. Counted on five shapes with four stages at 3 tiles: 76 band asks per leaf, 10.4%
of them not in the table (each one costs its 16 to 21 table reads). Table size, 4 games of lines, squares, L:
2^14 12.0 CPU s, 2^16 10.6 s, 2^18 11.8 s, 2^20 18.9 s. Steps of the leaf on the same 4 games, same bytes:
board by board through the band table 1.476e11 instructions; one pext per placement and no bounds checks
1.358e11; the six bands written out with the miss on a cold path 8.93e10; 2^16 entries 7.59e10.

Standing benchmark, CPU s per game on the two threads of one core, seed 9, --no4 2:

| depth | five shapes, 4 stages | lines, squares, L | version 31 (lines, squares, 4 stages) | version 30 |
|---|---|---|---|---|
| 3 tiles ahead | 2.9 (4 games, 4,934 moves); 2.7 with the table of board values of 06:00 | 2.6 (4 games, 5,508 moves) | 0.80 | 0.37 |
| 4 tiles ahead | 20.3 (2 games); 21.3 against 22.9 on one game with the table of board values | 19.7 (2 games, 6,801 moves) | 7.16 | 3.64 |
| 5 tiles ahead | 133 (2 games) | not run | 39.5 | 20.1 |

The five-shape table here is my own, 12,000 learning games: the cost per move is what the line measures, not
the strength. Five shapes cost 3.7 times version 31 at 3 tiles, 2.8 times at 4 tiles and 3.4 times at 5 tiles; reading the 113 entries
of every board would cost about 8 times. My design said 23 reads per board against 113; the count is 4.2 asks and
0.44 misses of 19 reads, about 12 reads per board, but an ask costs more instructions than a read.
Open: the miss (a band sum is rebuilt from all its placements when 2 of its 8 cells change), and the level above
the leaf.

### 17. rails --pcut P: the look-ahead cut by path probability (src/fastline.rs `ahead_pcut`, runs/speed_apply_pcut.py)

For the owner of rails.rs: `python3 runs/speed_apply_pcut.py src/bin/rails.rs` (on a rails.rs with the scripts of
items 10, 13 and 16), build, then `runs/speed_check_pcut.sh RAILS`, `runs/speed_check30.sh OLD NEW` and
`runs/speed_check_lshapes.sh RAILS SHAPECHECK`. On the source of 05:35: 12 of 12, 51 of 51 and 15 of 15, ALL SAME.
The script adds one field (`pcut`), one branch at the top of `ahead` for v >= 30, a count per move and a report
line on stderr at the end of a run with --pcut. Versions 30 and 31 with every reader (lines, squares and stages,
--lshapes), with or without --nospec.

The rule. A node is an afterstate a with n new tiles still to look ahead and the probability p of its path: 1 for
the afterstates of the board to move, p * w / (empty cells) after a new tile of weight w (0.9 for the 2, 0.1 for
the 4; 1 for the 2 where --no4 drops the 4). V(a, n, p) = the score of a when p < P; the leaf of rails when
n <= 1; else the mean over the new tiles of the best V(board after my reply, n - 1, p * w / empty cells), with the
loops and the sums of the exact look-ahead. A node whose boards after a new tile are all cut is the leaf of rails
(the same sums), and is taken from the fast leaf.

Why it does not depend on the threads or on the order of evaluation. V is a function of (a, n, p). The table of
the cut look-ahead (2^14 entries per thread) keeps a value under what it depends on: for n = 2 the board and two
bits (is the board after a 2 cut, is the board after a 4 cut), since its children are leaves or scores; for n >= 3
the board, n and the bits of p. A value computed on a short path is never used for a long one: another p is
another key. The leaf and the score depend on the board alone and keep their exact caches. The price: a board
reached by two paths of different probability is computed twice (about half of the nodes are answered by the
table, see the counts).

Checks (runs/speed_check_pcut.sh): with P = 1e-300 (nothing is cut) the bytes are those of the exact look-ahead
on 6 configurations (version 30 at 2, 3, 4 tiles with and without --no4 and --when, version 31 with stages, the
shapes reader); with P = 1e-2, 3e-2, 1e-3 the bytes are the same with 1, 2 and 4 threads, without the table
(G2048_PCUT_NOTABLE=1) and with --nospec, on 6 configurations up to --ahead 6. Without --pcut: unchanged bytes.

Cost (06:10 to 06:45, 2 games each, seed 9, two threads of one core; version 30 with its defaults of 05:35, five
shapes = my table of 12,000 learning games with four stages). The games do not have the same length, so the cost
per move is the number to compare; "leaves" and "nodes" are per move.

| look-ahead | CPU s per game | moves per game | ms per move | per move |
|---|---|---|---|---|
| v30 exact --ahead 4 --no4 2 | 6.5 | 11,016 | 0.59 | exact look-ahead |
| v30 exact --ahead 5 --no4 2 | 28.2 | 6,882 | 4.10 | exact look-ahead |
| v30 --ahead 5 --pcut 1e-2 | 3.0 | 11,604 | 0.26 | 276 expanded, 2,069 leaves, 2,102 cut |
| v30 --ahead 5 --pcut 1e-3 | 20.8 | 10,243 | 2.03 | 1,579 expanded, 18,002 leaves, 15,866 cut |
| v30 --ahead 5 --pcut 1e-4 | 68.0 | 9,084 | 7.48 | 4,984 expanded, 76,566 leaves, 48,934 cut |
| v30 --ahead 6 --pcut 1e-2 | 2.5 | 7,004 | 0.36 | 446 expanded, 2,634 leaves, 2,852 cut |
| v30 --ahead 6 --pcut 1e-3 | 40.4 | 10,942 | 3.69 | 3,969 expanded, 32,818 leaves, 32,374 cut |
| v30 --ahead 6 --pcut 1e-4 | 391.9 | 14,765 | 26.54 | 19,792 expanded, 216,393 leaves, 175,037 cut |
| five shapes exact --ahead 4 --no4 2 | 19.8 | 5,334 | 3.70 | exact look-ahead |
| five shapes exact --ahead 5 --no4 2 | 137.2 | 5,123 | 26.77 | exact look-ahead |
| five shapes --ahead 5 --pcut 1e-2 | 6.8 | 5,124 | 1.34 | 196 expanded, 1,690 leaves, 1,710 cut |
| five shapes --ahead 5 --pcut 1e-3 | 74.5 | 5,482 | 13.58 | 1,544 expanded, 18,342 leaves, 16,477 cut |
| five shapes --ahead 5 --pcut 1e-4 | 251.8 | 4,381 | 57.46 | 5,129 expanded, 84,996 leaves, 58,132 cut |
| five shapes --ahead 6 --pcut 1e-2 | 7.2 | 4,548 | 1.57 | 333 expanded, 2,109 leaves, 2,263 cut |
| five shapes --ahead 6 --pcut 1e-3 | 136.4 | 5,502 | 24.79 | 3,607 expanded, 32,210 leaves, 31,948 cut |
| five shapes --ahead 6 --pcut 1e-4 | 989.4 | 5,584 | 177.18 | 19,664 expanded, 229,254 leaves, 191,842 cut |

More rows (07:21 to 07:25, the same conditions): 

| look-ahead | CPU s per game | moves per game | ms per move | per move |
|---|---|---|---|---|
| lines and squares --ahead 5 --pcut 1e-2 | 2.7 | 6,480 | 0.42 | 213 expanded, 1,779 leaves, 1,784 cut |
| lines and squares --ahead 6 --pcut 1e-2 | 2.6 | 5,528 | 0.47 | 412 expanded, 2,387 leaves, 2,586 cut |
| five shapes --ahead 5 --pcut 3e-3 | 27.8 | 5,515 | 5.03 | 683 expanded, 6,642 leaves, 6,411 cut |
| five shapes --ahead 6 --pcut 3e-3 | 39.1 | 5,363 | 7.29 | 1,321 expanded, 9,830 leaves, 10,101 cut |
| v30 --ahead 6 --pcut 3e-3 | 21.4 | 14,314 | 1.50 | 1,747 expanded, 11,434 leaves, 11,771 cut |
| lines and squares --ahead 6 --pcut 3e-3 | 14.9 | 6,880 | 2.17 | 1,459 expanded, 10,332 leaves, 10,507 cut |
| lines and squares --ahead 5 --pcut 1e-3 | 27.0 | 7,808 | 3.46 | 1,646 expanded, 18,744 leaves, 16,461 cut |

The three players side by side: "The three players with and without the cutoff" in the standing benchmark section.

With a version under 30 --pcut is ignored.

Flags: version 30: `rails N SEED --v 30 --ahead A --pcut P`; five shapes: `rails N SEED --v 31 --ltab FILE
--lshapes lines,squares,L,T,S --lstages 11,12,13 --ahead A --pcut P`. No --no4 with --pcut (it can be given: the
4 is then dropped from that tile on and the 2 counts with weight 1).
Reading of the table: at P = 1e-2 the look-ahead is cheaper than the exact 4 tiles and reaches 3 tiles deep on
the likely lines only; at P = 1e-3 it costs 3 to 4 times the exact 4 tiles; at 1e-4 more than the exact 5 tiles
with --no4 2, because the 4 is followed where --no4 dropped it.
Also in this swap: the score of the shapes reader goes through the band table (`Shapes::full`; the plain reading
is `Shapes::plain`, which src/bin/shapecheck.rs now uses as its reference): five shapes at --ahead 4 --pcut 1e-2,
one game, 5.86 to 5.10 CPU s, same bytes.
Open: a key for n >= 3 that is coarser than p and still exact (the value changes only when p crosses one of a
few thresholds given by the empty cells of the children), to get the transpositions back.
Closed for the exact reading of five shapes at 4 tiles: larger exact caches (2^14: 2% fewer instructions, 2% more
time; 2^16: 3% fewer, 10% more time).

### 18. tdlines --play K: fresh band sums and the fast look-ahead (src/fasttd.rs `Bands::play`, runs/speed_apply_tdplay.py)

For the owner of tdlines.rs: `python3 runs/speed_apply_tdplay.py src/bin/tdlines.rs` (on the tdlines.rs of 06:42,
the one with --play), build, then `runs/speed_check_tdplay.sh OLD NEW`. On that source: ALL SAME (07:16).
src/fasttd.rs was swapped at 07:08:52 and 07:16:30; the trainer as it is gives the same bytes on the new file.
Merged by the networks agent at 07:27.

A fault found first. `--play K` reads its band sums through `Bands::v_sums`, which keeps a sum in a table of its
thread. That table was written for tables that do not change (--eval). In a learning game the weights change at
every move, and the sums stayed: the look-ahead read sums that were up to a whole run old. Proof: the trainer's
own loop with the sums kept without limit (`--playplain --playkeep 4000000000`) writes the bytes of the binary
before; with the sums read again at every move it writes other bytes. Size of the fault, counted on the
fine-tuning command (five shapes, four stages, `--load` the table after round 2, `--play 2 --target search
--beta 0.3 --restart 0.5`, 8 games, 28,000 to 40,000 moves, G2048_PLAYAUDIT):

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

Speed, the fine-tuning command, 12 games, one thread, one job of the fast lane (07:42, src/fasttd.rs of cycle 14).
Every row with its own count of moves (G2048_PLAYSTAT=1): the variants do not play the same games.

| look-ahead of the learning games | CPU s | moves | us per move | against the binary before |
|---|---|---|---|---|
| the binary of 06:42 (sums kept without limit) | 5.80 | 51,220 | 113 | 1 |
| the trainer's own loop on fresh sums (--playplain) | 5.78 | 50,069 | 115 | 0.98 |
| fast look-ahead on fresh sums (the default of the script) | 4.31 | 50,069 | 86 | 1.31 |
| fast look-ahead, --playkeep 4 | 3.05 | 44,495 | 69 | 1.65 |
| fast look-ahead, sums kept without limit | 3.17 | 49,907 | 64 | 1.78 |

Correction of the cycle 13 report: it gave 1.66 times for --playkeep 4 against the fresh look-ahead. That number
divided the CPU time of two runs that do not play the same number of moves. Per move --playkeep 4 is 1.25 times
faster than the fresh look-ahead (69 against 86 us).
Against the trainer's own loop on fresh sums, which is the same learning with the same bytes, the fast look-ahead
is 1.34 times faster. Predicted: 2 to 2.5 times. The prediction was wrong because the cost is not the look-ahead's
structure: it is the 1,573 band sums that are read from the weights at every move.

Where the time of a learning game goes (perf, 07:30): 47% the look-ahead (moves, the table of the move, the asks),
38% the band sums read from the weights (1,573 per move, 19 placements each), 5% `learned`, 4% the learning step
and the two values of the game loop. So:
- the updates of the 113 placements are 4% of the time: batching them by table cannot give more than that;
- the value of the played afterstate reused from the search: it saves 113 to 226 reads per move out of about
  30,000, under 1%;
- half of the look-ahead's work is the first new tile being a 4 (weight 0.1): see --playcut, item 19.

What a learning step invalidates (asked in cycle 14; G2048_PLAYAUDIT counts it). A step changes 113 weights of one
stage. A band sum is changed when one of its 19 placements reads one of them, in any place of the board, since a
shape has one table for all its placements. Counted on the same games: of the band sums of a move, about 370 of
1,573 were also read in the move before (1,203 are new boards). Of the reads of those, 33% still hold the fresh
value after the step (24% when sums are kept without limit). So an exact repair can save at most about 120 sums
per move, 8% of the sums and 3% of the time, before the cost of knowing which ones: to know it, the 19 indices of
the sum must be computed, which is most of the work of reading the sum again. Closed. The boards of two moves in
a row are built from the cells of the board that has just learned.

The band sum itself (cycle 14, 07:28 to 07:35; every variant with the bytes of the trainer's loop unless said):
- one index without a branch for every placement, `pext(pext(cells, m1) * 0x0001000100010001, m2)`, and a compact
  list per band: 37% fewer instructions per run, 1.13 times faster (4.71 to 4.16 CPU s, three pairs in one job).
  Predicted 1.18. Installed.
- the copy of the weights by plain index: predicted 1.3 times, got 1.05 (L1 misses fall by 31%). Kept.
- four accumulators for the 19 additions (other rounding, so other bytes): 5% more instructions per cycle. Dead.
- a table of windows of 6 cells inside the band: the 1,613 sums of a move hold 2,171 distinct windows of 6 cells
  (of 3,226), 1,703 distinct blocks of 4 cells (of 4,839), 1,001 distinct lines (of 3,226). It would save a
  quarter of the weight reads, add two asks per sum and change the rounding. Dead.
- What bounds the sum now: one L1 miss per weight read, 27,000 per move, about 40% of the cycles. The weights in
  use by a move do not fit the 32 KiB of L1.

### 19. tdlines --playcut P: the learning look-ahead cut by path probability (src/fasttd.rs, runs/speed_apply_tdplaycut.py)

For the owner of tdlines.rs: `python3 runs/speed_apply_tdplaycut.py src/bin/tdlines.rs` (on a tdlines.rs that has
runs/speed_apply_tdplay.py), build, then `runs/speed_check_tdplaycut.sh OLD NEW`. On the live source of 07:27:
ALL SAME. Without --playcut: unchanged bytes.

The rule (`Bands::look`). The probability of a path is 1 at the boards after my move, times 0.9 / (empty cells)
for a first new tile 2, 0.1 / (empty cells) for a first new tile 4, 1 / (empty cells) for a later tile (always a
2, as in --play). A board after a new tile whose path is under P is not looked into: my replies to it are worth
their reward plus their table value. A node whose new tiles are all cut is the last level of --play. At --play 2:
P between 0.1 / E and 0.9 / E does not follow the first 4 on boards with E empty cells or more; P above 0.9 / E
looks one tile ahead there.
The value is a function of (board, tiles left, first tile or not, probability of the path). The table of the move
keeps a value only where it does not depend on the probability (the last level; two tiles left below the first
tile). So the result does not depend on the order of evaluation. One thread gives the same bytes at every run;
with several threads the trainer is not reproducible, with or without the cut.

Checks (runs/speed_check_tdplaycut.sh): before and after the script the same OUT bytes without --playcut (--play
1, 2, 3, both targets, 1-ply learning); --playcut 1e-30 gives the bytes of no cut at --play 2 and 3; with
G2048_PLAYCHECK=1 every move is compared with the plain definition (`look_ref`: no table of the move, no shared
reads, the band sums one by one) and no move differs, at --play 2 with P = 0.012, 0.02, 0.05, 0.2, at --play 3
with P = 0.02, 0.003 (five shapes with stages) and on lines and squares. The comparison is for --playkeep 0.

Cost and what the cut changes (the fine-tuning command, 12 games, one thread; G2048_CUTAUDIT=1 makes every move
again without the cut):

| --play 2 | us per move | against no cut | moves that differ from no cut | value lost per move | the number of the picked move is off by |
|---|---|---|---|---|---|
| no cut | 83.5 to 87.5 | 1 | | | |
| --playcut 0.012 | 79.4 | 1.05 | 0.26% | 0.08 | 2.3 |
| --playcut 0.02 | 62.9 | 1.33 | 1.90% | 0.71 | 22.2 |
| --playcut 0.05 | 50.5 to 54.4 | 1.6 | 3.44% | 1.44 | 43.8 |
| --playcut 0.1 | not timed | | 4.70% | 4.81 | 67.7 |
| --playcut 0.2 | 21.6 | 3.9 | 16.54% | 36.1 | 214 |
| --playkeep 4 (no cut), for comparison | 68.6 to 72.4 | 1.2 | 0.78% | 0.11 | 31.6 |
| --playkeep 4 --playcut 0.02 | 52.2 | 1.68 | not counted | | |
| --playkeep 4 --playcut 0.05 | 43.9 | 2.0 | not counted | | |

At --play 3 (2 games): no cut 494 us per move, --playcut 0.02 229, --playcut 0.005 326.
Reading: not following the first 4 (P = 0.05) is 1.6 times cheaper and changes 3.4% of the moves. --playkeep 4
changes 0.8% of the moves for 1.2 times. Both together are 2.0 times. Predicted for P = 0.05: 1.6 to 1.9 times.
Which of them still learns as well is a question for the learning runs; these counts say only how far the
look-ahead moves from the full one.

### 20. rails --lhand E: the learned tables before 2^E, version 30 from it on (runs/speed_apply_lhand.py)

For the owner of rails.rs: `python3 runs/speed_apply_lhand.py src/bin/rails.rs` (on the rails.rs of 06:42, the one
with --pcut and --lshapes), build, then `runs/speed_check_lhand.sh OLD NEW LTAB5 LTAB2` (a five-shape table and a
lines-and-squares table, both with `--lstages 11,12,13`) and `runs/speed_check30.sh OLD NEW`. On that source: 41 of
41 and ALL SAME (08:19). No file of mine changes: the switch is in rails.rs alone.

`rails N SEED --v 31 --ltab FILE [--lshapes ... --lstages ...] --lhand E [--ahead A --no4 L --pcut P ...]`.
While the largest tile of the board to move is under 2^E the move is chosen by the learned tables. From 2^E on it
is chosen by version 30: its line scores with the weights of the command line or the defaults (--mempty, --mmerge
and the others, as with --v 30), and every other option as given. The largest tile of the board to move decides,
so all the leaves of one look-ahead are valued by the same function and the two scales never meet in one maximum.
How: the player holds a second player (version 30, the same options); the game loop takes it for the moves from
2^E on. Each player has its own exact cache: the cache is emptied when the player changes, once per game. The
corner frame of technique 12 is chosen with the score of the player of the move.
The switch is in the game loop of a run of games. It is not in --cdump or --eval HEX.

Checks (runs/speed_check_lhand.sh, 6 games, --ahead 2, --ahead 3 --no4 2, --ahead 5 --pcut 1e-2):
1. without --lhand the bytes are unchanged (version 30, five shapes, lines and squares);
2. `--lhand 0` gives the output of `--v 30` with the same options, for both readers (the line "rails v31" reads
   "rails v30"; no other byte differs);
3. `--lhand 16` gives the bytes of the learned tables;
4. `--lhand 11` and `--lhand 13` give the same bytes with 1, 2 and 4 threads and with --nospec, and differ from
   both pure players.

### 21. The rails reader for the trainer's larger shapes (tdlines --big; src/fastline.rs `Shapes`, no change in rails.rs)

`rails N SEED --v 31 --ltab TABLE --lshapes lines,squares,L,T,S --lstages 11,12,13 --llayout
eval/tdlines_layout_big.txt [--ahead 6 --pcut 1e-2] [--lhand 13]`. The layout decides: its lines
"bigshape NAME cells K stage S placements N offset O" add the shape to the boards of stage S, read after the listed
shapes, its table of 16^K numbers at the place O of the file (after the tables of all the stages, as tdlines
writes them). 5 and 6 cells. A placement must lie in two adjacent rows or columns: L5, P5, Y5, C5, N5 and R6 of
tdlines all do.
The value of a board is its band sums as before: per band the 4-cell shapes in their order, then the larger
shapes of the board's stage in the order of the layout; then the six bands. These are the bits of the trainer's
band reader (item 22) and of the definition written from the layout in src/bin/shapecheck.rs. The trainer's own
order of the additions (Net::v: the larger shapes first, one sum) gives the same numbers up to the rounding of
f32: at most 1.4e-6 of the size of the terms on 665,000 boards.

Checks: `runs/speed_check_big.sh RAILS SHAPECHECK TABLE [LAYOUT]` (shapecheck on 300,000 boards and more; the fast
leaf against the general look-ahead at 2 and 3 tiles; the same bytes with 1, 2 and 4 threads, with --pcut and with
--lhand 13; --lhand 16 = no --lhand), then the checks of the reader on the present tables
(runs/speed_check_lshapes.sh, speed_check_lhand.sh, speed_check_pcut.sh, speed_check30.sh): see the swap line of
the journal. On td/g_big.bin.r1 (L5 and P5 at stage 3, 185 reads per board there): ALL SAME.

Cost of the readings of td/g_big.bin.r1 (five shapes, L5 and P5 in the last stage; 09:12 to 09:20, 2 games each,
seed 9, two threads of one core, both busy):

| look-ahead | CPU s per game | moves per game | ms per move |
|---|---|---|---|
| --ahead 6 --pcut 1e-2 | 48.1 | 14,300 | 3.36 |
| exact --ahead 3 --no4 2 | 4.9 | 7,293 | 0.67 |
| --ahead 6 --pcut 1e-2 --lhand 13 | 10.8 | 14,823 | 0.73 |
| exact --ahead 4 --no4 2 | 40.4 | 9,576 | 4.22 |

The games are long with this table (the two games at --ahead 6 --pcut 1e-2 both reached the 16384), so a reading
costs more than the cost per move says: 2,000 games at --ahead 6 --pcut 1e-2 are about 27 CPU-hours, against 4 for
the five-shape table. With --lhand 13 the same reading is 6 CPU-hours: version 30 plays the moves after the 8192.
Where the time goes at --ahead 6 --pcut 1e-2 (perf, one game): 46% the band sums read from the tables, 38% the
leaf, 7% the cut look-ahead, 4% the scores of the cut nodes. Per move: 511 nodes expanded, 2,679 leaves asked.

Dead for this table (09:23 to 09:27, one game at --ahead 6 --pcut 1e-2, one thread alone on its core, same bytes
every time): the band table at 2^15 entries 30.00 CPU s, 2^16 (kept) 27.95 and 28.09, 2^17 28.88, 2^18 32.78; the
table of board values at 2^14 instead of 2^12: 27.76 (inside the noise). Predicted 5 to 15% from a larger band
table. A larger table has fewer L1 misses (8.3e9 against 9.7e9 per game) and more time. The 673,000 L1 misses per
move are the asks of the band table (about 600,000 per move), not the sums read from the weights.

The table of band sums with entries of 8 bytes (09:28 to 10:10; src/fastline.rs, same bytes of every game). An
entry was 16 bytes (the 64-bit name of the sum, the f32, padding). A band sum is named by 38 bits (8 cells, band,
stage). The product of the name by an odd number modulo 2^38 can be undone, so its upper 16 bits are the slot and
its 22 lower bits are kept in the entry next to the f32: the slot and the kept bits are the whole name, a found
entry is the right sum, and the entry is 8 bytes. 2^16 entries are 512 KB per thread instead of 1 MB.

| table of band sums | big table, --ahead 6 --pcut 1e-2, one thread alone (3 rounds) | five shapes, exact 4 tiles, one thread alone (2 rounds) | big table, both threads of the core busy (3 rounds) | five shapes exact 4 tiles, both threads busy (2 rounds) |
|---|---|---|---|---|
| 2^16 entries of 16 bytes (before) | 29.54 CPU s | 25.44 | 107.5 | 71.2 |
| 2^16 entries of 8 bytes (kept) | 27.97 (1.056) | 23.61 (1.077) | 96.6 (1.11) | 66.8 (1.065) |
| 2^17 entries of 8 bytes | 27.29 (1.082) | 22.75 (1.118) | 101.5 (1.06) | 65.2 (1.09) |

Predicted 3 to 8%. The readings run with both threads of a core busy and the big table is the main line, so 2^16
entries of 8 bytes are kept. Swapped at 10:30:11 after speed_check_big (8), speed_check_lshapes (15),
speed_check_lhand (41), speed_check_pcut (12) and speed_check30 (51), all ALL SAME. The two threads of a core share its 1 MiB of L2: two tables of 1 MB do not fit, two
of 512 KB do. At most 8 stages (3 bits of the name).
Not tried, by the count: the table of the cut look-ahead (32-byte entries, 512 KB per thread) is asked 785 times
per move, the band table about 270,000 times and the table of board values 134,000 times. Shrinking the first
cannot matter. What is left in the reader is about a million small lookups per move that miss the L1 (band sums,
board values, the move tables, the weights): a structural change, not a table size.

### 22. tdlines --eval --evalsums with --big through the band reader (src/fasttd.rs `Bands::add_big`, runs/speed_apply_tdbig.py)

For the owner of tdlines.rs: `python3 runs/speed_apply_tdbig.py src/bin/tdlines.rs` (on the tdlines.rs with --big),
build, then `runs/speed_check_tdbig.sh OLD NEW SHAPECHECK [TABLE LAYOUT]`.
Before, a table with --big was evaluated with the plain reading of every board, with or without --evalsums. After,
with --evalsums the value is the band sums with the larger shapes (the definition of item 21, the numbers rails
reads from the same file). Without --evalsums: the plain reading as before. Without --big: nothing changes.
Measured on td/g_big.bin.r1, 4 evaluation games at two tiles, one thread: 17.8 CPU s (0.60 ms per move) before,
4.7 CPU s (0.14 ms per move) after: 4.2 times per move. The games are not the same games: the band sums differ from
the plain reading by rounding, and a rounding can turn a move.
`Bands::v_exact` also knows the larger shapes (read cell by cell, first, as Net::v does): the bits of Net::v.
`Bands::play` (the learning look-ahead) refuses them.
Checks (runs/speed_check_tdbig.sh, one thread; ALL SAME at 09:10 on the tdlines.rs of 08:42): without --big the
same OUT bytes and --eval line; with --big (L5, P5, N5 and R6 at stage 3, C5 at stage 2, tables learned in the
check) the same OUT bytes, and without --evalsums the same --eval line; with --evalsums every value of the
evaluation within 2e-6 of the size of its terms from the plain reading (G2048_BANDCHECK=1) and the same --eval line
with and without that comparison; shapecheck on the table learned in the check and on td/g_big.bin.r1: the
trainer's band sums, the rails reader and the definition give the same bits, and the trainer's exact reading
gives the bits of Net::v. runs/speed_check_tdplay.sh on the new src/fasttd.rs: 12 of 12.
src/fasttd.rs and src/bin/shapecheck.rs swapped at 09:11:25.

### 25. gputd: the trainer of the shape tables on the GPU (src/bin/gputd.rs, kernels/tdshapes.cu; 2026-11-18 15:50 to 16:10)

Why: training became the limit of the main line (500,000 games of the nine-stage table in 992 s on 2 cores) and the
GPU was idle. In the tree since 16:07:22 (new files).
`gputd OUT GAMES SEED --shapes .. --stages .. --sums .. --big NAME@STAGE,.. --load RAW --freeze S --pool FILE
--pstages W,W,W,W,W --beta B --rounds R [--raw] [--rawout FILE] [--inflight K] [--layout FILE]`: the options and
the files of tdlines (the raw file to load, OUT with the images and the fold, OUT.rK per round, the layout file,
which comes out as the trainer's byte for byte).
The rule is the trainer's: 1-ply afterstate temporal differences, per entry the step beta * rate * delta / (entries
read) with rate = |E| / A (1 while A = 0), tied symmetric entries, stages by largest tile and by tile sum, larger
shapes per stage, --freeze, start boards drawn from the pool by the class weights.
One difference, forced by the GPU: K games run in step (default 16,384) and do not see each other's updates. With
every game making its full step the table was destroyed in one second (53 moves per game against 549 without
learning). A step is three kernels: every game moves, computes its error and counts itself on the entries it
reads; every game applies its error with the rate capped at 1 / (games that hit the entry in this step); the
counts are cleared. m games on one entry with a small rate r add up to what m updates in a row give; above 1 / m
the cap stands for the fact that updates in a row would have seen each other.

Measured on the networks agent's table (nine stages, L5 and P5 in stages 3 to 8, 113 to 185 entries per board,
15.5 million numbers), start table td/g9c_raw.bin, pool td/pool_late16.bin, --freeze 4:
- 6.15 million positions per second with learning (24.9 without), 653 to 710 moves per game: 500,000 games in 53 s,
  1.5 million in 173 s. The CPU trainer: 330.8 million steps in 992 s on 2 cores, 167,000 positions per second per
  core. So 37 cores' worth.
- The check, the trainer's own reading (tdlines --eval 400 --ahead 2 --evalsums from the 16384 boards of the dump):
  the 32768 in 0.00% for the start table; 5.50%, 9.25%, 11.75% after 0.5, 1.0, 1.5 million games on the GPU; 6.75%,
  7.75%, 10.25% for the same rounds on the CPU (one standard error is about 1.4 points).
- Learning steps per stage after 500,000 games: 128.7, 86.2, 44.7, 25.5, 41.6 million on the GPU; 129.2, 87.8, 45.2,
  25.2, 43.4 on the CPU.
Not built: games from an empty board with the pools of the trainer's own boards (only --pool, or every game from
empty), --obj reach, --fixed, learning games ahead.
My morning estimate ("about the whole CPU for 1-ply learning") was for lines and squares, where the CPU does 5 to
15 million moves per core second. With 185 entries per board the CPU is 30 times slower per position.

gputd, additions of 17:30 to 19:05 (in the tree since 18:08:34, built against the tdlines.rs of 13:12:46).
- `--endat E`: a learning game ends when a tile of 2^E is made; that afterstate is worth 0. Nine stages with
  --endat 15: 26,194 of 500,302 games end at the 32768, the last stage takes 22.3 million steps instead of 41.6; the
  32768 at two tiles reads 6.25% and 12.75% after 0.5 and 1.5 million games (5.50% and 11.75% without).
- `--restart P` without --pool: games from an empty board and pools of the trainer's own boards, as tdlines.
  Five shapes, four stages, read at two tiles from an empty board:

  | trainer | games | time | 8192 | 16384 |
  |---|---|---|---|---|
  | CPU, 2 cores | 300,000 | 772 s | 86% | 9.3% (300 games) |
  | GPU, 512 in step | 300,000 | 595 s | 88% | 15.0% |
  | GPU, 2,048 in step | 300,000 | 149 s | 86% | 14.7% |
  | GPU, 16,384 in step | 300,000 | 38 s | 44% | 0.7% |
  | GPU, 16,384 in step | 1, 2, 3 million | 156, 341, 530 s | 85%, 91%, 92% | 10.7%, 0.3%, 0.0% |

  From an empty table the games in step cost learning per game: 2,048 in step learn as the CPU per game (4.7 million
  positions per second), 16,384 need about three times the games. The loss of the 16384 with more games is not the
  GPU: I suspected the single-precision sums E and A and built double sums; the same run then reads 10.3%, 0.8%,
  0.0% (1,000 games each), and the nine-stage run reads 6.5%, 8.7%, 11.8% against 11.3% for the float table after
  1.5 million games. Refuted, not installed (tdshapes_v4_double.cu in the speed scratch directory). The networks
  agent had seen the same on the CPU: more 1-ply learning from an empty board makes the reading ahead worse.
- Limits: 16 stages in all, 320 entries per board (tested with L5, P5, Y5: 209). shapecheck on a sixteen-stage
  table and on the Y5 table: ALL SAME.
- `--eval G --ahead K (1 or 2) [--evalpool FILE --evalmin E --evalmax E] [--evalend E] [--evalout FILE]`: the
  reading of tdlines on the GPU, after every round or alone with GAMES = 0. One thread per game and 128 threads per
  game for the branches (move, empty cell, first new tile). Same random numbers, the trainer's order of the
  additions, no fused multiply-add: on 100 games from the 16384 pool the printed line is the line of
  `tdlines --eval` without --evalsums (32768 20.00%, tile sums 23846, 30534, 37876, mean 30065, 4456 moves).
  1,000 games in 143 s (125 s with --evalend 15) from the 16384 pool, 286 s from an empty board; the CPU plain
  reading takes 120 s for 100 games on 2 cores, the band reader 11 minutes per 1,000 games on a core.

gputd and the readers, additions of 19:05 to 20:30.
- 32 stages (--lstages plus --lsums) in the rails reader (a stage is 5 bits of the name of a band sum) and in gputd
  (8 by largest tile, 32 in all); in the tree since 20:06:45; runs/speed_check_stages32.sh (7 of 7) and the whole
  regression ALL SAME; a 25-stage table trained and read by gputd: shapecheck ALL SAME.
- 48 stages since 03:18:53 on 2026-11-19 (a stage is 6 bits of the name of a band sum, KBITS 41; gputd: 48 tile sums,
  64 counters; the trainer's band reader had no limit): runs/speed_check_stages48.sh 8 of 8, the whole regression ALL
  SAME, same md5 on the 12, 16, 20 and 22-stage tables; a 48-stage table trained by gputd (400,000 games in 201 s) and
  read by gputd and by tdlines --eval --evalsums: the same line on 200 games; shapecheck ALL SAME; 49 stages refused.
- 64 stages and the tight rule (2026-11-19: gputd and its kernel 13:39:36, the reader and shapecheck 14:16:21). The
  networks agent's rule (tdlines --tight E:S1,..,Sk; layout line `tight E S1,..,Sk N`): a board whose stage by tiles and
  sums is Sj and that has E or fewer empty cells reads the twin stage N + j - 1; the blocks of the twins follow those of
  the N stages. gputd: the kernel's stage function counts the empty cells (Par has tight_e, tight_n, tmap[64]); 96
  counters. Reader: the stage of a board is in the name of a band sum already and the board table and the memos are
  keyed by the board, so no cache changes; the leaf (`leaf_tight`) takes the stage of every board by its own empty
  cells, reads the band sums of the moved board at the stage most boards of that direction have and uses them only for
  boards of that stage. Without a tight line the old leaf runs (same bytes, same speed). Checks: runs/speed_check_stages64.sh
  8 of 8; shapecheck --twin FILE LAYOUT (new): td/e52_raw.bin (every twin a copy) reads the same bits as the table of
  record on 911,777 boards and 46,829 leaves; the same rails games from both; the regression ALL SAME; gputd: same
  reading line as tdlines --eval with the rule, same layout file, shapecheck ALL SAME, 65 stages refused.
  Cost of the rule for the reader, measured after I had called it free: the same games just after the 16384 cost +8%
  instructions, +27% cycles, +69% L2 misses with two threads on a core, and 1.7 times the CPU on shared cores. The
  boards of one look-ahead have 2 to 6 empty cells, so with E = 3 every tree reads a stage and its twin: twice the
  tables and band sums are live. On a core of my own (both threads, 16 pool games to tile sum 19,500, three
  alternations, same md5): 29.5, 32.2, 31.0 CPU s without twins against 42.8, 38.4, 40.7 with them: 1.32 times.
  Cheaper forms if the rule gains: twins that share the 4-cell tables, or E = 1.
- The GPU reading with band sums (`--eval .. --evalsums`, in the tree since 20:29:07): a board is its six band sums,
  and every game keeps the sums it has read in a table of 4,096 entries of 8 bytes (the weights do not change in a
  reading; the 128 threads of a game share the table, an entry is one word). The same games as
  `tdlines --eval --evalsums` (same line on 200 games). With the GPU alone (20:22 to 20:29), two tiles, from the
  16384 pool, stop at the 32768: 1,000 games 59 s (plain 124 s); 4,000 games 183 s = 46 s per 1,000 games, 83,000
  moves per second. A move two tiles ahead values about 600 boards there (3.3 empty cells), so about 5e7 boards
  per second. The CPU band reader: 11 minutes per 1,000 games on a core.
  Timings taken while another gputd trained on the same GPU were about twice these and are not kept.
- Three tiles on the GPU: not built. By the count about 23,000 boards per move on these boards without the leaf
  and board tables of the CPU: 2,100 moves per second at the measured 5e7 boards per second, against 24,000 for
  the whole CPU reader.
- The deep reading on the GPU, counted again for pool starts (asked 19:10): a move at --ahead 6 --pcut 1e-2 asks
  2,679 leaves of 18 boards and 2,983 scores, 51,000 boards, when no leaf is answered from a table. At the measured
  5e7 boards per second that is 1,000 moves per second against 5,300 for the whole CPU: 0.2 times. Work lists
  without the idle threads of the fixed 128 places per game could give 2 to 3 times that: 0.4 to 0.6. Pool starts
  shorten the games, not the move. A simpler cutoff (a depth by the count of empty cells) makes the kernel simpler,
  not the count of boards smaller. Verdict unchanged: under the CPU, not built.

### fastplay: the look-ahead of the rule player as a library (src/fastplay.rs, in the tree since 20:11:57)

For the big network's player: `TablePlayer::load(table, names, stages, sums, layout)` once, then
`value_ahead(board, tiles, pcut)` = the value of every legal move (left, right, up, down) and `best(..)`. The
numbers are those of rails (`rails --eval HEX`, "N tiles ahead"): the reader of src/fastline.rs and its cut
look-ahead with the caches of rails, all per thread, so one loaded player serves every thread. pcut = 0 is the
exact look-ahead. Check (runs/speed_check_fastplay.sh RAILS PLAYBENCH TABLE LAYOUT BOARDS STAGES SUMS [N]): on 60
boards of $M/pools/f94_3ply_31744.bin and three look-aheads, every value (one decimal) and the chosen move are
those of rails. Cost of one call (src/bin/playbench.rs; the 3,686 boards of that pool, one thread alone, the
nine-stage table with 185 entries per board, every board asked once in file order):

| look-ahead | mean per call | median | 90% under | in moves of the network's 3-ply search (0.115 ms) |
|---|---|---|---|---|
| --ahead 3 --pcut 1e-2 | 0.05 ms | 0.002 | 0.16 | 0.4 |
| --ahead 4 --pcut 1e-2 | 0.17 ms | 0.06 | 0.47 | 1.5 |
| --ahead 6 --pcut 3e-2 | 0.35 ms | 0.25 | 0.88 | 3 |
| --ahead 6 --pcut 1e-2 | 0.95 ms | 0.75 | 2.17 | 8 |
| --ahead 6 --pcut 1e-3 (600 boards) | 3.6 ms | 2.9 | 7.3 | 31 |

### The reader on the grown tables: profile and the index fold (2026-11-18 21:56 to 23:19)

Asked: the tables grew from 5 MB to 130 MB (sixteen stages, two 5-cell shapes in thirteen of them) and the reader
was tuned when a stage's tables fitted the L2. Table td/e16_r6_f.bin with td/layout_e16.txt, `--ahead 6 --pcut 1e-2`.

Profile, one thread alone, per move (perf stat; a first run was lost on a counter name that does not exist):

| part of the game | ms | instructions | per cycle | L1 misses | answered by the L2 | L2 misses | read from memory | page walks |
|---|---|---|---|---|---|---|---|---|
| empty board to the first 8192 | 1.32 | 10.2 million | 2.02 | 375,000 | 351,000 | 27,000 | 2,500 | 233 |
| 8192 boards to the first 16384 | 3.30 | 20.8 million | 1.63 | 906,000 | 764,000 | 150,000 | 13,200 | 479 |
| 16384 boards to the 32768 or the end | 3.21 | 19.9 million | 1.60 | 861,000 | 723,000 | 145,000 | 14,000 | 200 |

The late parts cost 2.5 times the early part per move: half is more work (deeper look-ahead on tight boards, 185
entries per board), half is the tables (L2 misses 27,000 to 150,000 per move: a stage's tables are 9.3 MB). Page
walks are not a cost.

Tried on the late part (16384 pool to the 32768, 4 games, both threads of one core busy, same bytes every time):

| change | CPU s | against the reader before |
|---|---|---|
| index fold i ^ (i >> 7) on every table, built in | 147.6, 143.8, 144.8 against 164.3, 162.8, 161.3 | 1.12 times, 17% fewer L2 misses. Installed 23:19:05 |
| the same on the early part (2 games) | 29.2, 30.3, 30.4 against 29.8, 30.0, 31.0 | 1.01 |
| fold on the 5-cell tables only (experiment binary) | 163.0 against 156.3 for the fold on all | less than the fold on all |
| fold with shift 8 (experiment binary) | 169.7 against 163.6 | slower. Shift 5 slower too |
| band table of 2^17 entries | 159.9, 182.1 against 146.8, 147.0 | slower. Dead again |
| the reads of a band sum asked ahead (prefetch) | 154.4, 135.8 against 146.8, 147.0 | no effect above the noise. Not kept |

The fold: the reader stores the entry of index i at i ^ (i >> 7) in its own copy of every table. The file and
every value are unchanged. The indices that occur are full of small nibbles and crowd a few sets of the L2.
A trap of this measurement: the experiment binary with its switches (a closure, two tests per entry) was itself
5 to 8% slower than the reader, which hid half of the gain (1.048 measured with it) and looked like a loss on the
early part. The clean build is the number that counts.
Checks before the swap, all ALL SAME: stages32 7, lsums 14, big 8, lshapes 15, lhand 41, pcut 12, check30 51,
fastplay 3, shapecheck on the sixteen-stage table.

### The reading in stages for the rule player, measured to the end (2026-11-18 23:20 to 2026-11-19 00:52)

Asked: for equal core-seconds, the error on the 32768 share from an empty board against the plain 500-game reading.
Table: twelve stages, td/ev_g12_r6.bin with td/layout_g12.txt, `--ahead 6 --pcut 1e-2`, rails with the fold of 23:19.
Tools (in runs/ since 12:30 on 2026-11-18): `runs/speed_split_rails.sh RAILS OUTDIR N SEED "STOPS" POOL "RAILS ARGS"`
and `runs/speed_rluckfit.py --chain`. A game stops at each stop; from every board that arrived the next stage plays M
continuations with other seeds. The value of a start game is (arrived) x (mean of its continuations), down the
chain; the error comes from the spread of the 250 start games, so it is right whatever the continuations share.

Run: 250 games from an empty board, stops "e13:1 e14:1 s24576:2 s28672:1 s30720:2 s31744:1 e15:2" (the first 8192,
the first 16384, the tile sums 24576, 28672, 30720, 31744, the 32768; two continuations at three stops).

| stage | games | arrived | share | CPU s |
|---|---|---|---|---|
| empty board to the first 8192 | 250 | 243 | 97.2% | 1,906 |
| to the first 16384 | 243 | 187 | 77.0% | 3,148 |
| to a tile sum of 24576 (2 each) | 374 | 357 | 95.5% | 6,566 |
| to 28672 | 357 | 342 | 95.8% | 3,342 |
| to 30720 (2 each) | 684 | 605 | 88.5% | 2,662 |
| to 31744 | 605 | 508 | 84.0% | 1,319 |
| to the 32768 (2 each) | 1,016 | 611 | 60.1% | 2,112 |

Result: the 32768 from an empty board in 30.55% +- 1.59 for 21,055 CPU s (thread-seconds). A plain game costs
42.1 CPU s with the same binary (16 games with --stopat 15), so the plain 500-game reading costs the same 21,050
CPU s and has an error of 2.12 points (34.4% +- 2.12; the two readings are 1.45 standard errors apart, other
seeds). At equal CPU time the reading in stages has 0.75 of the error: one CPU second is worth 1.7 plain ones.
Where it comes from: the share is lost at two places, the 8192 to the 16384 (77%) and the last stretch from 31744
to the 32768 (60%), and the last stretch is cheap (2 CPU s per continuation against 42 for a game). More
continuations there (4 in place of 2 at the last two stops) would cost about 4,000 CPU s more and cut the largest
term again: not measured.
The luck columns stay at 1.18 (measured in the morning); they can be added to the continuations of a stage.

### The band sum with a vector index, and what the caches can still give (2026-11-19 00:55 to 02:06; src/fastline.rs since 02:05:57)

Asked: the cost of the small tables' look-ahead (six tiles ahead, cut at 1e-2) on the twenty-stage table
(td/e20_r6_f.bin, 169 MB), first inside `luck --tabplay`, then for every reading of rails.

Where the time goes. perf on a live `luck --tabplay` run (20 s, 151,760 samples): 92% in the look-ahead of the small
tables (Shapes::fill 45.8%, Shapes::leaf 35.8%, pcut_rec 6.3%, Shapes::value 4.2%), 5.5% in the network (the luck
column and the scores the layers ask), under 0.3% in the layer lookups. 2,135 calls a game, 93% of them before tile sum
26,880, 4.0 ms each. A cold call on the first 16384 boards costs 6.5 ms and on the 31744 boards 1.37 ms: the board is
emptier after the 16384 and the cut tree is wider.

Counts per move in game order, from the first 16384 to tile sum 26,880 (src/bin/tabbench.rs in the scratch crate, 2 games,
7,313 moves, 3.2 ms a move): 654 nodes expanded, 344 answered by the tree table, 3,325 leaves asked and 1,855 computed,
3,734 nodes cut at their score and 2,309 scores computed, 32,000 board values asked in the leaves and 19,064 computed,
118,947 band probes, 23,165 band sums computed. 23.2 million instructions and 13.7 million cycles a move, 866,000 L1
misses, 108,000 L2 misses, 17,000 fills from memory.

The cache across the moves of a game is already there (the thread's tables are kept): 3.2 ms a move in game order
against 6.3 ms for cold calls on the same boards. More cache does not gain:

| table | entries now | computed per move now | with more entries | time |
|---|---|---|---|---|
| leaves (fastmemo) | 2^12 | 1,855 | 1,748 at 2^14, 1,693 at 2^19 | 2^14: 3.72 and 3.99 ms against 3.66 and 3.72 |
| scores (fastmemo) | 2^12 | 2,309 | 2,102 at 2^14, 1,985 at 2^19 | the same build |
| band sums | 2^16 | 23,165 | 18,845 at 2^17, 15,651 at 2^18, 11,507 at 2^20, 8,354 at 2^23 | 2^17: 3.72 and 3.89; 2^18: 3.91 and 4.01; 2^20: 4.10 and 4.90 |
| board values | 2^12 | 19,064 | 17,686 at 2^14, 16,166 at 2^16 | 2^14: 3.53 and 4.22; 2^16: 4.01 and 4.35 |
| tree table | 2^14 | | 2^11: the same answers within a move | 3.63 and 3.67 |

Each move looks one tile deeper than the move before, so its frontier leaves are new boards: a larger memo finds 9%
more leaves at most. A larger band table saves a third of the band sums and loses it again on the probes, which leave
the L2. With the vector index (below) the sizes were tried again: 2^15 and 2^17 band sums, 2^10 and 2^14 board values
are all within the noise of the present sizes (2.81 to 3.67 ms against 2.99 and 3.04). The sizes stay.

The gain: the index of a band sum. The scalar loop spends two pext and a multiply per placement, all on one port of
the processor, about 400 instructions for the 35 placements of a band. Now the 8 cells of the band are spread to 8
bytes once, and for a group of 16 placements of 4 cells (8 placements of 5 or 6 cells) one byte shuffle (vpermb) puts
the cells in index order and two multiply-adds pack them to indices; the fold and the table starts are added in the
vector. The numbers are then added one by one in the order of the band, so every f32 is the same. Without AVX-512 VBMI
the scalar loop is compiled. At every load the reader compares both on 256 contents of every band of every stage.

| rails, six tiles with 1e-2, twenty-stage table, both threads of two cores busy | before | after | |
|---|---|---|---|
| 16 games from the 16384 pool (CPU s, twice) | 565.7, 558.6 | 414.1, 420.5 | 1.35 times |
| 8 games from an empty board (CPU s, twice) | 547.4, 493.3 | 411.9, 407.2 | 1.2 to 1.33 times |
| the bench in game order, one thread per core (ms per move) | 3.99, 4.05 | 3.03, 3.15 | 1.30 times |

Same md5 of the output in every pair. Prediction was 1.25 from the pool and 1.2 from an empty board. Checks: shapecheck
ALL SAME on 600,000 late boards and 1,000,000 random boards of the twenty-stage table; runs/speed_check_big.sh,
speed_check_stages32.sh, speed_check_lsums.sh, speed_check_lshapes.sh ALL SAME; the sixteen-stage table at six tiles
with the cut and the twelve-stage table at four tiles without it, same md5 as before; a build for a processor without
AVX-512 (target-cpu=x86-64-v3), same md5.

After the change (perf on the bench): leaf 44%, band sums 33%, tree 7.5%, plain values 5%. A band sum is now bound by
its chain of 35 f32 additions (3 cycles each, in order by the rule of the same bytes).

What was tried after it, on the same recorded boards (2,517 moves of one game from the first 16384, asked in game order
by two threads on two cores; `tabbench --replay`, so builds whose values differ do the same work; ms per move):

| change | ms per move | against the installed reader | |
|---|---|---|---|
| all the indices of a band into one buffer, one loop of additions (268 to about 130 instructions per band sum) | 1.82, 1.80, 1.81, 1.81, 1.78, 1.81, 1.79, 1.79 | 1.85, 1.85, 1.82, 1.83, 1.83, 1.84, 1.82, 1.84 | 1.019 times, 8 pairs of 8; kept |
| four running sums per band (NOT the same bytes; a measure of what the order of the additions costs) | 2.66, 2.71, 2.78 | 2.46, 2.50, 2.55 | slower: the chain of additions is not the bound |
| a pass over the leaf that prefetches its board values and band entries | 2.61, 2.65, 2.93 | 2.46, 2.50, 2.55 | slower |
| the same pass asking the memory for the numbers of every band sum that is not in the band table | 4.22, 4.31, 4.31 | 2.46, 2.50, 2.55 | 1.7 times slower |
| band table 2^15 direct | 2.27, 2.31 | 2.10, 2.11 | slower |
| band table 2^14 direct | 2.48, 2.49 | 2.10, 2.11 | slower |
| band table two-way, 2^15 sets (the same 512 KB) | 2.20, 2.20 | 2.10, 2.11 | slower |
| band table two-way, 2^14 sets (256 KB) | 2.44, 2.44 | 2.10, 2.11 | slower |
| band table two-way, 2^13 sets (128 KB) | 2.56, 2.67 | 2.10, 2.11 | slower |
| tree table 2^11 or 2^12 in place of 2^14; board values 2^10, 2^11, 2^13 | within 1% | | flat |

Counts behind it (one thread, per move, the load of the table subtracted): 9.8 million cycles, 15.4 million
instructions, demand fetches 632,000 from the L2, 109,000 from the L3, 10,300 from memory. The processor's own split
(perf stat -M PipelineL1,PipelineL2): retiring 29%, waiting on memory 26%, waiting on execution 16%, wrong-path work
after mispredicted branches 14% (65,000 mispredictions a move), front end 14%. No single part dominates any more.

The numbers of the tables are not spread out: the band sums of one move touch about 12,100 distinct lines of 64 bytes
(0.8 MB; 533 to 700 per 4-cell shape, 3,960 for L5, 5,030 for P5), 15,400 over 10 moves, 31,000 over 400 moves. Which
cell of a shape is kept inside the line changes these counts by 12% at most (L5: 1.51 million line uses with cell 1
inside against 1.72 million now, summed over 435 moves), so no relabelling of the index is worth building. These lines
and the 8,192 lines of the band table do not fit the 16,000 lines of the L2 together, hence the 109,000 fetches from the
L3 per move; but every smaller band table loses more on recomputed sums than it wins.

A front table before the band table (to answer probes from the L1): 2^10 entries would answer 48% of the 118,947
probes of a move, 2^12 entries 59%. Not built: the other half pays two lookups.

Both threads of a core: 3.04, 3.04, 3.13 ms per move per thread against 1.98, 1.95, 2.01 for one thread alone on the
core. Two threads give 1.29 times the moves of one, so rails stays on both threads.

A profile-guided build (the toolchain's llvm-profdata; trained on 1,200 recorded moves): 1.020, 1.018, 1.075, 0.923
times the plain build in four pairs, same checksum. Within the noise; not worth a second way to build.

The one-buffer form is in src/fastline.rs since 02:51:38 (the nine checks again, ALL SAME). The live build on the
twenty-two-stage table (td/e22_r3_f.bin, 197 MB), 8 pool games at six tiles with 1e-2, both threads of two cores:
196.3 CPU s with the reader of 23:19, 154.8 now (1.27 times), same md5; shapecheck ALL SAME on 1,000,000 boards.

### The look-ahead settings on the learned tables, and a schedule by position (2026-11-19 03:00 to 10:30)

Asked: `--ahead 6 --pcut 1e-2` was chosen on the hand-set tables; where is the frontier of strength against CPU on the
learned ones, and can the setting follow the position. All arms are readings in stages (runs/speed_split_rails.sh)
from 200 boards of the 16384 pool (dump_v30_a4_min13.bin, boards with a 16384 as largest tile: tile sum tenth 17,180,
median 20,264, ninetieth 25,140), same seed, stops at tile sums 24576, 28672 (2 continuations), 30720 (2), 31744, then
the 32768 (2). Arms on the same table share their start boards; the paired difference is taken per start board.

Sizing (leaves asked per move just after the 16384, twenty-two-stage table; six tiles with 1e-2 = 2,916): pcut 3e-2:
428, 523, 610, 712, 878 for 4 to 8 tiles; pcut 1e-2: 1,430, 1,905, 2,916, 3,292, 4,554; pcut 3e-3: 4,217, 8,179,
12,792, 20,218, 30,128. Over a whole arm eight tiles with 1e-2 cost 2.54 times the present setting, not 1.56.

Twenty-two-stage table (td/e22_r3_f.bin):

| arm | 32768 from the pool | paired against six tiles 1e-2 | CPU s | cost |
|---|---|---|---|---|
| four tiles, 1e-2 | 37.3% +- 1.6 | -9.6 +- 2.1 | 3,577 | 0.34 |
| six tiles, 3e-2 | 43.3% +- 1.7 | -3.6 +- 2.4 | 2,799 | 0.26 |
| six tiles, 1e-2 | 46.8% +- 1.6 | | 10,626 | 1 |
| eight tiles, 1e-2 | 52.4% +- 1.7 | +5.6 +- 2.2 | 26,967 | 2.54 |

The reading in stages of the present setting is worth 982 plain games for 10,626 CPU s (a plain game from this pool
costs about 27 CPU s: 2.5 times fewer CPU seconds for the same error).

Where the games die (the present setting, deaths per 1,000 moves by eighth of the band between two stops): 24576 to
28672: 0.02 0 0 0 0 0 0.05 0.15; 28672 to 30720: 0.07 0.01 0.01 0.04 0 0.04 0.16 0.54; 30720 to 31744: 0.43 0.03 0.05
0.22 0.17 0.11 0.17 0.36; 31744 to 32768: 0.59 0.21 0.32 0.31 0.58 0.76 0.97 3.98. The last eighth before a carry holds
60% of the deaths of the two wide bands; the last band loses 37% of its games and is not calm anywhere.

The last band alone (595 boards that the present setting brought to tile sum 31744, two games each, same seeds;
grid/band.sh, paired by board): on the thirty-two-stage table (td/e32n_r4_f.bin) six tiles with 1e-2 give 68.5% +- 1.4
(2,260 CPU s) and eight tiles 68.1% (-0.4 +- 1.5, 5,161 CPU s): depth buys nothing in the last band. The twenty-two-
stage table on the same boards: 62.9% (-5.6 +- 1.6).

The schedule (rails `--carries S1,S2,.. [--near F] [--nearlo F] [--nearhi F] --midahead K --midpcut P [--hiahead K
--hipcut P]`; code in src/fastline.rs `sched_init_args`, `sched_pick`; runs/speed_apply_sched.py merged into rails.rs
by the coordinator at 06:38; runs/speed_check_sched.sh 18 of 18): a band is the stretch between two carries. The first
share --nearlo of a band keeps --ahead and --pcut; the middle takes --midahead and --midpcut; the last share --nearhi
takes --hiahead and --hipcut when they are given, else the command line's. Boards outside the bands keep the command
line's. Without --carries no byte changes.

Forty-stage table (td/e40_f.bin), same design:

| arm | 32768 from the pool | paired against six tiles 1e-2 | CPU s | cost |
|---|---|---|---|---|
| six tiles, 1e-2 | 54.6% +- 1.5 | | 12,231 | 1 |
| schedule A: bands 16384, 20480, 24576, 28672, 30720, 31744, 32256; six tiles 3e-2 in the middle (55% of the moves), the present setting in the first eighth, the last quarter and from 32256 on | 53.3% +- 1.7 | -1.3 +- 2.0 | 6,796 | 0.56 |
| schedule D: the same bands; eight tiles 1e-2 in the first eighth, the last quarter and from 32256 on, six tiles 3e-2 in the middle (55% of the moves) | 56.6% +- 1.6 | +2.1 +- 2.1 | 12,196 | 1.00 |
| G: six tiles 1e-2 with --pcuttight 1 (a board with at most one empty cell is never cut by its probability) | 55.9% +- 1.6 | +1.4 +- 2.2 | 21,319 | 1.74 |

Schedule A arrives at 31744 with 77.0% of its boards against 82.0% (stages 94.5, 95.2, 92.6, 92.4 against 97.5, 94.4,
94.3, 94.5) and its last stage came out better by chance (69.2 against 66.5): the cheap middle is not free. Not adopted.

The idea behind G (the coordinator's: a run of unlucky tiles on a packed board has a probability under the cutoff, so
the look-ahead never sees it) is closed: with --pcuttight 1 the deaths in the last eighth before a carry are 7, 20, 13
against 7, 21, 14. Its cost: E = 1 1.45 to 1.6 times (3,938 leaves per move become 8,421 before a carry), E = 2 8 times.

Band by band on the table of record (td/e40r2_avg_f.bin: forty stages with the 6-cell rectangle in the squeeze stages;
grid/bands.sh, grid/side.sh): 160 boards of the pool played plain to 24576, then per band two games per board (one in
the last band), every arm from the same boards with the same seeds, paired by board.

| band | (a) plain six tiles 1e-2 | (b) eight tiles in the last quarter | (c) eight tiles through the band |
|---|---|---|---|
| 24576 to 28672 (154 boards x 2) | 95.8% +- 1.2, 2,463 CPU s, 13 deaths | -0.6 +- 1.3, 3,848 CPU s, 15 deaths | +1.3 +- 1.2, 6,152 CPU s, 9 deaths |
| 28672 to 30720 (295 boards x 2) | 94.6% +- 0.9, 2,365 CPU s, 32 deaths | +0.3 +- 0.8, 4,298 CPU s, 30 deaths | +1.7 +- 1.0, 6,979 CPU s, 22 deaths |
| 30720 to 31744 (558 boards x 1) | 91.9% +- 1.2, 1,577 CPU s, 45 deaths | +0.2 +- 0.6, 1,909 CPU s, 44 deaths | -0.4 +- 1.1, 3,497 CPU s, 47 deaths |

Depth in the last quarter before a carry is worth nothing. Depth through a whole band is worth one to two points in
the two wide bands for 2.5 to 3 times the cost. So the deaths of the last quarter are prepared earlier in the band,
before the board is tight. Closed on 2026-11-19 13:36: the setting stays at six tiles with 1e-2. What remains of the
grid as tools: the schedule options, --pcuttight, --tightahead, --hitight (all off by default, all checked by
runs/speed_check_sched.sh), and the band-alone design as a tool: `runs/speed_band.sh RAILS OUTDIR ARRIVALS M SEED
"STOP" "COMMON ARGS" "NAME=OPTIONS" ..` plays every arm from the same boards with the same seeds and
`runs/speed_bandpair.py M LIST..` pairs them board by board (a tenth of the cost of a full arm for an error of about
1 point). grid/pair.py (full arms paired by start board) and grid/hazard.py (deaths by eighth of a band) stay in the
scratch folder.

### GPU reading of version 31 tables: estimate (asked 10:32 on 2026-11-18; counts, no GPU code)

Verdict: 0.4 to 1.3 times the whole CPU expected, 3 times as the bound with no overhead. Under the bar of 5: not
built.

What a move asks of the CPU reader (a counting build of src/fastline.rs, one game of td/g_big.bin.r1 from an empty
board, `--ahead 6`, per move):

| per move | --pcut 1e-2 (14,362 moves) | --pcut 1e-3 (13,958 moves) |
|---|---|---|
| nodes expanded, answered by the table of the cut look-ahead | 511, 274 | 4,359, 3,959 |
| leaves asked, of which computed (the others from the exact cache) | 2,679, 1,447 | 34,237, 16,082 |
| nodes cut and scored, of which computed | 2,983, 1,810 | 33,831, 18,592 |
| boards valued in the computed leaves, of which answered by the table of boards | 26,109, 11,149 | 323,694, 144,687 |
| band sums asked (leaves + scores) | 93,289 | 1,088,533 |
| band sums read from the tables, weights read | 18,157, 511,689 | 230,548, 6,415,310 |
| leaves asked: 10% of the moves under, median, 90% under, 99% under, largest | 860, 1,855, 5,716, 10,293, 19,976 | 12,498, 32,247, 58,568, 85,018, 138,976 |
| share of the leaves in the heaviest 10% of the moves, the heaviest 1% | 29%, 5% | 21%, 3% |

The CPU reader answers 46% of the leaves, 43% of the boards and 81% of the band sums from its tables. What is left
is 0.5 million weight reads per move at 1e-2 and 6.4 million at 1e-3. The whole CPU (16 threads, 48 CPU s per game)
plays 4,700 moves per second at 1e-2: 2.4e9 weight reads per second after its reuse.

The GPU numbers I have: 3 to 6e9 random reads per second measured in a 5.9 GB table (the network player); 1 to
2e10 allowed for tables that stay in its cache (9.5 MB at the last stage here), not measured.

Two designs.
- Without tables per game (a pure kernel: every leaf asked, every board from the weights). 2,679 leaves of 18
  boards of 185 reads, plus the scores: 9.5 million reads per move at 1e-2, 133 million at 1e-3. At 1 to 2e10 reads
  per second: 1,050 to 2,100 moves per second at 1e-2, 0.22 to 0.45 times the whole CPU; at 1e-3 0.08 to 0.16.
- With the same reuse (per game a table of band sums, a table of boards, the exact cache of leaves and the table
  of the cut look-ahead: 0.6 MB per game, 2.4 GB for 4,000 games in step, so outside the GPU's cache). Per move at
  1e-2: 0.51 million weight reads in the cache and about 0.16 million reads and writes of the tables per game
  outside it: 70 microseconds, 14,000 moves per second, 3.0 times the whole CPU. That is the bound with no cost at
  all for the control: every game is a chain of dependent steps (ask, miss, read 28 weights in order, write), the
  asks hit or miss by game (81% hit), and the moves differ by a factor of 7 between the light and the heavy tenth.
  The network player on the GPU ended at about 2 times the CPU against a model that promised more. Expected: 0.4
  to 1.3 times the whole CPU.
The same chosen move as the CPU: possible (the band sums are f32 additions in a fixed order, the means f64, fused
multiply-add off), and it forces the reads of a band sum to be added one after the other.
Work: 5 to 8 days (the cut look-ahead as a stack machine in a kernel, the tables per game, the check on 200 games).
Why the GPU does not win here: the work is small dependent table reads, and the CPU reader already removes four
fifths of them with tables that fit its caches.

### Larger shapes for the last stage: what occurs on real late boards (cycle 15, 2026-11-18 07:55 to 08:10)

Asked before the layout arrives: how many distinct contents do shapes of 5 and 6 cells have on late boards, how
concentrated are they, and does an index that spends few bits on the large tiles make 6-cell tables small.
Boards: scratchpad/dump_v30_a4_min13.bin, 552,777 boards to move of version 30 at four tiles, every 20th board of
its games, largest tile 8192 (441,977 boards) or 16384 (110,800); 3.3 empty cells on average. Tool:
shapecount2.py and shapecount3.py of the speed scratch directory (numpy). A shape has one table for all its
placements and its mirror images share entries, as in the trainer. "Reads" = boards times placements.

The large tiles are as the coordinator said: each tile from 256 to 4096 is on about half of the boards, once (twice
on 0% to 2.4% of the boards, three times on 0.02% at most).

Every connected shape of 5 cells that fits the board (11), the 6-cell shapes that fit two adjacent rows (7), and
the present 4-cell shapes for comparison. A full table is 0.26 MB (4 cells), 4.2 MB (5 cells), 67.1 MB (6 cells).

| cells | shape | fits two rows | placements | distinct contents | entries for 50%, 90%, 99% of the reads | contents read once | 64-byte lines touched in the full table | distinct on a quarter, a half of the boards |
|---|---|---|---|---|---|---|---|---|
| 4 | `####` | yes | 8 | 8,290 | 294, 1,476, 3,212 | 1,407 | 1,402 (0.1 MB) | 6,354, 7,262 |
| 4 | `###/#..` | yes | 48 | 28,795 | 841, 6,209, 13,571 | 2,567 | 2,947 (0.2 MB) | 24,683, 26,703 |
| 4 | `###/.#.` | yes | 24 | 14,900 | 452, 3,311, 7,090 | 1,291 | 1,981 (0.1 MB) | 12,806, 13,887 |
| 4 | `##/##` | yes | 9 | 5,245 | 111, 1,152, 2,720 | 337 | 604 (0.0 MB) | 4,679, 4,967 |
| 4 | `##./.##` | yes | 24 | 15,997 | 444, 3,484, 7,863 | 1,325 | 2,034 (0.1 MB) | 13,924, 15,055 |
| 5 | `####/#...` | yes | 24 | 119,644 | 3,261, 22,069, 62,171 | 25,580 | 22,698 (1.5 MB) | 85,496, 101,772 |
| 5 | `####/.#..` | yes | 24 | 123,455 | 3,724, 23,867, 64,883 | 26,404 | 23,267 (1.5 MB) | 88,611, 105,331 |
| 5 | `###/##.` | yes | 48 | 205,789 | 4,109, 39,399, 110,046 | 36,935 | 31,921 (2.0 MB) | 154,319, 179,899 |
| 5 | `###/#.#` | yes | 24 | 106,090 | 2,536, 21,561, 57,296 | 19,000 | 15,967 (1.0 MB) | 79,799, 92,794 |
| 5 | `###/#../#..` | no | 16 | 71,548 | 2,051, 14,326, 37,347 | 14,254 | 13,216 (0.8 MB) | 52,796, 61,890 |
| 5 | `###/.#./.#.` | no | 16 | 77,238 | 2,364, 15,361, 40,645 | 15,766 | 14,104 (0.9 MB) | 56,317, 66,487 |
| 5 | `###./..##` | yes | 24 | 137,796 | 3,720, 25,672, 74,154 | 29,839 | 26,062 (1.7 MB) | 97,838, 117,476 |
| 5 | `##./.##/.#.` | no | 32 | 165,384 | 4,825, 33,053, 89,663 | 32,506 | 24,447 (1.6 MB) | 121,178, 143,327 |
| 5 | `##./.##/..#` | no | 16 | 85,486 | 2,495, 17,140, 46,943 | 16,904 | 14,366 (0.9 MB) | 62,756, 74,131 |
| 5 | `##./.#./.##` | no | 16 | 83,923 | 2,552, 16,527, 45,374 | 16,945 | 13,369 (0.9 MB) | 61,163, 72,342 |
| 5 | `.#./###/.#.` | no | 4 | 21,256 | 641, 4,221, 11,463 | 4,257 | 3,642 (0.2 MB) | 15,437, 18,358 |
| 6 | `####/##..` | yes | 24 | 512,650 | 13,234, 122,587, 379,984 | 160,284 | 137,796 (8.8 MB) | 317,420, 409,177 |
| 6 | `####/#.#.` | yes | 24 | 547,140 | 16,840, 139,235, 414,474 | 170,168 | 152,774 (9.8 MB) | 341,320, 438,211 |
| 6 | `####/#..#` | yes | 12 | 252,956 | 7,899, 62,692, 186,623 | 77,889 | 64,607 (4.1 MB) | 158,963, 202,868 |
| 6 | `####/.##.` | yes | 12 | 273,632 | 8,032, 69,136, 207,299 | 85,210 | 71,187 (4.6 MB) | 170,273, 219,141 |
| 6 | `###/###` | yes | 12 | 218,628 | 4,456, 50,506, 153,725 | 63,473 | 54,974 (3.5 MB) | 139,474, 177,246 |
| 6 | `###./#.##` | yes | 24 | 555,331 | 16,516, 141,013, 422,665 | 173,650 | 149,151 (9.5 MB) | 345,180, 443,980 |
| 6 | `###./.###` | yes | 12 | 280,289 | 7,988, 70,086, 213,956 | 89,261 | 78,193 (5.0 MB) | 172,565, 223,305 |

The other 28 shapes of 6 cells (three or four rows): 186,962 to 714,212 distinct contents, 142,740 to 537,324
entries for 99% of the reads.

What the count says.
- 5 cells: 71,000 to 206,000 contents occur of 1,048,576, and 99% of the reads fall on 37,000 to 110,000 entries
  (the plus shape has 4 placements only: 21,000 and 11,000). The full table (4.2 MB per shape) is fine as it is:
  no index trick is needed.
- 6 cells: 187,000 to 714,000 contents occur of 16.8 million (1% to 4%), and 99% of the reads fall on 140,000 to
  540,000 entries. A quarter to a third of the entries were read once: the tables are not saturated by 550,000
  boards. The distinct count grows by 1.23 to 1.3 times per doubling of the boards (5 cells: 1.14 to 1.2 times).
- In the full 6-cell table the entries that occur lie in 3.5 to 11 MB of cache lines per shape (about 4 entries
  per line). Two or three 6-cell shapes therefore fill the 16 MB of L3 on the boards of the game alone.
- The look-ahead reads more contents than the game: the boards one tile and one move after 27,639 positions hold
  as many distinct 6-cell contents as all 552,777 boards of the dump.

| cells | shape | 27,639 boards | the 442,568 boards one tile and one move after them | all 552,777 boards |
|---|---|---|---|---|
| 4 | `####` | 4,641 | 13,270 | 8,290 |
| 4 | `##/##` | 3,907 | 4,913 | 5,245 |
| 4 | `###/#..` | 19,933 | 36,543 | 28,795 |
| 5 | `####/#...` | 54,581 | 182,761 | 119,644 |
| 5 | `###/##.` | 102,018 | 235,651 | 205,789 |
| 5 | `###/#.#` | 52,998 | 117,773 | 106,090 |
| 6 | `###/###` | 71,915 | 228,581 | 218,628 |
| 6 | `####/##..` | 160,019 | 622,020 | 512,650 |
| 6 | `####/.##.` | 85,298 | 336,310 | 273,632 |
| 6 | `###./.###` | 85,879 | 341,248 | 280,289 |
| 6 | `###/##./.#.` | 217,789 | 809,456 | 672,529 |

Does coding the large tiles by rank make the tables small? The index tested: a tile under 2^L keeps its exponent;
a larger tile is replaced by its rank among the distinct large values of the board (1 = the largest), capped at
R. L + R symbols. Three shapes (the others give the same picture, count3.txt):

| shape | encoding | symbols | table if full | distinct contents | entries for 99% of the reads | exact contents per entry | reads that are the main exact content of their entry |
|---|---|---|---|---|---|---|---|
| `####/#...` | exact | 16 | 4.2 MB | 119,644 | | 1 | 100% |
| `###/##.` | exact | 16 | 4.2 MB | 205,789 | | 1 | 100% |
| | below 2^6 exact, rank capped at 3 | 9 | 0.2 MB | 35,640 | 15,004 | 8.19 | 53.1% |
| | below 2^7 exact, rank capped at 3 | 10 | 0.4 MB | 55,703 | 24,486 | 5.15 | 60.7% |
| | below 2^7 exact, rank capped at 4 | 11 | 0.6 MB | 77,574 | 34,835 | 4.71 | 62.6% |
| | below 2^8 exact, rank capped at 4 | 12 | 1.0 MB | 106,386 | 50,298 | 3.21 | 70.0% |
| | below 2^7 exact, rank capped at 8 | 15 | 3.0 MB | 132,979 | 59,391 | 3.44 | 64.2% |
| | below 2^9 exact, rank capped at 5 | 14 | 2.2 MB | 151,574 | 72,946 | 2.14 | 77.3% |
| `####/##..` | exact | 16 | 67.1 MB | 512,650 | | 1 | 100% |
| | below 2^6 exact, rank capped at 3 | 9 | 2.1 MB | 118,006 | 57,234 | 5.23 | 42.4% |
| | below 2^7 exact, rank capped at 3 | 10 | 4.0 MB | 173,039 | 92,513 | 3.53 | 50.0% |
| | below 2^7 exact, rank capped at 4 | 11 | 7.1 MB | 220,480 | 124,995 | 3.16 | 52.9% |
| | below 2^8 exact, rank capped at 4 | 12 | 11.9 MB | 282,350 | 173,292 | 2.36 | 60.8% |
| | below 2^7 exact, rank capped at 8 | 15 | 45.6 MB | 300,437 | 184,314 | 2.66 | 54.4% |
| | below 2^9 exact, rank capped at 5 | 14 | 30.1 MB | 357,305 | 233,826 | 1.81 | 69.0% |
| `####/.##.` | exact | 16 | 67.1 MB | 273,632 | | 1 | 100% |
| `###/###` | exact | 16 | 67.1 MB | 218,628 | | 1 | 100% |
| | below 2^6 exact, rank capped at 3 | 9 | 2.1 MB | 41,697 | 18,727 | 6.65 | 49.0% |
| | below 2^7 exact, rank capped at 3 | 10 | 4.0 MB | 63,574 | 31,723 | 4.32 | 56.6% |
| | below 2^7 exact, rank capped at 4 | 11 | 7.1 MB | 84,622 | 45,512 | 3.89 | 58.7% |
| | below 2^8 exact, rank capped at 4 | 12 | 11.9 MB | 113,039 | 66,495 | 2.78 | 66.4% |
| | below 2^7 exact, rank capped at 8 | 15 | 45.6 MB | 126,915 | 74,702 | 3.04 | 60.6% |
| | below 2^9 exact, rank capped at 5 | 14 | 30.1 MB | 151,494 | 96,386 | 1.99 | 74.1% |
| `###./.###` | exact | 16 | 67.1 MB | 280,289 | | 1 | 100% |

- Without a cap (below 128 exact, 8 ranks, 15 symbols) the count of distinct contents falls by 1.5 to 1.7 times
  only, and an entry already mixes 2.6 to 3.4 exact contents: the rank of a tile depends on the other large tiles
  of the board, so the same cells get several codes and different cells get the same code.
- With a cap of 3 or 4 the 6-cell table is 4 to 12 MB and holds 1.9 to 3.4 times fewer distinct contents, and
  only 50% to 66% of the reads are the main exact content of their entry. Two tiles at the cap (for example 512
  and 256 when three larger tiles exist) get the same symbol, so the table can no longer see if they merge.
- So the large tiles are not what makes the 6-cell tables large. The contents differ by their small tiles. The
  rank coding is a modelling choice (it shares learning between boards), not a memory gain without loss.
- Distance to the largest tile instead of the exponent: no gain (2x3 block: 228,190 distinct against 218,628).

Proposed index.
- 5 cells: the exact content, 5 nibbles, full table of 1,048,576 f32 per shape (the trainer's layout with
  N = 16^5). Nothing else.
- 6 cells, exact: the exact content, 6 nibbles, full table of 16.8 million f32 per shape, for the last stage
  only. The file stays the trainer's. The reader maps it on 2 MiB pages (madvise, per process) and reads it only
  when a band sum is not in its table. Cost to expect: each 6-cell shape adds 2 to 4 reads per band sum that can
  miss the L3. I will measure it on the first table that exists.
- 6 cells, coded: if the networks agent wants the sharing, the index is defined on the recoded board: one pass
  per board gives every cell its symbol (the set of large values is a 16-bit mask, the rank is a popcount), then
  the index is sum of symbol_j * (L + R)^j. The trainer and the reader must use the same L and R; the bit-equality
  check covers it. The band table key then holds the cells and the mask of the large values.
- Shapes that fit two adjacent rows or columns (the 5 shapes of 5 cells and 7 shapes of 6 cells marked yes) go
  through the present band reader. A shape over three rows needs sums over three rows (12 cells in the key) with
  fewer repeats; say so before choosing one and I count its hit rate first.

### The reader for shapes of 5 and 6 cells, and what such a shape costs (cycle 15, 2026-11-18 08:20 to 08:40)

src/fastline.rs `Shapes` now reads shapes of 4, 5 and 6 cells and one list of shapes per stage. Nothing changes
in rails.rs: `--lshapes "lines,squares,L,T,S;lines,squares,L,T,S;lines,squares,L,T,S;lines,squares,L,T,S,R6"
--lstages 11,12,13 --llayout FILE` gives the last stage one more shape (one list without ';' is every stage, as
before). The layout file lists a shape as before, with 4, 5 or 6 cells per placement line; the index is the sum of
e(c_j) << 4j; the file holds, stage after stage, one table of 16^cells f32 per shape of the stage's list. This is my
proposal for the file. If the trainer writes another order the reader follows it.
A placement must lie in two adjacent rows or columns (the band reader). The index of a placement is one pext of
its nibbles in rising order, then for 4 cells one pext of four copies, for 5 and 6 cells three pexts of two cells
each from the value and a shifted copy. A board of a leaf that is at the next stage is read with the bands of
that stage's own list.

Checks. src/bin/shapecheck.rs now also holds the definition written from the layout alone (per band, the
placements in the order of the shapes, the index read cell by cell) and takes `FILE = random` and `--dump BOARDS`.
On 432,000 boards (games, random boards, late boards of the dump and the boards after their moves): 0 differ
between the tables, the band table and the definition, and 0 of 44,600 leaves differ, for: the five shapes on a
real table (also equal to the trainer's band sums), five shapes plus P5 and R6 in the last stage only, eight
shapes of 4, 5 and 6 cells in one stage, and four stages with four different lists. For shapes of 5 and 6 cells
the trainer has no reader yet: the bit equality with the trainer comes with its layout.
Regression on the present tables: see the swap line below.

What a larger shape costs, before any learned table exists (src/bin/shapebench.rs). The look-ahead looks at every
new tile and every move, so the boards it values and the entries it reads do not depend on the values: the tables
are filled with random numbers. 100 late boards of the dump, 20 moves played from each (the best move of the
look-ahead, a random new tile), three tiles ahead with the 4 at the first two, the exact caches of rails, one
thread alone on its core. Larger shapes in the last stage only. P5 = `###/##.` (48 placements), L5 = `####/#...`
(24), R6 = `###/###` (12), A6 = `####/##..` (24), Z6 = `###./.###` (12), B6 = `####/.##.` (12).

| last stage | tables | reads per board | ms per move | against five shapes |
|---|---|---|---|---|
| five shapes | 5 MB | 113 | 0.255 to 0.272 | 1 |
| + P5 | 9 MB | 161 | 0.385 | 1.45 |
| + P5, L5 | 13 MB | 185 | 0.473 | 1.8 |
| + R6 | 72 MB | 125 | 0.480 to 0.484 (0.488 to 0.532 on 2 MiB pages) | 1.8 |
| + R6, A6 | 139 MB | 149 | 0.775 (on 2 MiB pages) | 2.9 |
| + R6, A6, Z6 | 206 MB | 161 | 0.746 to 0.828 (0.899 to 0.972 on 2 MiB pages) | 3.0 |
| + R6, A6, Z6, B6 | 273 MB | 173 | 1.070 (on 2 MiB pages; not measured on 4 KiB pages) | 4.1 on 2 MiB pages |

- A 5-cell shape costs 0.1 ms per move at three tiles (45% of the five shapes), a 6-cell shape 0.2 to 0.25 ms (as
  much as the five shapes together), with only 12 or 24 placements. The cost is the reads that leave the L3, not
  the count of reads.
- 2 MiB pages for the 6-cell tables: 4 to 40 times fewer TLB misses and 10 to 20% MORE time (two pairs of runs:
  0.899 and 0.972 against 0.746 and 0.828 ms with three 6-cell shapes; 0.488 and 0.532 against 0.484 and 0.480 with
  one). Dead for the second time on this machine. The reader keeps 4 KiB pages; G2048_HUGE=1 asks for 2 MiB pages.
- Not built, to do if 6-cell shapes are chosen: the reads of the large tables asked ahead for all the boards of a
  leaf (the misses of a leaf then overlap instead of following each other), and the entries that occur packed in a
  smaller table. Prediction for the first: up to 2 times on the 6-cell part.

### The five-shape leaf, counted (cycle 11, 2026-11-18 05:38 to 05:55)

Five shapes with four stages (my table), 2 games at 3 tiles and 1 game at 4 tiles, two threads of one core.

Where the time goes at 3 tiles: 50% in the leaf itself, 40% in the miss path (a band sum rebuilt from its 17 to
21 table entries), 6% in the levels above. Per leaf: 18.0 moved boards, 91 band asks, 9.7 misses. A miss costs
about 238 cycles (19 reads that miss the L1, the index of each placement; 60 of the 113 placements have their
cells out of order inside the band and take four shifts, the 53 others one pext). Counters: 1.38e9 L1 misses in 2
games, 7% of them go past the L2 (the five tables of a stage are 1.28 MB), time = about 55% instructions, 30% L1
misses, 15% L3.

(a) Hit rate of the band table (2^16 sums per thread):

| | asks per leaf | not in the table at 3 tiles | at 4 tiles | at 5 tiles |
|---|---|---|---|---|
| bands of the moved afterstate along the lines (4 directions x 3) | 12.0 | 8.8% | 9.5% | 11.1% |
| bands along the moved line, asked again per board | 25.4 | 9.6% | 10.1% | 10.9% |
| bands across the moved line, asked again per board | 54.0 | 11.6% | 11.4% | 12.1% |

    So about 90% of the asks are answered at every depth: a band is seen again far more often than a board is new,
    but the tenth that is new costs as much as the rest (40% of the time for 10% of the asks).
(b) Bands unchanged since the parent: only the 12 asks for the moved afterstate (13% of the asks) are for bands
    that no new tile and no move of this leaf touched, and they are answered 91% of the time already. The other
    79 are bands that the new tile or the move changed. What does repeat between leaves is the whole board: 61.3%
    of the moved boards at 3 tiles, 62.6% at 4 tiles and 63.9% at 5 tiles were valued among the last 4,096 (63.7%,
    67.9% and 70.4% among the last 65,536): two new tiles in different lines commute with the moves along those lines.
    Built from that count: a table of 4,096 board values per thread in front of the band asks (src/fastline.rs,
    `Shapes::leaf`). Same bytes. 4 games at 3 tiles: 8.885e10 to 7.784e10 instructions (12% fewer), 11.39 to
    10.85 CPU s; 1 game at 4 tiles: 22.94 to 21.33 s. Predicted 1.6 to 2 times: wrong, it is 1.05 to 1.07. The
    boards that repeat are those whose bands were all in the band table, so the table of boards saves cheap asks,
    not misses.
    The same table in the leaf of version 31 (lines and squares): 7% fewer instructions and 2% more time at 3
    tiles, 10 to 15% more time at 4 tiles (two runs each, alternating). One hit-or-miss branch per board that the
    processor cannot predict costs more than the 9 reads it saves 6 times in 10. Not installed for version 31.
(c) Fewer distinct asks by another cut. The two boxes of a band (2 rows x 3 columns at columns 0-2 and 1-3; 3 rows
    x 2 columns at rows 0-2 and 1-3) hold its 16 L, T and S placements, 8 each, on 6 cells. With the value defined
    box by box (12 boxes, the squares and the lines read directly as in version 31) a moved board asks 7.3 boxes
    and 9.5 direct reads in place of 4.4 bands; a box is new less often and costs 8 reads when it is, but each ask
    is one more L1 miss, so by the counts above it is no cheaper. Cutting only the miss (band sum = left box +
    right box + the rest, each kept) would save about a fifth of the miss path. Both change the order of the sum,
    which the networks agent's readings use since 05:10: not built.
What is left, by size: the index of a placement on a miss (two pexts in place of four shifts for most of the 60:
about 6% of the time); the 12 asks for the moved afterstate when no board of that direction needs them.
The five shapes stay at about 3 times version 31 with this definition of the value.

### GPU trainer: estimate (asked 05:38 on 2026-11-18; no code)

What the CPU trainer does per move of a 1-ply learning game: about 6 board values (17 entries each through two
index tables) and one update of 17 entries in three arrays, about 250 memory operations. 200,000 games of 1,500
moves in 20 to 60 core seconds is 5 to 15 million moves per core second; the whole machine (16 threads, worth
about 10 cores) does 50 to 150 million moves per second.
What the GPU did for the big network: 4.4 million chance nodes per second in the whole player, each 600 to 1,300
table reads, so 3 to 6e9 random reads per second in a 5.9 GB table. The trainer's tables are 0.5 to 1.3 MB per
stage and stay in the GPU's cache; allow 3 to 4 times that rate, 1 to 2e10 reads per second.
- 1-ply learning: 250 operations per move gives 40 to 80 million moves per second. The same as the CPU machine.
- Learning games two tiles ahead (--tiles 2): about 1,300 boards per move. With lines and squares 22,000 reads per
  move: 0.5 to 0.9 million moves per second against 0.3 million on the CPU machine (32 microseconds per move per
  thread), 1.5 to 3 times. With five shapes 150,000 reads per move without the band and board tables (they do not
  fit a GPU kernel: a hash table per game): 70,000 to 130,000 moves per second against about 100,000 on the CPU
  with the band reader. No gain.
Why so little: the work is small random table reads, which is what the GPU did no better than 2 times the CPU for
the rule player either, and the CPU side keeps the reuse (tables of band sums and of boards, shared reads) that a
kernel cannot. Costs on top: the trainer shares its tables between threads without locks, and with tens of
thousands of games in step on a GPU many updates of one move hit the same entries, so the learning itself changes
(the step sizes by temporal coherence would have to be tuned again and the result compared in strength, not in
bits); and the trainer changes every hour (shapes, stages, objectives).
Not worth a day now. It becomes worth it if learning games two or three tiles ahead on lines and squares become
the standard way to train and the layout stops moving: then 1.5 to 3 times on that mode.

### Where the time of version 31 goes, and what does not help (cycle 9, 2026-11-18 04:20 to 04:50)

Counters on 12 games at 3 tiles, four stages, two threads of one core (processor events of Zen 4):

| | version 31 | version 30 |
|---|---|---|
| instructions | 6.23e10 | 3.89e10 |
| cycles | 3.69e10 | 1.98e10 |
| L1 data misses | 2.86e9 | 1.21e9 |
| of them answered by the L2 | 2.96e9 (all) | 1.26e9 (all) |
| L2 misses | 1.7e7 (0.6%) | 0.4e7 |
| misses of the first-level data TLB | 1.91e9 | 0.63e9 |
| page walks | 2.6e5 | 0.9e5 |

So the tables already live in the L2 (512 KB of lines and squares of the stage in use, 512 KB of move tables, the
exact cache). Nothing goes to the L3. From version 30 to version 31: 1.65e9 more L1 misses cost about 0.9e10
cycles after the instructions are taken out, 5.5 cycles per miss. Version 31 = 58% instructions, 42% L1 misses
answered by the L2. A leaf touches about 150 cache lines and the L1 holds 512: the misses are misses of size,
not of placement.

Measured and closed (same bytes in every case):
- 2 MiB pages for the line tables, the move tables and the exact cache (one block each, madvise): the misses of
  the first-level TLB fall from 1.80e9 to 0.09e9 (20 times), the time does not move (3.84e10 cycles on plain pages
  against 3.94e10 on 2 MiB pages, same code). Predicted 1.3 times: wrong. A TLB miss that the second level answers
  is hidden behind the L1 miss of the same read. L2 misses rise from 3.2e7 to 7.6e7 on 2 MiB pages (the sets of the
  L2 are no longer mixed by scattered frames, as with the big network).
- A copy of the two move tables next to the line tables: 19% more L1 misses (3.34e9 against 2.82e9). rails reads
  the same move tables in the level above the leaf, so the copy doubled their place in the L1.
- A first pass over the leaf that only prefetches the entries of the second pass: 1.097e11 instructions against
  6.13e10 and 5.82e10 cycles against 3.49e10. Asked earlier, a miss still costs its 5 cycles: the two threads of a
  core share the path from the L2 to the L1, and that path is the limit, not the order of the reads.
- Smaller index range (a stage with largest tile 2^12 needs 13 symbols: 28,561 entries per table) or the fold of
  the big network: not built, by the counters. The tables fit the L2 already and the L1 misses are misses of size;
  a table of 111 KB misses the L1 as a table of 256 KB does. An index in base 13 costs three multiplications per
  read or one more table read.
- 16-bit entries: not built. The line table holds values up to 917,504 (the points earned on the board are folded
  in; 49,137 without them), the squares up to 31,427. It needs the trainer to round and the reader to take the
  points earned apart. What it could give is known from the f32 run: f32 entries (16 per cache line in place of 8)
  cut the L1 misses by 19% and the time by nothing after the cost of widening; 16-bit integers need no widening,
  so about 10% is the most to expect.
What remains for version 31 at equal features: the level above the leaf (8.5% of the time) and the exact cache
at depth (next entry). The factor of two against version 30 is the 17 reads against 8.

Exact cache at depth. 2 games of version 30 at 5 tiles, same bytes: 2^12 slots per level 3.512e11 instructions and
42.1 CPU s; 2^14: 3.234e11 and 39.1 s (1.08 times); 2^16: 3.092e11 and 39.2 s. At 3 tiles 2^14 costs 5% more time,
at 4 tiles it gains 1%. A cache that switches a thread to 2^14 when a search 5 tiles deep is seen (two builds,
src/fastmemo.rs in the scratch crate): 3.335e11 instructions and 41.0 s at 5 tiles (1.02 times), and 2.5% more
instructions and 4% more time at 3 tiles, so it is not installed. The variable size costs about 10 instructions per
cache call; why is not found yet. Open: the size as a choice of the caller at the start (rails knows its depth),
and the gain on 16 threads (16 x 1.8 MB of cache against 16 MB of L3).

### Design for more shapes (--shapes lines,squares,L,T,S: 113 reads per board, 1.28 MB of f32 per stage)

Asked by the coordinator at 04:12, before the reader of rails is written. Counted, not built.

1. What a move changes. A board after a new tile and a move is the moved afterstate with one line replaced (a row
   for left and right, a column for up and down). From eval/tdlines_layout.txt: every placement of squares, L, T
   and S lies in two rows next to each other or in two columns next to each other. Per pair of rows: 3 squares,
   8 L, 4 T, 4 S = 19 placements; per pair of columns: 8 L, 4 T, 4 S = 16. So the value of a board is 8 lines plus
   6 band sums (3 pairs of rows, 3 pairs of columns), and a band sum depends on 8 cells (32 bits).
2. A replaced row touches 1 or 2 pairs of rows (1.4 on average) and all 3 pairs of columns: 1.4 x 19 + 3 x 16 + 5
   lines = about 80 reads per moved board against 113, if the other band sums are taken from the moved afterstate.
3. Band sums repeat. Counted in the leaf level of version 30 (8 games at 3 tiles, 249 million moved boards; 2
   games at 4 tiles, 701 million), with a table of 2^14 band sums per thread keyed by the 8 cells and the pair:
   the table answers 81.7% of the changed row or column pairs along the moved line and 82.0% of the crossing pairs
   at 3 tiles, 78.9% and 80.4% at 4 tiles. So a moved board costs about 4.4 probes of that table, 0.8 band sums to
   compute (16 or 19 reads each) and 5 line reads: about 23 memory reads against 113, 2.5 times the 9.5 of lines
   and squares today. Expected cost of the five shapes with this leaf: about 2 to 3 times version 31 with
   squares; without it 8 to 12 times.
4. What the reader must do for this to be exact: add the value band by band in a fixed order (the 8 lines, then
   each pair of rows with its placements in the order of the layout, then each pair of columns), so that a band
   sum is a number of its own that can be kept. A sum over the 113 placements in the order of the file cannot be
   split this way in floating point. The trainer's own value (and its --eval) should add in the same order if the
   two are to agree to the bit. With that, the number of shapes is a parameter: a shape is a list of placements,
   each one assigned to its pair of rows or columns.
5. Entry size. rails widens the f32 of the file to f64: five shapes would be 2.6 MB per stage, more than the L2 of
   a core (1 MB, shared by its two threads). Keep the tables as f32 in the reader (widening at the read is exact;
   measured on lines and squares: 19% fewer L1 misses, 3% more time, so it pays only once the tables no longer
   fit). 16-bit entries (640 KB per stage) need the trainer to round its tables; then every sum is exact in any
   order and point 4 is no longer needed.
6. Exact with any order of the sum (added 04:50): the table of band sums can keep, per band, the 16 or 19 values of
   its placements in place of their sum. On a hit the values are copied to their places in the list of the 113 and
   the 113 are added in the order of the file: the same f32 as the plain reader, bit for bit, with no change to the
   reader or to the trainer's value. Price: 113 adds per board in place of 6 (a chain of about 340 cycles of
   latency, which the processor overlaps over 3 boards), so about 3 times faster than the plain read of 113 entries
   (1,600 instructions) and about 2 times slower than point 4. Point 4 stays the fast form.
7. Ready to build, in src/fastline.rs (rails) and src/fasttd.rs (the trainer's --eval): a shape = its table and
   its placements; at load every placement is assigned to its pair of rows or of columns with the four cell
   offsets inside the 8 cells of the pair. The index of a placement inside a band is four nibbles of the 32-bit
   band (the cell order of L, T and S is not the raster order, so no single pext: four shifts on a miss only).
   Band table per thread: 2^14 entries of key (32 bits of cells, the pair, row or column, the stage) and value;
   256 KB as sums, about 1.3 MB with the placement values. The leaf: per direction the 6 band sums and 8 line
   values of the moved afterstate; per new tile and move 1 or 2 bands along the moved line and 3 across it are
   asked again. To build when the screening of the shapes says they pay.
8. Not counted yet: the hit rate with a table of 2^16, and the level above the leaf (it scores no boards itself).

## The mathematics of the look-ahead (workload 1)

Question of the coordinator (21:21): can the distinct boards of a level be enumerated directly, per row and column, so
that the work follows the distinct boards and not the paths?

Counts per move with 3 tiles ahead (6 games, 24,699 moves, `--v 13 --ahead 3`), after the cache:

| object | per move | what it costs | share of 1.193e6 instructions |
|---|---|---|---|
| distinct boards after a move, one tile from the end (leaves) | 237 | `spawned`: 299 instructions each | 6% |
| boards after a new tile under these leaves | 2,564 (10.8 per leaf) | four moves (`mv4`) about 99, `kept` 70, the loop and 2.45 cache lookups about 45 | 46% |
| scores computed (`score4_0`) | 1,472 (1,269 are distinct, the rest lost their cache slot) | 242 each | 30% |
| inner boards (2 tiles from the end) | 33, with 363 boards after a new tile and 895 child lookups | | 8% |
| the rest (game loop, frames, weights of the sums) | | | 10% |

Each cost was measured by running that component twice (`std::hint::black_box`) and counting the added instructions.

Answer. The cache already makes the work follow the distinct boards: every board after a move is valued once, every
score is computed once (14% twice, by slot conflicts). What still follows the paths is one cache lookup per (new tile,
reply), 12 instructions each, 8% of the total. The floor of this formulation is the number of distinct boards after a
new tile (2,564 per move): each one needs its own `kept` mask, because `kept` reads the whole board and its four
moves. Only 8 to 11% of these boards repeat inside a move (measured: a cache on them gave 7.9% hits), because two new
tiles reach the same board by two orders only when neither merges.

What a row and column enumeration can still share is the move itself. A new tile on cell (r, c) changes row r for left
and right and column c for up and down. For a packed row every open cell gives the same slid row, so the board after
left is the same for all of them: 49% of the (board, direction) pairs of a leaf repeat the result of another cell of
the same line (measured with a per-line cache). The moves could be computed once per (line, tile, direction) and not
once per cell: about half of `mv4`, 10% of the total. `kept` and the maximum stay per board.

So the next factor on the rule player is in the constants of `score4_0` (242 instructions, with about fifteen tests of
weights and flags that never change during a run) and of `kept` and `mv4`. Reducing them means a second form of the
technique code (tables or vector lanes). That is the trade to discuss: see item 3 of the queue.

## Fewer games per test (cycle 6, 2026-11-18)

Run design: the whole player from $M/pools/leaf_f94_16384.bin, 1,024 games, seed 31, `--luck2 weights/x19x.bin
--plyempty 0:4,1:4 --gpuflight 256`, with the boards written down (a scratch build of luck whose --trace also writes
the afterstates and the last board). 248 s on 2 cores and the GPU. Plain count 76.17% +- 1.33. With the two luck
columns of luck: 76.57% +- 0.82, variance ratio 2.65 (runs/luckfit.py --both).

Tools (scratch crate, not in the tree yet): `luckcol TRACE WEIGHTS ARCH MODE OUT` computes any luck column after the
games on the GPU (w of the board that came minus the mean of w over the boards that could have come, same function).
Checked: mode v1 with x19x gives the --luck2 column of the recording exactly (largest difference 0 on 1,024 games).

Where the variance is. 244 games are lost; 183 of them end with a tile sum of 31744 or more (88 in band 31, 95 in
band 32), 22 before 28672. The luck columns explain nothing before band 28 (ratio 0.99 with the bands under 28
alone) and 2.30 with the bands from 30 alone. A fitted win model (logistic per band on the values of f94 and x19x,
fitted on the other folds of the games, dead board = 0, board with a winning move = 1) shows why the ratio stops
there: the variance of its luck is 0.99 of the variance of the outcome and the variance of its error on the moves
is 0.95. The two networks do not see the death coming in the last stage, so the fall comes at the last tile.

Candidates for the second column, variance ratio on the 1,024 games (cross-fitted ridge as luckfit):

| regressors | ratio | cost |
| --- | --- | --- |
| L + R (now) | 2.65 | |
| L + x19x one tile deeper (v2) | 2.81 | 22 s of GPU for 1,024 games (8% of the run) |
| L + R + v2 | 2.90 | |
| x19x two tiles deeper (v3), first 256 games | 2.24 alone against 2.20 for v2 | 117 s of GPU for 256 games |
| L + v2 + x19x on the reply of the player's own 2-ply choice (pv2) | 2.79 | |
| L + R + fitted win model of f94 and x19x values | 2.79 | |
| L + v2 with bands of 128 of the tile sum from 30720 | 3.26 | as v2 |
| L + v1 + v2 + f94 2-ply, bands of 256 from 30720 | 3.36 | 3 columns |

So a deeper read of the win network is worth 2.65 to 2.9, finer bands in the last stage 3.3. Dead: the 3-ply read
(no gain over 2-ply at 5 times the nodes), the reply of the player's own choice, the fitted win model on network
values. The target of 5 is not reached with any function of the two networks.

The game in two stages (runs/speed_split.sh, runs/speed_splitfit.py, new files, in runs/ since 02:10 on 2026-11-18).
Three quarters of the losses come in the last 480 moves of 7,300. So stage A plays N games to the first board with a
tile sum of 31744 (luck --dump, already there), and stage B plays M games from every arrival board with other seeds.
The estimate of a game of stage A is (arrived) x (mean of its M continuations, each luck-adjusted), then adjusted by
the lucks of stage A. Its mean is the win rate of the whole game. The fits are crossed by games of stage A, so every
correction has mean zero. No change to luck or to the player.

Predicted at 01:40 from the recording (variance of the arrival 0.0234 after luck, of the last stage 0.0496, 477 moves
per continuation): M = 6, error bar 0.58 for 784 games, one game worth 4.5 to 5.5 plain games at equal cost.
Measured (784 games, seed 41, 729 arrive, 4,374 continuations, 82.49% of them win, same options as the recording):

| design | 32768 | moves played | wall | worth in plain whole games, at equal moves |
| --- | --- | --- | --- | --- |
| one stage, 1,024 games, L + R (the recording) | 76.57% +- 0.82 | 7.48 million | 248 s | 2.65 (2.91 with the bands not merged) |
| two stages, 784 games, M = 6, L + R | 76.65% +- 0.57 | 7.43 million | 282 s | 5.36 |
| the same + x19x one tile deeper in bands of 128 on stage B | 76.55% +- 0.54 | the same | 290 s | 5.99 |

So the same error bar needs half the moves (2.0 times; 1.8 to 2.0 times in wall time, the player starts twice). The
two estimates agree (76.65 +- 0.57 against 76.57 +- 0.82, other seeds). The extra column comes from luckcol on the
trace of stage B (8 s on the GPU for the 4,374 continuations; its v1 mode gives the recorded --luck2 column exactly,
largest difference 0). It needs a trace with the afterstates: two lines of luck.rs, to be delivered as a script
(`--tracex`), and luckcol in the tree. Not done yet: paired comparison of two players in this design (the fit prints
one rate), the choice of M by the fit itself, a second split point (the count says no gain: the first stage holds
most of the cost).

Use: `runs/speed_split.sh N SEED PREFIX 31744 6 $M/pools/leaf_f94_16384.bin [luck arguments]`. It prints the rate, the
error bar and the worth of a game. `runs/speed_splitfit.py PREFIX 6 [--bcol FILE]` fits again.

## Queue of ideas, ranked by expected factor per effort

1. Pruned search (--cprob) with the games in flight: done on 2026-11-18, "Ready to merge" item 12.
2. luck --gpuflight, the CPU side. Measured on the plain late test: the GPU is busy 40% of the time, the cores are the
   limit. Next: the tree walk on the GPU (send the afterstates of the board, the kernel enumerates the two chance
   layers with its own table of distinct nodes, as gpu_eval does at 100,000 moves per second), so the CPU does 2
   microseconds per move in place of 20. Expected 1.5 to 2 times on the plain test, less on the full player (its
   frames, tables and second luck column stay on the CPU). Effort: half a day.
2a. The exact tables of the player are read with one pread per lookup (src/blku.rs, src/blkt.rs, src/tb.rs): about 14
   microseconds of system time per move in the CPU player (33.6 s in a 247 s run). A memory map of the same files gives
   the same bytes without the system calls. Expected 1.03 times on the CPU player, 1.1 on --gpuflight. Effort: 2 hours,
   as a script.
2b. --gpuflight is now bound by the GPU on the plain test (9.5 million chance nodes per second, 160,000 moves per
   second). Fewer nodes per move: the distinct nodes are counted per game, not per request; a table of distinct
   leaves kept on the GPU between requests. Expected 1.2 to 1.5 times on the plain test. Odds 50%.
2c. Rule player on the GPU for 5 and 6 tiles ahead: the last level (88% of the work) as a kernel for the baseline flags,
   checked against the CPU on random boards at every start and switched off when a value differs (so a change of a
   technique can only make it slower, never wrong). Bound from the lookup rate of the GPU: about 2 times the whole CPU
   at 5 tiles. AVX-512 is not an alternative here: the work is table reads and Zen 4 gathers cost as much as scalar
   loads (not measured). Effort: 1 to 2 days and upkeep at every change of the baseline score. To decide.
3. rails: 8 boards per AVX-512 vector for `kept` and `score4_0` (the first step, the specialised copies, is done:
   "Ready to merge", item 3, 1.13 times). Expected 1.5 to 2 times. It constrains how the techniques are written.
4. rails: two boards per cache slot. Measured: 3.4% fewer instructions with 3 tiles ahead, 2.3% with 4 --no4 2, 0.9%
   more with 2 tiles ahead, for twice the memory (scratchpad/speed/fastmemo_2way.rs). Not merged: CPU time not
   measured yet.
5. rails: moves once per (line, tile, direction) inside a leaf (see the mathematics above). Expected 1.1 times.
6. rails: `Tables::spawned` without its 8 transposes (299 instructions per leaf, 6% of the total). Expected 1.03 times.
7. Planner: elastic core counts, archive of old jobs.

## GPU for the network search (workload 2): design before building

Written on 2026-11-17 21:50 from the code. The two measurements (gpu_eval on f94, the batch bench) are at the end of
this section. Nothing of the server is built yet except the bench (src/bin/gpubatch_bench.rs).

What exists.
- `luck` plays a move with `Search::choose_v(b, 3)`: the four moves, under each one every new tile (chance node of
  depth 2), under each new tile every reply (state node), under each reply a chance node of depth 1 whose value is
  `flast`: every new tile, every reply, a network read. The luck of the new tile that comes is the state value of the
  board that came minus the value of the chosen move, both already in the tables of that search.
- `src/gpuleaf.rs` (2026-11-10) computes `flast` on the GPU for a list of boards (kind 1), in double, in the cell and
  tile order of the CPU, with the child boards deduplicated on the GPU. Checked then: same game results bit for bit.
  It was asked once per move and per thread, so at 3-ply the round trip cost more than it saved.
  It passes G2048_SUMSPLIT and G2048_TIGHT to the kernel and not G2048_TMAP: with f94 it reads the wrong tables.
- `gpu_eval` plays whole games in the trainer's kernel: 39,400 moves per second at 3-ply on bt_b. Its sums are in
  float, so its values differ from the CPU's in the last bits, and it has no luck columns.

Design A, the move server (what the order asks for).
- One request holds: the boards of G games in flight on one CPU thread (G about 500), as the list of the distinct
  chance nodes of depth 1 under all of them (about 100 to 200 per board before the count of distinct ones; the bench
  prints both numbers). The request is one array of u64, the reply one array of f32 in the same order.
- Batching: each CPU thread advances its G games in lockstep: collect the nodes of every game (four moves, new tiles,
  replies: `Tables::spawned` and `mv4`, about 5 microseconds per board), one request, then for every game the two
  upper layers (maxima and weighted sums) from the replies. The server joins the requests of all threads into one
  launch (as gpuleaf does today). With 8 threads times 500 games a launch carries about 4,000 boards and 400,000 nodes.
- Same numbers: the upper layers are computed on the CPU with the code of `fbest` and `fchance` (f32 reward plus
  value, strict greater-than in the order left, right, up, down, f64 sum of 0.9 and 0.1 times the best, divided by
  the empty cells, cast to f32). The last layer is the kernel of gpuleaf, already checked bit for bit. So every score
  of a move is the same f32 as `Search::scores(b, 3)`, the chosen move is the same, and the two luck terms (the value
  of the chosen move, the state value of the board that came) are read from the same numbers. The bench compares
  them with `--check K`.
- What changes for the owner of luck.rs: the game loop becomes a loop over steps of many games (state per game:
  board, random generator, luck sums), and the options that ask the search in other ways (frames, squeeze tables,
  combos, rollouts) stay on the CPU path for the boards where they apply. The server needs TMAP in its kernel options.
- Games in flight cost memory only for their state (a few hundred bytes each).

Design B, whole games on the GPU for the plain test (`luck NET 8x6 N SEED 3 --pool F`, the networks agent's n31).
- A kernel that plays the game as luck does (same random generator, double sums in the CPU's order) and writes the
  line of luck per game (66 sums per game). The CPU does nothing; the CPU cores stay free for other tests.
- Only for the network alone. Every other option of luck stays on the CPU.
- It is the same work as A on the GPU side plus the game loop in the kernel, and it needs no change in luck.rs.

Choice: A first, because the full player (frames, tables, two-network search) is the headline test and only A serves
it. B is a second client of the same kernels if the plain test stays the bottleneck.

Measured on 2026-11-17 21:45 to 21:48 (f94, the 3,686 boards of pools/f94_3ply_31744.bin):
- gpu_eval, whole games in the kernel, brute force 3-ply: 1.7 M moves in 17 s = 100,000 moves per second, 22 s wall
  with the compile and the load, on 1 CPU core. The same 3,686 games take 47 s on 4 cores with luck. Plain win count
  73.49% +- 0.73.
- gpubatch_bench (design A in small: 3,686 games in flight, 30 steps, gpuleaf kind 1 for the last layer): 109,118
  moves in 0.88 s = 123,560 moves per second. 83 chance nodes of depth 1 per move, 34 distinct. The GPU took 0.42 s
  (8.9 M nodes per second, 260,000 moves per second if the CPU side cost nothing), the collect 0.45 s on 8 threads
  (its table of distinct nodes is filled by one thread), the combine 0.02 s.
- The CPU search on the same boards and steps: 41,535 moves per second on 8 threads (network loaded in full; how many
  of its pages were large in that run was not read).
- The check failed as expected: 300 of 300 boards differ from `Search::scores(b, 3)`, because gpuleaf does not pass
  G2048_TMAP and reads other tables for f94. The speed is that of the right kernel (same reads, other table numbers);
  the equality is not shown until the kernel takes TMAP.

Expected factor of design A on the plain 3-ply test: 123,560 against 41,535 moves per second measured (2.97 times the
whole CPU), up to about 190,000 with the collect on all threads; against the CPU on small pages (about 1.5 times
faster than on large ones) 2 to 3 times. Against a test that runs on 4 cores today: 4 to 6 times, and the cores stay
free. On the full player the share that the GPU can take is the 89% of flast; with the frames and tables on the CPU
the bound is 9 times and the expectation 2 to 3. Design B (whole games in the kernel) would give the plain test in
about 22 s per seed with no CPU, but only that test.

Cycle 3 (22:20): the table map is fixed and the values are equal, bit for bit.
- src/fastgpu.rs (new, `GpuNodes`) and kernels/fastleaf.cu (new): gpuleaf's kernels with G2048_TMAP passed to the
  compiler, the weights sent to the GPU from the network's own buffer (no second copy), and `-fmad=false`.
- The fused multiply-add was a second, hidden difference: with the compiler's default, 109 of 60,797 chance nodes
  differed from the CPU in the last bit (the kernel computed sum + p * best with one rounding, the CPU with two), and
  27 of 11,046 boards had another 3-ply score. gpuleaf.rs has the same default, so its "same results" of 2026-11-10
  held on the boards tested then, not in general.
- Check (src/bin/gpucheck.rs, f94 with its SUMSPLIT, TIGHT and TMAP, 3,686 games from the 31744 pool, 10 moves each in
  lockstep): chance nodes of depth 1: 0 of 329,580 differ from `Search::after_v(x, 3, 1)`; leaf values: 0 of 329,580
  differ from `Net::v`; 3-ply scores of the four moves: 0 of 36,620 boards differ from `Search::scores(b, 3)`. A run
  of 40 moves per game (about 147,000 boards) is queued.
- Speed of that run, after the check: 167,992 moves per second with 2 CPU threads on shared cores (collect 0.15 s,
  GPU 0.05 s, combine 0.01 s for 36,565 moves; 49 chance nodes per move, 9 distinct on these tight boards).

Built at 22:38 (see "Ready to merge", item 4):
- `fastgpu::batch3`: for a list of boards, the four 3-ply scores and, for each move, the state value after every new
  tile (the number luck subtracts), from one request to `GpuNodes`.
- `src/bin/gpuluck.rs`: the plain test of luck with the games of a chunk in lockstep through `batch3`. Its --out file
  is the same bytes as luck's on 3,686 games for two seeds.
Still to build:
- For the full player (frames, tables, options) the change is in luck.rs: the body of the game loop becomes one step
  of one game (a struct with the board, the generator, the luck sums), and a thread advances a few hundred games
  step by step, asking `Batch3` once per step for the boards that reach the search. That drop-in comes after gpuluck.

## Dead ideas (measured, do not retry)

- Cache of the worth of a board after a new tile at the last level (best reply's score): hit rate 7.9% with 2 tiles
  ahead, 11% with 3. Instructions +1.8%. Two new tiles reach the same board by two orders only when neither merges.
- A 32-entry cache of the last score per (direction, line, tile) inside one leaf: 49% hits, 0.529e9 instructions per game.
  The per-thread hash alone gives 0.414e9. Both together 0.449e9. The hash wins because it also serves the other leaves.
- Table size 2^14 per level: 0.9% fewer instructions than 2^12 and 5 to 7% more cycles. 2^9: 5.7% more instructions.
- Reuse between two moves of a game: the values needed for the next move sit one new tile deeper than those just
  computed (scores at 3 new tiles from the old root against 2). Nothing to carry over except by accident.
- Exact pruning at the root (stop a move that cannot beat the best): it needs an upper bound on the score of a board,
  and the only bound that holds for an arbitrary technique score is far above typical differences between moves. Not tried.
- MADV_COLLAPSE after the load to force 2 MiB pages under memory pressure: 5 blocks built of 1,275, 2.5 s of system
  time. The kernel had no free 2 MiB block (22 GB job running, 11 days of uptime).
- 2 MiB pages as a gain for the 3-ply network search: the opposite was measured (1.61 times slower on them).
- The soft chain (`--soft 1`) as a table: its loop costs 190 instructions per score (+24% per move with 3 tiles
  ahead). A table of the 16 powers saves only the powf calls (under 6%). A per-row table changes the order of the
  f64 sums, so the bytes change unless every term is a power of two (soft = 1) and the sum stays inside 53 bits,
  which is not proved. Waiting for the coordinator's word on whether --soft stays.
- Exact alpha pruning of the look-ahead of rails (Star1 at the chance nodes, same chosen move required), counted on
  real games before any code for the player (scratchpad/speed/prune_patch.py, `rails --prunecount`, a per-board table
  in both arms). 3 tiles ahead with --no4 2, 4,686 boards: the full look-ahead values 1,194 boards after a new tile
  per move; with the bound that holds for any board, (1 + 2 wpair) S + 16 wempabs, 1,297 (1.086 times MORE work); with
  the twin mass replaced by what the tile counts can reach within the horizon, 1,291 (1.081); with the replies ordered
  by their score, 1,425. 5 tiles ahead, 1,871 boards: 13,499 in full, 15,415 and 15,486 with the two bounds (1.14 and
  1.15). No score was above either bound and no move changed, so the bounds are right and useless: the scores of the
  good replies sit within a few percent of the tile sum, every valid bound sits above it, so almost nothing is cut,
  and a node that was cut has no value to share and is walked again by the next path that needs it. Even S + 16
  wempabs, which is not a bound (8,570 scores above it, 6 other moves), gives 1.044. A cut needs a bound under 0.9 S
  (0.199 of the work, and 2,095 other moves of 4,686). Lower bounds on what a reply loses would need the logic of
  each technique: not generic, and wrong the day a technique changes.
- Reusing the tree of the previous move (the new root is a grandchild of the old one): every node of the old tree
  is needed one tile deeper, down to the last level, whose boards are all new. The last level is 88% of the boards
  after a new tile at 3 tiles ahead. What can be carried over is the moves and kept masks of the inner levels (under
  10%). Not built.
- Cache size of the look-ahead at the working depths, on the quiet machine (window of 00:13, 16 threads, same output
  for every size). 5 tiles ahead --no4 2, 100 games: 2^10 slots per level 17.85 s, 2^11 15.93 s, 2^12 14.49 and 14.18 s,
  2^13 13.96 s. 3 tiles ahead, 600 games: 6.08, 5.88, 5.85, 5.86 s. So 2^13 gains 2 to 4% at 5 tiles and nothing at 3:
  too small to change now, to retake if 6 tiles becomes the base. (An earlier reading on shared cores, with cycle
  counts, said that larger tables lose; it was noise from the shared cores.) Counters at 5 tiles: 1.59e9 L1 misses for
  111e9 instructions, about one per cache lookup; L2 misses negligible; 4.2% of the branches mispredicted.
- Skipping the look-ahead when the root has one candidate move: exact, but only 4.9% of the boards (598,975 boards,
  3 tiles ahead: 1 candidate 4.9%, 2 candidates 33.3%, 3 candidates 59.5%). Under 3% of the time. Not built.
- Waking the batcher of --gpuflight once per batch in place of once per request: no change (8.5 s against 8.4 s on
  the plain late test). The system time of a --gpuflight run is the load, the upload to the GPU and the driver.
- The relabelling of the weights (item 6) on the GPU: values equal (0 of 125,414 chance nodes differ, kernel reading
  through the map), and slower: 9.44 and 9.52 million chance nodes per second in file order, 8.96 and 7.83 relabelled
  (3,686 games, 80 moves, twice each, alternating). The cache of the GPU does not suffer from the file order.
- From before this file (JOURNAL 2026-11-17 19:59): fat LTO, PGO (0%), 8 threads against 16 (16 are 1.28 times faster).
- Prefetch one chunk ahead in Net::v_batch_k (2026-11-20 13:30, src/bin/vbpipe.rs): 7,925 against 7,977 moves per
  second over 10 alternated rounds, same checksum. The batches under a chance node are short and the miss buffers are full.
- Threading only the check of the --envpol records (2026-11-20): flat on the job's 4 threads; the read was the cost
  (mapping the file is what gained, runs/speed_apply_startpar.py).

## For the user to apply

Nothing yet. The machine settings read on 2026-11-17 (governor performance, boost on, THP madvise) leave nothing to gain
for rails. For luck the large pages lose as they are used today ("Ready to merge", item 2), so no setting that gives
more of them is asked for. If the prefetch group test (queue, item 1) shows that large pages win with another group
size, the request will be a way to have them every time (the kernel often has no free 2 MiB block after days of
uptime), with the measured gain.

## Planner (runs/q.py, runs/qrun.sh)

The rules for the three agents are at the top of runs/qrun.sh. State of 2026-11-17 21:40:

- Wake on events (21:03). The daemon sleeps until a job is added (a byte in runs/q/wake.fifo) or one of its jobs ends
  (SIGCHLD). The tick is a 5 s fallback. `q.py add --mark` leaves the exit code in runs/q/done/NAME; qrun waits for
  that file in 0.1 s steps and exits with the job's exit code.
- Three lanes (21:27). Normal: whole cores, oldest first, and a job that has waited 120 s for cores goes first (no
  later job takes cores before it). `--short`: at most 2 cores and 45 s, starts at once, shares cores when none is
  free (first the cores of a job that runs one thread per core, whose second threads are idle), at most 2 at a time.
  `--quiet`: a benchmark window, the whole machine for at most 120 s, every other job frozen with
  `systemctl --user freeze`, at most one window per 20 minutes.
- The frozen jobs are resumed by four independent paths: the end of the benchmark job, the trap of qrun (cancel), the
  daemon at its stop and at its start, and a watchdog process 130 s after the freeze.
- `python3 runs/q.py reload`: the daemon starts again from the current runs/q.py inside the same process (execv), so
  the running jobs stay its children and keep their exit codes. Used at 21:39 with two jobs running.
- `G2048_Q=DIR` gives the planner another state directory. The sandbox tests are
  scratchpad/speed/qtest.sh and qtest2.sh (sleep jobs, scaled times).

Measured in the sandbox (qtest2.sh): a 0.5 s short job on a full machine ends after 0.83 s; a short job over its limit
is killed with code 124; an 8-core job against two streams of 4-core jobs starts after 6 s (aging at 3 s) where it
never started before; a frozen job stood still for exactly the window (1.6 s); the second window waited for its turn;
a reload kept exit code 9 of a running job; with the daemon killed by SIGKILL inside a window the watchdog resumed the
job after 14.1 s (limit 4 s + 10 s).

Measured on the real machine, every core given out: `qrun speed 1 1 --short -- sleep 1` takes 1.24 s. The first real
benchmark window (21:27) froze 2 jobs for 36 s and resumed them.

- 23:01: a job that lacks memory or the GPU no longer holds cores back. The reasons are now checked memory first, cores
  last, so the 120 s rule applies only to a job that waits for cores alone (a 22 GB job of mine had kept 2 free cores
  idle for a minute behind a 20 GB job).

- 05:49 on 2026-11-18: cores on loan, built (way 1 of the design below, without the 10-minute limit: the loan lasts
  until the borrower ends). A normal job whose role holds no core and that has waited 5 minutes (G2048_Q_LOAN) for
  cores alone borrows them from the running jobs of the role that holds the most, the youngest job first: a lender
  gives a third of its cores (1 of 2), its threads are pinned to the rest by `taskset -a -p` on every process of
  its cgroup, and pinned back when the borrower ends, is cancelled or is lost (checked at every pass). GPU jobs,
  short jobs, windows and jobs added with `--timed` never lend; a job lends to one borrower at a time; no loan is
  made unless the whole need can be met. Sandbox tests with sleeping jobs: a 1-core job borrows core 4 from a
  3-core job (affinity of the lender 4-9 before, 4-7 during, 4-9 after); a 2-core job borrows one core from each
  of two 3-core jobs; a cancelled borrower gives its core back within a second; a daemon reload keeps the state;
  a 3-core job that only one lender could serve waits and nothing is moved. Work: 50 minutes, 45 lines.
  Not built: the 10-minute limit, and the trigger for a role that holds some cores but fewer than its share.
- Design for a time slice (asked 05:07 on 2026-11-18). The case: every core is held by long jobs, a role
  that holds none waits. Two ways, with their cost:
  1. A core on loan (preferred). When a normal job J has waited 5 minutes for cores alone (memory, GPU and disk
     are free) and its role holds fewer cores than 8 / (roles with jobs), the planner takes cores from the running
     job of the role that holds the most: it pins that job's threads to its other cores (`taskset -a -p` on every
     process of its cgroup, the same call the planner uses at the start) and starts J on the freed cores. When J
     ends, or after 10 minutes, the threads are pinned back; a job of 10 minutes or more goes back to the queue's
     front for the next loan. Never more than a third of a job's cores, never from a job with one core, never from a
     job that holds the GPU or is marked `--timed` (a job that measures wall time).
     Cost for the lender: its threads share fewer cores, so it runs about a third slower while the loan lasts (a
     3-core job with 6 threads on 2 cores), and nothing stops. No lock or pipe can be left hanging. Cost of the
     mechanism: one `taskset` per thread at the start and the end of a loan. Worst case over an hour with one
     borrower always waiting: the lender loses 1/3 of its speed for 50 minutes in 60.
  2. Freeze and thaw (as the benchmark window does). The same trigger; the lender is frozen for at most 2 minutes
     in 10 and J runs on all its cores. Cost: the lender stands still (20% of its time at worst); a frozen job that
     holds the GPU lock or a file lock blocks others, so GPU jobs must be left out, and a watchdog must thaw
     whatever happens. Wall-time measurements inside the lender are wrong in both ways, CPU-time counters are not.
  In q.py: about 60 lines (the trigger in the scheduling pass, `loan` and `give_back`, a record of the loan in the
  job so that a restarted daemon gives back), a sandbox test with sleep jobs under G2048_Q before the swap.
  What it would have changed on 04:25 to 04:50: my 1-core jobs would have started after 5 minutes on a core lent
  by the 3-core job, which would have run on 2 cores for their 4 minutes.
- 04:25 to 04:50 on 2026-11-18: seen, not changed. All 8 cores were held by four long jobs of the two other roles
  (up 80, 43, 32 and 27 minutes) and a 1-core job of mine waited 11 minutes, then 25 minutes for the next one. The
  rule of 00:54 (the role with the fewest cores goes first) acts only when a core is freed; nothing frees one. I
  measured in the fast lane (45 s, on top of the running jobs), which gives counters but noisy times. Proposal, not
  built because it touches every running job: a time slice. When a role has held no core for 5 minutes and asks
  for one, the planner freezes the youngest job of the role that holds the most cores for the length of the
  waiting job, at most 2 minutes per 10 (systemctl --user freeze, as the benchmark window does), then resumes it.
- 03:11 on 2026-11-18: seen, not changed. A 10 GB job of mine waited 20 minutes behind a 22 GB job that used 17 to
  21 GB: the memory budget counts declarations (28 GB), not use. A budget on measured peaks of the same command would
  have let it run. Not built.
- 00:54 on 2026-11-18: fair shares between the roles. Among equal values the queued job of the role (tech, net,
  speed) that holds the fewest cores goes first, then the oldest. Seen at 00:52: one role held all 8 cores with three
  jobs while the GPU job of another role and a 1-core job waited, the GPU idle. Sandbox test: with two 4-core jobs of
  one role running and a third queued, the next free cores go to the other role's job that was queued later.

Not done: elastic core counts
(a job that takes 2 to 4 cores, whatever is free), archive of old jobs (runs/q/jobs.json holds 890 jobs, 1.2 MB, read
by every call).

Seen at 21:35: three network searches at once each held their own copy of the network (14.7 + 2.7 + 2.6 GB), the
machine had no free 2 MiB block left, and the two new ones got no large pages. That turned out to be the fast case
("Ready to merge", item 2).

### Both threads by default, --membound, --low (2026-11-18 12:34:48; runs/q.py, runs/qrun.sh)

Asked after the user saw idle threads: jobs without --smt left the second thread of their cores idle (4 of 16 threads
on the trainer and on readings that are not bound by memory).
- A job now gets both threads of its cores by default. --smt is still accepted and changes nothing.
- `--membound`: the job is bound by memory latency (the search of the big network, a measurement of one thread
  alone): one thread per core, as the old default.
- The second threads of the cores of a memory-bound job are lent. A short job takes them first when no core is
  free. A job with `--low` runs on them only: `runs/qrun.sh ROLE N RAM --low -- CMD` asks for N threads, holds no
  core, waits until N second threads are idle, has no time limit and runs at the lowest priority (nice 19). If the
  memory-bound job ends first and its core goes to another job, the low job stays on its thread and yields to it.
- Tested in a sandbox planner (G2048_Q): a memory-bound job on cpus 12,14, two normal jobs on 8-11 and 6,7, a low
  job on 13,15 at nice 19, a second low job waiting until the first ended. Running jobs kept their state at the reload.

### Role floors, and the free GPU never waits for a core (2026-11-19 04:05:33; runs/q.py, runs/qrun.sh)

Fault of 03:46 to 03:58 on 2026-11-19: my grid, a second driver and a check held 5 cores; the networks agent's GPU run
was queued and found no core, so the GPU stood idle for ten minutes and the agent stopped two of its own jobs by hand.
The loan rule of 2026-11-18 only helped a role that held no core at all, after 5 minutes.

Rule now. Floors: net 6, tech 1, speed 1 (FLOOR). Cores above a floor go to whoever asks. A queued job whose role
holds less than its floor takes cores back after 30 s (CLAIM_AFTER), as far as the floor goes. A queued job that asks
for the GPU while the GPU has room takes its core at once. Sources: the running jobs of the roles above their floor,
the lowest value first, then the role furthest above its floor, then the youngest job; never under a floor; for a GPU
job also the jobs of its own role. A job of several cores is pinned to fewer and keeps one. A job of one core goes on
to share the cores of another job of its role. Nothing is stopped. GPU jobs, benchmark windows, short and low jobs,
adopted jobs and --timed jobs give nothing. When cores are free and no queued job waits for cores, the jobs that gave
cores get them back, the sharing ones first.

Dry run (a test queue with its own daemon, sleep jobs): speed 5 cores in one job, net 2, tech 1, then a net job with
the GPU: running after 0.25 s, the speed job on 4 cores, on 5 again 25 s later. A net job of 3 cores without the GPU:
started after 11 s with the wait set to 10 s. Five speed jobs of one core: one shared a sibling's core (its affinity
was the sibling's) and had a core of its own afterwards. Every role at its floor: the GPU job took a core of the 4-core
job of its own role in 0.25 s. A speed job above the floor waited. No error in the daemon's log.
At the live reload the net job queued since 03:58 took a core of my grid within the same second.

### The network's depth rule: where its time goes and how to pay less (2026-11-19 14:25 to 14:56)

The rule: the table-free network player searches boards with at most two empty cells 5 plies deep with the probability
cut (`--plyempty 0:5,1:5,2:5 --cprob 0.2`); it gains 1.5 to 1.8 points and was run on the CPU at 3.2 times the values
and 3.16 times the time of the plain 3-ply search (4.04 against 1.28 s a game per core, 16384 to 31744).

Split: all of it is leaf values of the network. perf on a live plain run: 98.1% in Search::flast (the batch of leaf
values under a chance node of depth 1; a value is about 64 reads in the 5.9 GB network, overlapped as far as memory
allows). The rule costs the same per value on its part. No value can be saved across moves (each move looks one move
deeper: its leaves are new boards) and the move order does not matter (the cut is by path probability).

Same bytes in every row (48 games from the 16384 pool for the CPU, 512 for the flight, seed 3):

| run | plain 3-ply | depth rule |
|---|---|---|
| CPU, one thread | 1.38 s a game (4.80 million values) | 5.27 s a game (15.28 million values) |
| CPU with --fold | 1.15 s (1.20 times) | 4.57 s (1.15 times) |
| CPU with --fold and search tables 2^12 / 2^13 (G2048_TTBITS, G2048_LCBITS) | | 3.97 s |
| the same with 2^14 / 2^16 | | 3.87 s (1.36 times in all) |
| the same with 2^16 / 2^18 | | 4.07 s |
| --gpuflight 256, one core and the GPU, 512 games | 44 s wall, 0.09 s a game, 66 CPU s | 168 s wall, 0.33 s a game, 304 CPU s; the GPU busy 122 s |

The 5-ply searches of the rule used the tables sized for unpruned 4 and 5-ply trees (a leaf table of 64 MB per
thread): every leaf lookup was a memory miss (0.345 microseconds a value against 0.288 for the plain search). The two
environment variables set the sizes for every depth class, so they are for runs with the rule only.
In the flight the rule is 16 times cheaper than on a CPU core and 4 times cheaper than the plain search on a CPU core.
The flight takes the pruned search since 2026-11-18 (item 12); the networks agent's runs had used neither it nor --fold.

### The flight under the depth rule: what limits it, and 1.4 times (2026-11-19 14:57 to 15:36; src/fastgpu.rs, kernels/fastleaf.cu)

Asked: the networks agent climbs to deeper rules through the flight; what limits the flight, target twice the values
per second, same bytes. Depth rule, games from the 16384 pool, seed 3.

One feeding core: 512 games in 168 s; its two threads busy 93%. Two cores: 256 games in 61.3 s (0.24 s a game) and the
four workers wait for the GPU. The server's steps with a wait for the GPU after each (G2048_GPUPROF=1, 59 of 67 s
busy): values of the leaves 39.4 s, combine 6.5, sending the replies 5.4, hashing the leaves 4.2, upload 1.0,
download 1.1, clearing the hash table 0.9, collecting 0.8. 27,821 server requests, 15,649 chance nodes, 1.46 million
hash slots and 173,000 distinct leaves per request. The plain search has the same shape (value 9.8 of 15 s).
Feeding side (perf): the hash tables of std 20%, the walk of the tree above the chance nodes of depth 1 33%, the
kernel about 20%, clock reads 1 to 3%, coroutine switches 1.6%.

| change (same --out bytes in every row) | depth rule, 256 games | plain, 256 games |
|---|---|---|
| before | 61.3 s | 19 s |
| flat tables per game in place of three hash tables of std | 57.1 s (user 91.8 s against 105.6) | |
| + the leaves valued in the order of the request (ch_insert_o, ch_value_o) | 43.1 s against 52.4 in the same job | 13.0 s against 17.1 |
| both, final build | 40.8 s (0.16 s a game) | |

Why the order helps: the value kernel is bound by memory on the card (64 reads per leaf in 5.9 GB). The hash order
scattered the leaves of all games in time; in request order the leaves of one game, which share most of their table
entries, are read while those entries are still in the card's cache.
Dead: packing the distinct leaves into a dense list before the value kernel (the kernel alone 32.9 s against 39.4,
the run 53.7 against 53.9 s: threads without work were not the cost). The allocator thresholds (61.0 against 61.3 s).
Counted, not built: 17% of the leaves of a request were leaves of the four requests before (18.8% of the 64 before),
so a leaf table kept on the GPU between requests saves under a fifth.
Also in: a flight that finds no room on the GPU waits and retries every 20 s (G2048_GPUWAIT, default one hour).
Checks: CPU against flight on 48 games with the rule and 48 plain, and runs/speed_check_gpucprob.sh ALL SAME.
The target (twice the values per second) is not reached: 1.4 to 1.5 times. Left in the server: combine, insert and
send are now about a third of its time.

### One network in memory for all the runs (2026-11-19 19:50 to 20:20; runs/speed_apply_sharednet.py)

Asked: memory decides how many network runs go side by side (three runs of f94 held 17.6 GB, the budget is 28).
Built: `Net.w` is a `W` that reads as `[f32]`. A weight file of 1 GiB or more is mapped from a copy on the data disk
(/mnt/steamlibrary/g2048math/shared/NAME.KEY.plain, and .fold7 for --fold), made once in 64 MB blocks under a lock and
renamed into place, never written again. Header: magic, shift, size, mtime, inode, device and a checksum of the
source; at each load a stat of the source decides, a changed stat costs one full checksum, a changed source makes
the copy again (running mappings keep the old inode). MAP_PRIVATE: a writer (trainer) gets private pages.
G2048_NETSHARE=0 = the private buffer as before.

| measure (f94, one thread, 48 games from the 16384 pool, seed 3) | private | shared |
|---|---|---|
| --out bytes: plain, depth rule, --fold, --fold with the rule | ab376b226269, ac9b5c1e4adb | the same |
| user s, plain, two pairs one after the other | 55.2, 56.9 | 56.3, 58.2 (+2%) |
| user s, --fold, two pairs | 51.7, 53.3 | 50.3, 51.9 (-3%: no relabelling at the start) |
| system s per run | 5.2 to 6.4 (reading 5.9 GB) | 1.9 to 2.0 |
| memory of a run | 5.8 GB of its own (peak RSS) | two runs at once: +22 MB of used memory on the machine; each maps 3.7 GB, all of it shared with the other |
| making the copies (once) | | plain 11.1 s, fold 8.8 s |

Paired at the same time on two cores, then with the cores swapped (21:05 to 21:20): plain 59.98 private / 60.27
shared and 61.26 / 60.76 s; the rule (16 games) 74.50 / 78.47 and 78.54 / 75.30 s: the core decides, not the mapping.
The sequential pairs of the check (machine loaded, 20:41 to 21:00) read +12% plain and +5% rule; the paired-in-time
reading replaces them. The cost per value is nil within noise, so the shared copy is the default (in since
2026-11-19 21:22:12; the full check: same bytes on plain, rule, --fold, --fold with the rule, --lazy, full player). The pages are page cache: the
planner reads its available memory less the shared networks held, and `--shared KEY:GB` makes the budget count a
network once (runs/q.py, 2026-11-19 20:09). Not possible without a system change: locking the pages (RLIMIT_MEMLOCK);
under memory pressure the kernel may drop and read back pages of the network instead of killing a job.
Rule for every role: a network file in use is replaced only by `mv` (a rewrite in place changes its stat, so the next
load makes a new copy; the running mappings are safe because they map the copy, not the source).

### Flight v4 and v5 (2026-11-19 15:40 to 20:58): same bytes, flat

v4: the combine reads the slots the insert noted, the leaf table is sized by the number of possible leaves (it can never
fill), requests above 2^18 nodes go to the card in parts. v5: the insert writes a dense list of the new leaves and the
rewards, the value kernel runs over that list only, the combine computes no move. 256 games under the depth rule on
two cores: v2 42.6 s, v4 42.3 to 43.7, v5 43.4 (predicted 38: wrong). Server steps, v4 against v5: insert 5.6 / 7.3,
value 18.4 / 17.0, combine 5.1 / 1.8, send 1.4 / 2.9. The GPU is no longer what limits two cores. Same bytes: the rule
and the plain search (48 and 256 games), the request split into parts (G2048_GPUCHUNK=2000, all three orders),
runs/speed_check_gpucprob.sh ALL SAME, the full player 64 games. Kept for the table size and the parts (in since 21:22:12).
Flight width: 512 games in flight at 4-ply with the rule took 0.178 s a game against 0.225 at 128, and the card held
6,245 of 8,188 MiB at most.

### Flight v6 and v7 on rung 3 at --cprob 0.05 (2026-11-19 21:40 to 22:48)

Rung 3 = base 4-ply, 5-ply at 0 to 2 empty cells, --cprob 0.05; 64 games from the 16384 pool, two cores, seed 3.
v5 profile (21:41): 32.6 s, 0.51 s a game; server busy 27.2 of 31.4 s: value 15.3, insert 6.9, the rest 5. 512 games in
flight: also 0.51. CPU side: the tree walk (GS::ensure, GS::fchance) 56% of the samples, the kernel 34%.
v6: the insert with one thread per (node, tile) looping over the empty cells (the thread per (node, cell, tile) left 28 of
32 lanes idle on tight boards). v7: the driver's wait mode by cuCtxSetFlags (G2048_CUSCHED, default block) and the GPU-busy
figure from the cycle counter. The clock source of this machine is hpet (no tsc offered), so each clock read is a system
call: strace counted 214k in 32 games, about 30k of them ours, the rest the driver's spin wait.

| run (same --out bytes in all nine) | wall s | user s | system s |
|---|---|---|---|
| v6 | 34.5, 36.2 | 71.4, 71.7 | 20.6, 20.6 |
| v5 | 39.5 (73.5 disturbed) | 71.3 | 19.5 |
| v7, driver blocking | 36.0, 37.7 | 62.8, 63.1 | 2.0, 2.1 |
| v7, driver yielding | 35.5 (67.6 disturbed) | 72.4 | 19.9 |

Leaves per request: 444,725 references, 213,024 distinct (merged across the games of a request); up to symmetry 99.2%
would remain (sampled every 32nd request): merging by symmetry is worth 0.8% and changes the bytes (a value is a sequential
float sum in symmetry order): dead. About 13.6 million lookups per request, about 18e9 a second in the value step (with
the clean v5 value time): above what random reads from the card's memory give, so most lookups hit its L2 cache.
In since 22:47:57: v7 with blocking. The target of 0.35 s a game is not reached; the card's time per game did not move.

Dead, gap of 23:41 (same setting): keeping the depth-1 values of a game across its moves (v8, G2048_T1KEEP=65536):
6.3% fewer values asked of the GPU (395.6M against 422.4M; 53.4M found from earlier moves, 23.6M with the present clear
above 2,048 entries), but 72.1 s against 40.4: 3 MB of table per game leaves the CPU caches. CPU games beside the flight
on its own two cores (two threads, nice 19): the flight 83.8 s against 35.7 alone, about 3,050 games an hour together
against 6,450 for the flight alone: the feeding needs the cores.

### The system disk and a daemon that survives it (2026-11-19 14:49:51; runs/q.py, runs/qrun.sh)

At 14:43 / was full (125 GB of round files in one scratch directory; the scratch folders live under /tmp) and the
planner's daemon died in save(): queued jobs did not start until the coordinator restarted it. The header showed the
data disk only. Now: the first status line shows `disk / N, data M GB free`; no job starts under 30 GB free on / and
the reason names the largest scratch directories; a SCRATCH line names every scratch directory above 40 GB; a failed
write is logged and retried while the daemon keeps its own state (dry run: a job ended and the next started once while
the file could not be written); one failed plan does not stop the daemon; `DAEMON DOWN, nothing starts: run
python3 runs/q.py start` leads the first line when no daemon runs, and `q.py start` starts one (any role).

## Incidents

- 2026-11-17 21:03. I replaced runs/qrun.sh in place while the techniques agent's qrun (pid 3870837) was waiting inside
  it. Bash reads a script as it goes, so when the job ended at 21:12 that shell went on in the new text and queued its
  job a second time under the same name (tech_1117_205251_3870837, the race with --seed 400). The first run was complete
  and its 16 lines of output are in runs/q/out_tech_1117_205251_3870837.txt (copy:
  /tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/tech_first_run_output.txt).
  The second run holds 4 cores for about 20 minutes and prints the same race again. I did not cancel it: it is not my job.
  Its owner can stop it with `python3 runs/q.py cancel tech_1117_205251_3870837`.
  Rule from now on: a script that may be running is replaced with a new file and `mv`, never written in place.
- 03:53 on 2026-11-18: a benchmark window was lost. I asked for 16 games of version 30 at 6 tiles ahead in the
  window without having measured one game first; they did not end in 120 s, the window was closed by its time limit
  (the three frozen jobs were resumed) and gave no number. Rule for me: no window without the per-thread cost of
  what it runs, measured before.

### Flight games per hour at 2, 4 and 6 cores (2026-11-20 01:09, gap of the networks agent)

Rung 3 at --cprob 0.05, live build (flight v7, blocking wait), 64 games from the pool, --gpuflight 256, order 2 4 6 6 4 2, a net job on cores 0 and 1 at the same time. Prediction: 4 cores gain under 30% because the server lap (value, insert) is the limit.
2 cores: 34.05 and 33.13 s (6,860 games/h). 4 cores: 30.00 and 29.99 s (7,680/h, +12%). 6 cores: 30.03 and 30.38 s (7,630/h, the same as 4). Same output (820d5be8bd6d) in all six runs. User time is 55 s at every core count, so the card sets the pace from 4 cores on. The 30% bar for moving the flight to 4 cores is not met.

### Value kernel forms and leaf orders (prediction written 2026-11-20 01:26, before the measurement)

Registers (ptxas, sm_89): ch_value_p and the bench forms use 37 to 40 registers and no spill, so 48 warps fit on an SM and occupancy is not the limit. ncu is not installed; nsys is. The bench (crate2 src/bin/valorder_bench.rs, kernels/valbench.cu) times forms on leaf lists that the flight dumps (G2048_LEAFDUMP), and checks every form against the live form bit for bit.
Prediction, as a fraction of the live form's time: dense list 0.97 to 1.0; sorted by key 0.85 to 0.95 (lanes share sectors only for tuples over the high cells); random order 1.1 to 1.3 (the game locality is lost); one warp per leaf 0.95 to 1.2 (each load instruction still touches 32 sectors, now of one leaf, so fewer merges); the bound with one key per warp 0.2 to 0.4.
Measured 01:31 (gap of the networks agent): the flight with the dump gave the same bytes (820d5be8bd6d); value lap 19.9 s over 16,665 server requests (1.19 ms each, with the profile's syncs). Bench on 24 dumped requests (287,622 leaves each), best of 5, all forms the same bits as the live form:
live 1.189 ms; dense list 0.980; sorted by key 0.478; sorted by the low 32 bits (cells 0 to 7) 0.362; random 1.517; one warp per leaf 1.881 (dead); one key per warp (bound) 0.093.
The prediction was wrong for the sort: it cuts the value kernel to about a third, not by 5 to 15%. Neighbouring lanes with the same low cells read the same rows. Since every leaf's value is its own, any order gives the same bytes. Next: a bucket order on the card (histogram, scan, scatter by the low 12, 16 or 20 bits), timed with the sort included.
Measured 01:50 (gap): host orders, dense list: low 12 bits 0.729, low 16 0.663, low 24 0.465, low 32 0.363. On the card, a bucket order by the low 16 bits plus the live form: 0.878 (12 bits 0.891; 20 bits 2.05, the one-block scan of 2^20 bins is slow). Flight v9 (that order by the low 16 bits, G2048_GPUSORT=16) against v7, 64 games, same bytes: v7 40.65 and 34.31 s, v9 39.09 and 34.57 s: flat. Profile of v9: sort 3.9 s plus value 15.0 s against value 19.9 s for v7, so the sort ate most of the gain.
CPU proxy (distinct 32-byte sectors per warp load, crate2 valorder_bench ... proxy): dump order 24.7, low 12 bits 21.3, low 16 20.2, hash of low 32 18.3, key 15.2, cells 4 to 7 14.9, low 32 13.5, cells 2 to 7 13.7, low 40 11.7. It follows the measured times in order. So the bucket should take cells 4 to 7 (bits 16 to 31), not cells 0 to 3.
Prediction for the next bench (bucket by bits 16 to 31 on the card, warp-aggregated atomics, a multi-block scan): value 0.42 of live, the sort 0.05 to 0.10, total 0.5 to 0.55.
Measured 02:17 (gap), steps timed apart with a sync each, per request: live 1.225 ms. Bucket by bits 16 to 31 with a one-block scan 0.635 of live (the scan alone 0.117 ms); with the multi-block scan 0.551; with warp-aggregated atomics too 0.544 (zero 0.009, histogram 0.052, scan 0.015, scatter 0.042, value 0.548). Bits 0 to 15: value 0.846, total 0.795. Bits 12 to 31 and 8 to 27 (20 bits): value 0.53 to 0.55 but the scan of 2^20 bins takes 0.185 ms. The prediction (0.5 to 0.55) held. Flight v10 = this form (G2048_GPUSORT=16, G2048_GPUSORTSH=16 by default).
Flight v10 against v7, 02:18 gap, rung 3 at --cprob 0.05, 64 games on 2 cores, all five runs the same bytes (820d5be8bd6d): v7 36.09 and 36.96 s; v10 40.46 (first run of a new kernel source: the compile is not cached, 155k page faults against 95k) and 34.66 s. Profile of v10: sort 1.9 s plus value 13.0 s against value 19.9 s for v7 (5.0 s less of GPU time), and the upload step is 10.8 s (0.65 ms for about 115 KB a request), the next target. One clean pair says about 5% of wall; more pairs are needed.
Second alternation (02:23, order v10 v7 v7 v10, same bytes): v10 35.79 and 34.02 s, v7 36.61 and 37.02 s. Over both: v7 36.67 s on average (4 runs), v10 34.82 s (3 warm runs): 5.0% less wall, 6,620 against 6,280 games/h on 2 cores.
v10 swapped into src/fastgpu.rs and kernels/fastleaf.cu at 02:26 by rename (approved 02:25), target_speed rebuilt; checks wait for a gap.
Flight v11 (crate2, not live): page-locked host buffers (cuMemHostAlloc) for the nodes and values of a request, G2048_GPUPIN=0 for ordinary memory. Prediction: the upload step falls from 10.8 s to 2 to 4 s per 64 games, wall 3 to 8% less than v10.
Checks of v10 after the swap (02:40 gap given by the coordinator), target_speed rebuilt with the live luck.rs of 01:53: runs/speed_check_gpucprob.sh ALL SAME (five pairs); the full player (runs/speed_check_luck.sh, 32 games, CPU path against the flight) SAME: CPU 251.9 s wall, flight 42.8 s. v10 is live.
v11 (page-locked host buffers) is dead: v10 35.20 and 34.70 s, v11 39.78 and 37.96 s, same bytes; the upload step stays at 10.6 s with page-locked memory (10.8 s without), so its time is not the copy. The prediction (upload 2 to 4 s) was wrong. Next: find what the 0.65 ms of each upload waits on (the download of the same size takes 0.04 ms).
Upload log (03:12, GPU idle, v10 with G2048_UPLOG, 64 games of rung 3): with the profile, 17,223 uploads: the copy itself 0.35 s in all (median 18 us), the work still on the card before it 0.03 s, but the profile's sync after the copy 9.67 s (0.56 ms each). Without the profile, 20,091 uploads: copy 0.54 s, pending 0.14 s, and the server waited a median 3 us for the next request. So the 10.6 s "upload" step was the profile's own sync: the thread sleeps in the blocking wait mode and takes about 0.5 ms to run again while the game threads hold the cores. The coordinator's guess (the copy waits for the previous kernels) is ruled out: 2 us median of pending work. Without the profile each request has one blocking wait (the download after the kernels), so that wake-up is paid once a request, and the server always has the next request queued.
v12 (crate2, not live): G2048_WORKNICE=K (game threads K nice levels lower) and G2048_POLLN=N (up to N queries of an event recorded after the request's last kernel, before the blocking download). Prediction: the wake-up costs about 0.5 ms on each of 20,000 requests (10 s of 35 s); nice 5 or the poll each win back 5 to 15% of wall, both together not more than the larger one; CPU time rises a little with the poll.
Measured 03:16 (idle GPU), 64 games, all eight runs the same bytes: v10 58.18 (an outlier with the same CPU time, cause not found) and 32.87 s; nice 5: 34.74 and 33.22; poll 20000: 35.91 and 34.10 (CPU 84 s against 59); both: 35.20 and 34.47. Dead: neither gains, and the poll costs 25 s of CPU. The prediction was wrong: without the profile the one wake-up per request is not on the critical path. v12 stays out of the live code.
The v10 outlier of 03:16 (58.18 s, CPU time as usual, the card busy 46.4 of 56.9 s): no other planner job started or ended during it and nothing was built then. The card's slowdown counters are totals since boot (software thermal slowdown 103.8 s, power cap 2.1 s at 03:21), so the run cannot be checked against them afterwards. net/deep4.sh now logs those counters and the temperature before and after every run (net/throttle.log).
v13 (crate2, not live): G2048_GPUPROF=2 times the steps on the card with events instead of a sync after each step.
Card-side step times (G2048_GPUPROF=2, 03:42 gap, rung 3 at --cprob 0.05, 64 games, same bytes in all four runs): value 11.6 s, insert 7.4 to 7.6, download 2.5 to 2.6, combine 1.7, sort 1.4 to 1.5, upload 0.9 to 1.1, collect 0.4, zero 0.3, send 0.2: 26.7 s of card timeline against 30.8 and 33.2 s of wall for v10 without the profile. The event profile itself doubles the wall (69 s), so it is only good for the split. The card is the limit; the value kernel (43%) and the insert (28%) are the targets. The slowdown counters did not move during the four runs (temperature 56 to 67 C).

### Insert kernel forms and a second sort pass (predictions written 2026-11-20 03:55, before the measurement)

Card time is 26.7 s of 31 to 33 s of wall, so each second cut on the card is about 3% more games an hour.
(1) Insert: ch_insert_q runs one thread per (node, tile) and loops over the empty cells with serial atomics (about 40,000 threads a request, each with up to 4 x empty probes in a row). ch_insert_c: one thread per (node, empty cell, tile) from a list of the empty cells built on the card (count, scan, write), with warp-aggregated appends to the leaf list. Bench on dumped node lists, the combine output checked node by node against ch_insert_q. Prediction: insert with the list building 0.5 to 0.7 of ch_insert_q (7.5 s of card time, so 2 to 4 s less, 6 to 12% more games an hour); ch_insert_p (one thread per node, cell and tile, idle lanes on full cells) between the two.
(2) Second sort pass: after the bucket by cells 4 to 7, order inside each bucket by cells 0 to 3. Proxy: low 32 bits 13.5 sectors per warp load against 14.9 for cells 4 to 7 (0.91); I wrote 0.86 to the coordinator at 03:46, which was wrong. Prediction: value kernel 0.90 to 0.95 of the one-pass order, and the second pass costs about what it saves (0.1 ms a request against 0.5 ms of value): near flat.
Proxy of more bucket keys (sectors per warp load, the first cell highest): cells 7654 14.86 (v10), 569a 12.47 (the centre 2 x 2, which every symmetry maps onto itself), 4569 13.30, 5689 13.32, 1256 15.40, 0145 18.23; 20 bits 569a4 11.22; two keys 7654|3210 13.50, 569a|4581 10.26. So the second pass on cells 0 to 3 is replaced by a better single key at the same cost: v14 (crate2) buckets by cells 5 6 9 10 (G2048_GPUSORT=569a, the default; 7654 = v10; 0 = no order). Prediction: value kernel 0.70 to 0.80 of v10's (11.6 s of card time, so 2.3 to 3.5 s less, 7 to 11% more games an hour).
Measured 04:12 (idle GPU, coordinator's leave). Insert bench on 24 dumped requests (23,326 nodes each), combine output checked node by node: q (live) 0.391 ms a request; p 0.442 (1.13); c (one thread per node, empty cell and tile, the list built on the card) 0.179 ms (0.458 of q), same bits. The prediction (0.5 to 0.7) was a little low. Rest of the chance layer after q: centre key 569a 0.553 ms against 7654 0.691 ms (0.80), same bits; prediction 0.70 to 0.80 for the value kernel alone.
v14 (centre key) against v10, 64 games, same bytes in all five runs (the dump run too): v14 28.71 and 27.75 s; v10 32.99 s and 65.31 s. The slow v10 run is the second such outlier: 22,014 requests of 19,187 nodes against 29,493 of 14,322, the card busy 32.5 of 64.4 s, CPU 46.7 s, the slowdown counters unchanged. So the games produced requests slowly, which points at the CPU side. deep4.sh now also logs the busy CPU time of the whole machine during each run.
Against the clean v10 run: v14 28.2 s on average, 15% less wall (8,170 against 6,980 games/h).
CPU-path stall test (05:10, one core, 3-ply --fold, 16 games, six runs, net/cpustall.sh): 13.31, 11.73, 11.71, 11.70, 11.74, 11.65 s wall, user 22.6 to 23.1 s, run delay 147 to 158 ms, same output. Only the first run had major faults (7,587, about 1.6 s: pages of the shared fold7 copy read back from disk). No stall reproduced on the CPU path, while the rest of the machine kept about 6.4 CPUs busy. The two slow flight runs had no more faults or involuntary switches than normal ones, so the stall is in the flight itself (the worker, batcher or server threads waiting) or comes from the card. The next window logs run delay and the whole machine's busy CPU time for every flight run.
v15 cannot run beside d20: the weights alone take 5.9 GB on the card and 2.5 GB is free; a smaller flight only shrinks the buffers.
v15 checks (07:16 slot of the networks agent): runs/speed_check_gpucprob.sh ALL SAME (five pairs); the full player SAME on 32 games (CPU 235.4 s, flight 38.4 s). Swapped live at 07:26 by rename (src/fastgpu.rs, kernels/fastleaf.cu, src/bin/valorder_bench.rs), target_speed rebuilt; the sources of luck are the same as those of the checked binary (only src/bin/distill.rs differs). G2048_GPUORDER=3 gives the old insert, G2048_GPUSORT=7654 the v10 order, G2048_GPUSORT=0 no order.
The timing in the same slot is not usable: v15 35.65 and 62.33 s, v10 65.97 and 57.34 s, same bytes. Three of four runs were slow. Logged for each run: the threads mostly in futex waits (the 256 pool threads of --gpuflight sleep there), run delay 5 to 17 s summed over 266 threads, with the fast run the highest, so not CPU contention; the rest of the machine kept 4 to 5 CPUs busy with two memory-bound jobs of the networks agent (3 cores each); slowdown counters unchanged. Open: memory-bandwidth contention from memory-bound jobs, or another user of the card. Next slot: nvidia-smi compute apps and the memory-bound neighbours logged per run.
Bandwidth test of the slow flight runs (07:30). Today's flight timings against the planner's neighbours: g18v10_26748 was 1.87 times its median with no planner job at all on the machine, and the eight runs of 02:18 to 02:48 were all within 16% of the median beside 6 memory-bound cores. So slowness does not follow memory-bound neighbours. Prediction for the direct test (flight v15 on 2 cores, alone, then beside my own stream loop on 3 cores at about 20 GB/s a thread, then alone): the run beside the loop within 10% of the alone runs.
Result (07:30 to 07:32, same bytes 820d5be8bd6d in all three): alone 44.27 s, beside the loop 79.90 s, alone 43.67 s. The prediction failed: the flight is 1.82 times slower beside a loop that draws about 49 GB/s (23.1 + 13.0 + 13.3 GB/s). User time doubled too (59 to 129 s), so the CPU side of the flight stalls on memory, not on cores. A mistake in the test: the planner's cores are physical and I pinned the flight to logical CPUs 0,1, one physical core, so the alone runs are 44 s, not the usual 33 s. The loop did not share a physical core with the flight. So bandwidth can cause the slow runs, but the logged slow runs do not follow memory-bound neighbours (g18v10_26748 slow with no neighbour, 02:18 to 02:48 fast beside 6 memory-bound cores). A single loop thread got 22.8 GB/s beside two memory-bound jobs at 07:27, so those jobs draw far less than the loop. A planner rule on the memory-bound flag would not have prevented the slow runs I have.

### Value kernel after the centre sort (prediction written 2026-11-20 07:38, before the measurement)
Flight runs now log, once a second, the top 5 processes by CPU with their CPU and each CPU's MHz (net/topsamp.py, started by deep4.sh; lines in TAG.top, a summary of CPU seconds by process and MHz per CPU in throttle.log).
CPU proxy on the 24 dumped node lists (275,482 distinct leaves a request, sectors per warp load): live order 569a 9.69; a warp that regroups its 256 loads of a tuple (32 leaves times 8 symmetries) 9.55, so regrouping inside a warp is dead before it is built; a block of 128 leaves that regroups its 1,024 loads of a tuple 6.43 (0.66); with the longer key 569a4581, 9.17 live and 6.23 for the block.
The block gain only exists if the L1 cache of the SM does not already catch the repeats between the 4 warps of a block. Test first, on the card: ch_value_p alone with blocks of 32 to 1024 threads on the sorted lists of the dump, values checked slot by slot. Prediction: within 5% of block 128 for every size (the L1 holds about 4,000 sectors, far fewer than the warps on an SM touch between two uses of a row). If that holds, the next form is a block that groups its loads of each tuple by a hash of the sector in shared memory before loading, then sums each leaf in the fixed order from shared memory. Prediction for that form: value kernel 0.75 to 0.90 of the live one (0.66 of the sector requests, less gain in DRAM traffic, plus the grouping work).
Measured 07:40 to 07:55 (idle machine and card; valorder_bench insert mode with G2048_VBLOCKS=1 on the 24 dumped requests, the player's table choice, values checked at every slot of the list): ch_value_p alone by block size: 32 1.055, 64 1.015, 128 (live) 0.362 ms a request, 256 0.950, 512 0.918, 1024 0.921, all the same bits. My prediction (within 5% for every size) was wrong: the L1 cache does catch rows shared by neighbouring warps, and a larger block keeps more of them on one SM.
Dead: the block that regroups its loads by sector (crate2 kernels/valbench.cu vb_group, same bits): 1.490 of block 128 with blocks of 128, 1.635 with 256. The same staged kernel without the regrouping is 1.407, so the regrouping itself costs 6% more instead of saving, and the staging (one symmetry per round, 6 barriers, 14 to 28 KB of shared memory) costs 40%. Fewer sector requests do not help once the L1 has the repeats. Prediction was 0.75 to 0.90; wrong.
Bench note: runs/qrun.sh does not pass the caller's environment (only --env), so the earlier insert and proxy benches ran without the player's G2048_SUMSPLIT/TIGHT/TMAP table choice. The ratios held, the absolute times differ (rest of the chance layer 0.552 ms with the player's choice against 0.422 without). net/vb.sh now sets it.
v16 = v15 + G2048_VBLOCK (default 512, 128 = v15) for ch_value_p (crate2, net/luck_v16, fastgpu_v16.rs; fastleaf.cu unchanged). Prediction: flight wall 0.97 to 0.99 of v15 at rung 3 (the value kernel about 40% of card time, 8% faster).
v16 result (07:41 to 07:48, idle machine, 64 games at rung 3, same bytes 820d5be8bd6d in all six; gpucprob ALL SAME): v15 55.93 (slow), 25.58, 26.19 s; v16 58.95 (slow), 26.05, 26.09 s. Clean runs: v16 0.7% slower than v15, inside the noise. The prediction (0.97 to 0.99) failed: the 8% of the value kernel alone in the bench does not reach the wall. v16 is not proposed; v15 stays live. (The times in the block-size paragraph above are 07:30 to 07:40, not 07:40 to 07:55.)
Slow runs on an idle machine: the first two runs of this job were slow (55.9 and 59.0 s) with no other process above 4% of a CPU (net/topsamp.py). In both, the flight used 165 to 180% of a CPU for the first 5 to 8 s, then a steady 70 to 80% to the end, against 200 to 210% all along in the fast runs. So the slow state is a steady mode of the flight or the card, not contention. The sampler now also logs the card's P-state, SM and memory clocks, use, power and clock-event reasons each second.
Caught with the card's state (07:47 to 07:53, idle machine, six v15 runs: 26.85, 26.15, 26.13, 25.93, 59.34, 26.57 s, same bytes): in the slow run the flight dropped from 160% to a steady 71 to 80% of a CPU at 07:51:14; the card's use fell from 50-76% to 17-29% at the same second, and two seconds later the SM clock went from 2505 to 1890 MHz with reason 0x1 (the card idle). So the lower clock follows the slowdown and does not cause it. Card and threads both wait: a latency mode in the hand-off between them. The suspect is the blocking wait of the server thread (G2048_CUSCHED=block, default since 2026-11-19 22:50; the slow runs appear from 22:42 on). Test: alternate block and auto (the driver's spin-then-yield) on 8 runs each and count slow runs. Prediction: no slow run with auto if the blocking wake-up is the cause; about 2 or 3 of 8 with block.
New suspect from the flight line, before the wait-mode test ends (07:57): in the slow run g21v15_5 the workers waited on the card 23.4 s of 58.3 (0.4 workers on average), against 47.9 of 24.9 (1.9 workers) in the fast g21v15_4, with the same 422 M chance nodes in fewer, larger worker requests (22,014 of 19,187 against 29,505 of 14,316). With CPU at 72%, that is one worker playing. In par_games (src/fastgpu.rs) a worker takes up to K / workers games: --gpuflight 256 on 4 threads gives 64, so with a 64-game run the first worker to start can take every game and the other three end at once. Which worker plays a game changes no byte. v17 (crate2, net/luck_v17) = v15 with per = min(K / workers, ceil(games / workers)). Prediction: no slow run in 8, and clean runs unchanged (within 2%). In the player's runs (hundreds of games) the race only hits the tail, so the gain there is small.
Wait-mode test (07:54 to 08:02, idle machine, 16 runs, same bytes in all): block 26.47, 28.57, 27.58, 25.84, 26.13, 26.97, 29.15, 27.39 s (mean 27.26); auto 25.29, 25.36, 26.08, 26.63, 26.11, 28.20, 26.87, 27.42 s (mean 26.50, system time 11.3 s against 1.8). No slow run in either mode, so the test says nothing about the cause; the prediction (2 or 3 slow of 8 with block) failed. A per-thread sampler (net/thr.sh) showed 4 busy workers and the server in every sample.
Confirmed (08:03 to 08:12, idle machine, 16 runs alternating, same bytes 820d5be8bd6d in all): v15 with a count of games per worker (net/luck_v15dbg) 26.24 [14 16 16 18], 27.04 [19 17 14 14], 27.25 [21 16 14 13], 28.20 [22 13 15 14], 26.32 [18 17 19 10], 26.56 [18 15 15 16], 28.59 [23 15 15 11], 27.74 [21 16 15 12]: mean 27.24 s, sd 0.80. v17: 26.19, 25.95, 25.66, 25.99, 25.88, 26.11, 25.92, 26.03: mean 25.97 s, sd 0.16. The spread of v15 follows the split (the two slowest runs had a worker with 22 and 23 games), and the slow runs of 55 to 65 s are the far end of the same race (one worker with most of the games, alone after the others finish). v17 is 4.7% faster on 64-game runs and stable. The prediction (clean runs within 2%) was low because the clean v15 runs were themselves uneven. It only matters when games are fewer than 4 times K / workers (256 at --gpuflight 256 on 4 threads): the 64-game checks and timings, and the end of any run.

### Insert and sort steps (prediction written 2026-11-20 08:35, before the measurement)
runs/qrun.sh passes the caller's G2048_* and PLAYER_* variables to the job since 08:15 (tested: copied, an explicit --env wins, other variables not copied); the header says so.
Bench (crate2 valorder_bench insert mode with G2048_STEPS=1, the 24 dumped requests): the chance layer of v15 step by step (zero the table, the empty-cell list, the insert, zero and count the histogram, the scan, the scatter, the values, the combine), each step synchronised alone, then the whole chain without waits as the flight runs it. First change to test: count the histogram inside the insert (crate2 kernels/valbench.cu ch_insert_ch: one atomic add per new leaf), so ch_hist and its gather of every leaf key go. The combine output is compared node by node. Prediction: the chain 0.96 to 0.99 of the live chain (ch_hist is a gather of about 275,000 keys and 65,536 atomics a request, perhaps 0.01 to 0.03 ms of 0.7). If the synchronised steps sum to much more than the chain, launch gaps matter and a CUDA graph for the chain is the next candidate.
Slot of 08:29 to 08:39 (the networks agent's two 08:29 lines said 08:44 and 08:39; I kept 08:39 and ended at 08:37:34). Two memory-bound jobs of the networks agent (3 cores each) ran beside it, so the full-player check (13 GB peak) did not fit and was skipped: v17 is not swapped. Results, same bytes 820d5be8bd6d in all 8 timing runs:
- v17 speed_check_gpucprob ALL SAME. v17 31.30, 31.51, 32.00, 31.84 s; v15 45.06 and 65.11 s (both hit by the start race beside the busy machine).
- Step bench (24 dumped requests, ms a request, each step synchronised alone): zero table 0.019, empty-cell list 0.020, insert 0.155, zero and count the histogram 0.034, scan 0.015, scatter 0.033, value 0.395, combine 0.101; summed 0.771. The chain without waits: 0.729. So launch gaps are about 0.04 ms a request (5%), and a CUDA graph can save at most that. The histogram counted inside the insert: 0.727 ms (0.998), same bits node by node. My prediction (0.96 to 0.99) was slightly optimistic: dead, the gain is inside the noise.
- v18 (crate2 src/fastgraph.rs, src/fastgpu.rs behind G2048_GPUGRAPH=1; the chain as one CUDA graph, node parameters set per request): speed_check_gpucprob ALL SAME with the graph. CPU unit tests pass (7 of 7, one new for the argument packing); CPU path same bytes as v17 (16 games, f6d45021111b). Flight: v18 with the graph 31.75 and 32.14 s against v17 31.30 to 32.00 s: flat, as the step bench said. Kept behind the flag, not proposed.
The card time of the chance layer is now value 51%, insert 20%, combine 13%, the bucket order 11%. The value kernel is the only large step left.

### Fewer values (prediction written 2026-11-20 08:50, before the measurement)
What a request already does: the hash table merges equal leaves across the games and subtrees of a request (444,725 references, 213,024 distinct at 22:47 on 2026-11-19). Up to symmetry, 0.9908 of the distinct leaves of a request remain (CPU count on the 24 dumped node lists, crate2 valorder_bench xreq). Merging symmetric leaves would save under 1% of the value step, and their values are float sums in symmetry order, so they differ in the last bit: dead twice.
Open: leaves repeated across consecutive requests, which a value cache on the card could skip (each leaf's value is its own, so a cache keeps the bytes). The old dump holds every 40th request, where 0.21% of the leaves repeat. net/luck_v17d dumps consecutive requests (G2048_NODEDUMPEVERY=1, G2048_NODEDUMPMAX), and xreq counts, for each request, the leaves seen in the W requests before it. Prediction: under 3% even at W = 64, because a worker's next request is the next search step of the same games, whose leaves lie two plies deeper. If it stays under 5%, a cross-request cache is not worth building (at most 5% of the value step, which is half the chance layer).
v17 checks: speed_check_gpucprob ALL SAME (08:31, net/check24.log), full player SAME on 32 games (11:33, net/check25.log). Swapped live by rename (src/fastgpu.rs = fastgpu_v17.rs: per worker at most ceil(games / workers) games); target_speed rebuilt.
Measured 11:33 (slot of 11:28 to 11:38): v17 full player SAME on 32 games (CPU 202.9 s, flight 35.8 s); with the gpucprob ALL SAME of 08:31, v17 was swapped live at 11:33:04 by net/gap25.sh, target_speed rebuilt. A dump of 300 consecutive requests (net/nodes_seq.dump, 61 MB, 64 games at rung 3, net/luck_v17d), counted on the CPU by xreq from request 32 on (85.1 M leaves, 329,270 distinct a request): up to symmetry 0.9933 remain. Seen in the W requests before: W = 1 0.0044, 2 0.0463, 4 0.1189, 8 0.1281, 16 0.1315, 32 0.1348, 64 0.1364, 256 0.1376. My prediction (under 3% at W = 64) was wrong: 13% of a request's leaves were leaves of one of the 16 requests before it, almost all within 4 (the requests of the same worker, one step earlier, are 4 apart with 4 workers). Bound of a value cache on the card over the last 4 requests (about 1.3 M entries, 16 MB with the values): 12% of the value step, about 6% of the chance layer's card time, minus the cost of a second probe for every new leaf.

### Value cache across requests, v19 candidate (prediction written 2026-11-20 11:36, before the measurement; first written as 11:50 by mistake)
Form: the hash table (keys and values) of each request is kept for the next 4 requests instead of being zeroed (5 tables in rotation). After the insert, ch_lookup (crate2 kernels/valbench.cu) looks for every new leaf of the request in the 4 old tables, newest first; a hit copies the value (the value of a leaf is its own, so the bits are the same), a miss goes to the miss list, and the bucket order and the value kernel take only the misses. The old tables are only read, so there is no race. Cost: up to 4 probes per new leaf (a few random 8-byte reads against 64 table reads), and no zeroing beyond what is done now.
Card memory: on the 300-request dump the tables reach 2^22 slots (32 MB of keys, 16 MB of values), so the 5 kept tables take 240 MB at most. The flight itself already holds about 6.05 GB (5.9 GB of weights), so the flight does not fit beside the trainer's 5.2 GB on the 8 GB card with or without the cache: the cache adds 4% to the flight's footprint and changes nothing about where it can run.
Bench (valorder_bench cache on net/nodes_seq.dump, the 300 consecutive requests, both chains timed whole, best of 3, the combine output compared node by node in every request). Prediction: 11 to 12% of new leaves found (xreq said 11.9% at W = 4), chance layer 0.93 to 0.97 of the plain chain (the value kernel is 51% of it and drops by less than its share of leaves, because the hits share table rows with the leaves left; the lookup costs 1 to 2%). The coordinator's bar for a live check is 0.97 or better.
Measured 11:38 (slot of 11:38 to 11:44, the networks agent's): 292 requests counted, 326,843 new leaves a request, 0.1199 found in the last 4 tables (as xreq said). Chance layer: plain 0.7837 ms a request, with the cache 1.2834 ms (1.638), same bits node by node in every request. The prediction (0.93 to 0.97) was wrong by far: the lookup costs about 0.5 ms a request, since every miss reads up to 4 tables of 48 MB at random, one after the other, and those reads miss the L2. Dead as built. Even a lookup at no cost would save at most 6% of the layer (12% of the value step), so a cheaper form (one shared table, probes in parallel) could not clear the 3% bar by much: not pursued.

### The whole player by part (2026-11-20, 11:40 to 12:00, CPU path)
Profile (perf record -F 299, flat, the full-player check's command: 32 games of the 16384 pool, seed 31, PLAYER_FLIGHT=0, net/prof1.sh): 188.1 s wall, 651.6 s user. Samples: the search (Search::flast, fchance, fbest) 93.8%, the kernel 4.0%, the rest 2.2% (luck's game loop with the table, frame and envelope look-ups 0.66%, building the exact tables' line tables 0.22%, frame normalisation 0.15%). So the look-ups of the exact tables, frames and envelope table cost about 5 CPU seconds in 32 games; the luck2 hand-off is inside the search. The part that is not search is the start-up: the main thread alone loads everything before the first game.
Start-up by step (net/luck_startlog, a copy of luck with time stamps, 1 game, twice): pool, networks (mapped, read later), fold and frames 0.06 s; envelope table (2.03 GB read and a check of all 226 M records on one thread) 2.86 then 2.40 s; the six exact tables 5.17 then 2.05 s; the relabelled table st11j 1.11 then 0.40 s. Games start at 9.19 s (cold page cache) and 4.91 s (warm). With the flight's card start (about 1 s), that is 6 to 10 s of the 35.8 s of a 32-game flight run: the largest part that is not the value kernel.
Change to test: read the envelope table and the seven exact tables on their own threads from the start of main, and join each where it was built before (crate2 src/bin/luck.rs). Each is a pure function of its files, so the bytes stay. Prediction: start-up 1.6 to 2.8 s warm (the envelope table alone is 2.4 s, the tables overlap it), 3 to 5 s cold; a 32-game flight run 2.3 to 3.5 s shorter warm (7 to 10%). For a run of 1,000 games on the flight the gain is under 1%.
Result (12:00 to 12:12, 1 game, warm cache, 2 cores of the planner, alternated): the threaded start-up (net/luck_startpar) gives games at 3.04 and 3.28 s against 4.65 and 4.66 s for the plain one. That is 1.4 to 1.6 s saved, below the prediction of 2.3 to 3.5 s: the prediction is wrong. The envelope table stays the critical path and gets slower on its thread (2.26 alone, 3.0 to 3.4 beside the tables), because the tables and the envelope read share the job's 4 threads and the memory. Same bytes: 1 game, and 32 games equal to prof1.out (the v17 luck).
Second change: the envelope check on 8 threads and the layer starts by one binary search per layer (net/luck_startpar2; the starts are equal to the old loop's on keep_env30656.pol, checked by src/bin/envstbench.rs: the old loop alone is 1.62 s, the search 0.006 s). Games at 3.62 and 3.17 s against 3.38 and 3.45 for startpar: flat, same bytes on 32 games. On 4 threads the check is not what holds the envelope thread; the 2.03 GB read into a fresh Vec (page faults and copy) is the suspect, measured next against a mapped file.
Read against map (src/bin/envreadbench.rs, 1 core, warm cache, twice): std::fs::read of the 2.03 GB file 1.65 and 1.03 s; mmap with MAP_POPULATE 0.16 and 0.09 s; the record check after either is 2.3 s on one thread. So the envelope thread is read 1 to 1.6 s plus check 1.6 to 2.3 s, and the check only gains on threads when the job has free threads. Next: the mapped file with the check on 8 slices (prediction: envelope 0.5 to 1.0 s when 8 threads are free, start-up 1.3 to 2.0 s warm, bound by the seven tables at 1.06 s on 7 threads; on the job's 4 threads 2.0 to 2.6 s).
Mapped envelope file plus the threaded check (net/luck_startpar3, 12:30 to 12:45, alternated with startpar2 on a full machine): games at 3.48 and 2.59 s against 4.01 and 3.35 s for startpar2. The envelope thread is now 2.1 to 2.6 s and the exact tables (2.6 to 3.5 s beside it on the job's 4 threads) are the critical path. Against the plain start-up (4.65 s warm at 12:00) that is 1.2 to 2.1 s saved. Same bytes: 1 game, and 32 games equal to prof1.out. The prediction (1.3 to 2.0 s on free threads, 2.0 to 2.6 s on 4 threads) holds for the second run only.
Proposed as runs/speed_apply_startpar.py (applies to the live src/bin/luck.rs of 12:40, with --tfreeze, and was built there; the 32-game check of that build is queued as speed_check9). It only matters for short runs: about 1.5 s of a 32-game flight run (4%), under 0.2% of a 1,000-game run.
Side note: the 32-game CPU runs took 188, 222, 234 and 263 s wall (651 to 1013 s user) as the machine filled with f94 jobs. Same bytes each time, so the extra user time is memory contention from the neighbours, not the change.

### The search inside the whole player (prediction written 2026-11-20 12:55, before the measurement)
The search is 93.8% of the CPU samples, and Search::flast alone is 90.6%: the batch of leaf values (64 reads in the 5.9 GB network per value) under a chance node of depth 1. 2 MiB pages, fat LTO, PGO, table sizes and alpha pruning are already dead (Dead ideas). What is not yet split is who asks for the values. Per move the player runs the move search (ply 4 with the depth rule, cprob 0.05) and then the luck block: prepare_after and state_vp on every new tile of the chosen afterstate at depth ply - 2, plus the --luck2 batch (x19x at 1-ply). Prediction: the luck block asks for 10 to 30% of the leaf values (most of its leaves are already in the leaf table from the move search), and the --luck2 batch is under 2% of the thread time. If the luck block is above 20%, the next step is to make it reuse the move search's chance values exactly. Measured by net/luck_luckcount (leaf and time counters around the block, same bytes required) and net/prof2.data (perf with source lines).
Source lines (net/prof2.data: crate2 luck with line tables, 32 games, same bytes as prof1.out; 283,060 samples in the binary; line numbers of crate2, whose src/net.rs equals the live one for these lines):
| part | share of the samples | lines |
|---|---|---|
| the 64 indices of a leaf, their store and the prefetch issue (Net::v_batch_k) | 24.3% | net.rs 481 |
| the 64 reads of the weights and their sum | 21.7% | net.rs 483 |
| the symmetries and the 6-cell indices (syms, idx8, transpose, flips) | 15.6% | net.rs 43 to 68 |
| the leaves of a chance node: moves after each new tile (mv4) and the leaf table probe | 15.7% | search.rs flast, board.rs |
| other | 22.7% | spread, none above 1.6% |
Counters on 8 games (perf stat, user only): 1.04e12 cycles, 0.93e12 instructions (0.89 per cycle), 3.2e10 weight reads (494 M values times 64), 1.46e10 L1 misses (46% of the reads), 1.15e10 last-level misses (36% of the reads), 0.76e10 first-level TLB misses. So 54% of the reads hit L1 (the hot weights after --fold), and a third go to memory. The prefetch line (481) is the top line because the issue stalls when the miss buffers are full: the kernel is bound by misses in flight, not by instructions. Fewer instructions in the index math (15.6%) would give little for that reason. The sure lever on the CPU is fewer values.
The luck block (net/luck_luckcount, 32 games, same bytes as prof1.out): 451,205 leaf values per game of 61,867,864 (0.73%), 9.1 s of 1,040 s of thread time; the --luck2 batch another 9.1 s (0.9%). The prediction (10 to 30%) is wrong: the block reads the move search's tables almost entirely, as the comment on state_v says. So 98% of the values are asked by the move search itself.
The patched live sources (runs/speed_apply_startpar.py on the src/bin/luck.rs of 12:40, with --tfreeze) give the same bytes as prof1.out on 32 games (speed_check9, 13:08).

### The value batch with prefetch one chunk ahead (prediction written 2026-11-20 13:15, before the measurement)
Net::v_batch_k works in chunks of 16 boards: it computes and prefetches the 1,024 indices of a chunk, then sums the same chunk at once, so the first reads of the sum wait for misses issued a few hundred cycles before. The change: compute and prefetch chunk k + 1 before the sum of chunk k (two index buffers), and the last chunk of a batch as now. The sum of each value keeps its order (q = 0 to 63), so the bytes stay. It is a change in src/net.rs (not mine), so it goes as an apply script after a bench of the search alone (src/bin/hugebench.rs style, the two forms alternated in one job on the CPU path). Prediction: 3 to 8% less time in the search, because about half of the reads hit L1 and the batches under a chance node are short (most have 1 to 3 chunks, so the last chunk keeps its wait). Under 3% closes it as dead.
Result (src/bin/vbpipe.rs in crate2, 13:30, 2 cores, 256 games of the 16384 pool, 200 moves, the player's search: --fold, cprob 0.05, ply 4 at one empty cell or none, search tables cleared before each round, the two forms alternated over 10 rounds): as now 8,022, 7,936, 8,060, 7,903, 7,965 moves per second (mean 7,977); prefetch one chunk ahead 7,902, 7,981, 7,990, 7,969, 7,785 (mean 7,925). Same checksum of the boards played in all 10 rounds. Flat to 0.7% slower: dead, under the 3% bar. The prediction (3 to 8%) is wrong. The batches under a chance node are too short for a second chunk to hide anything, and the miss buffers are already full while one chunk is in flight.
Applied (13:14:49, coordinator's order, journal line 13:15 to the techniques agent first): runs/speed_apply_startpar.py on the live src/bin/luck.rs, written to a side file, compared with the tested version, then moved into place. target_speed/release/luck was rebuilt from the live tree. The same-bytes check on the live build (speed_check10, 32 games of the whole player on the CPU path) gives the same bytes as prof1.out (414 s wall on a full machine). The player's pinned binary (player.conf BIN) has the change only once it is rebuilt from the live tree.

### 2 MiB pages on the weights again, shared and private (prediction written 2026-11-20 13:55, before the measurement)
Asked by the coordinator. Counts first (perf stat, 8 games of the whole player, CPU path): 15.3 first-level dTLB load misses per value (64 reads), 29.6 L1 misses per value. The setting /sys/kernel/mm/transparent_hugepage/enabled reads "always [madvise] never" (read only, nothing changed); shmem_enabled reads "never". The weights are the shared copy shared/j11_ema_f94.bin.*.fold7 on ext4, mapped MAP_PRIVATE, with MADV_NOHUGEPAGE (advise_small). G2048_NETHUGE=1 already switches every load to MADV_HUGEPAGE, and G2048_NETSHARE=0 gives the private copy, so no code is needed.
Test: src/bin/vbpipe.rs with the pipe form off (the player's search, --fold, cprob 0.05, 256 games of 200 moves, 3 rounds per process, the first dropped), four processes alternated twice: shared 4 KiB, shared with MADV_HUGEPAGE, private 4 KiB, private with MADV_HUGEPAGE; smaps_rollup after the load gives the 2 MiB pages actually mapped (AnonHugePages, FilePmdMapped).
Prediction: shared with MADV_HUGEPAGE gets few or no 2 MiB pages (ext4 page cache of a private file mapping; read-only file THP needs khugepaged and an executable mapping on most kernels), so flat within 2%. Private with MADV_HUGEPAGE gets most of its 5.9 GB on 2 MiB pages if the free lists allow, and is flat within 5% of private 4 KiB, as measured on 2026-11-18 with --fold (fewer page walks, more lines from memory). Neither reaches 3%, so no change of system settings is proposed unless the measurement says otherwise.
Result, shared (speed_huge2s, 14:00, two passes alternated, rounds 1 and 2 of each process): shared 4 KiB 8,230, 8,186, 7,875, 8,250 moves per second (mean 8,135); shared with MADV_HUGEPAGE 8,013, 8,017, 8,338, 8,357 (mean 8,181). Same checksum in all 12 rounds. smaps_rollup shows FilePmdMapped 0 kB and AnonHugePages 0 kB in both modes: the kernel maps no 2 MiB page on the shared file mapping, so the advice does nothing and the 0.6% difference is noise. Prediction right. The resident set after the rounds is 380 MB of the 5.9 GB: these games from the 16384 pool touch only that much of the network.

### The freeze of technique T1 on the flight (2026-11-20 14:00 to; crate5 = live tree + src/fastgpu.rs and kernels/fastleaf.cu changes)
The form (techniques agent, 14:00): positional ply 5, --plyempty 0:6,1:6,2:6 --cprob 0.05 --fold --tfreeze 7:4:0:4:99999999:128. On the CPU the freeze is search::FREEZE (a thread-local luck sets per board to move) read by Search::with_ctx, which empties its chance table when it changes; fbest_fz and flast_g::<true> keep only the moves that move no frozen cell or earn 256 or more (all legal moves when none is kept).
The flight version, in my files only:
- GS (the game's search in flight) reads FREEZE at each public call and empties its tables (t1, t2, the 3-ply record) when it changed; fbest and the collection of the nodes in ensure keep only the moves the freeze keeps; the 3-ply record (root3) is used only without a freeze.
- A request carries (node, freeze word) pairs (kind 2): the frozen cells in bits 0 to 15, the reward floor in bits 32 to 63. Flight::run and par_games send kind 2; the server serves kinds 1 and 2 in one chain; kernels/fastleaf.cu ch_insert_cz is ch_insert_c with the freeze (a dropped move is written as an illegal one, so ch_combine_p takes the maximum over the kept moves, as flast_g).
- co_request saves the game's FREEZE before the switch and restores it after: the games of a worker share one thread, and luck sets the freeze once per board.
- G2048_FAKEGPU=1: no card; a thread answers each request with Search::after_v(node, 2, 1) under the node's freeze (the CPU's own flast_g). It checks the whole flight on the CPU except the kernel.
Checks: (1) CPU path of the build against the first 32 games of the techniques agent's fzlo5_s7.out (31744 pool, seed 7); (2) the same with --gpuflight 256 and G2048_FAKEGPU=1; (3) the card in a slot, the same 32 games; (4) the card on 32 games from an empty board, seed 3, with the final form, against the techniques agent's ref32_fzrel5.out; (5) the full-player check (speed_check_luck.sh) without a freeze, so nothing else changed.
Prediction (speed): the freeze leaves 0.22 of the leaves, but the tree walk and the requests on the CPU shrink less. The final form on the flight runs 3 to 5 times faster than on the CPU path (the plain player is 5.7 times), so the 4-hour empty-board reading takes 50 to 80 minutes on 2 cores and the card.
The private part of the 2 MiB page test is dropped on the coordinator's word (14:11): it was measured flat with --fold on 2026-11-18. Closed: the shared mapping gets no 2 MiB pages, the private copy gains nothing.
(1) CPU path of the build (14:12): same bytes as the first 32 games of fzlo5_s7.out (3.5 s wall). (2) --gpuflight 256 with G2048_FAKEGPU=1: same bytes (15.7 s wall, 3,595 requests of 2,444 nodes; 379.8 frozen boards per game, so the freeze was exercised). The plumbing (pairs, the server's kinds, GS filters and table emptying, the freeze kept across switches) is right; the kernel ch_insert_cz waits for the card slot (third in the queue).
Card checks in the slot of 14:31 to 14:51 (net/slot_fz.sh, net/luck_fzflight_fake without G2048_FAKEGPU, 2 cores and the card):
- 32 games of the 31744 pool, fzlo5 flags: same bytes as the first 32 games of fzlo5_s7.out (13.3 s wall).
- the whole player without a freeze, --gpuflight 256 from player.conf: same bytes as prof1.out (32.9 s wall). Nothing else changed.
- 32 games from an empty board, seed 3, the form of 14:00 (ply 5, --plyempty 0:6,1:6,2:6, --tfreeze 7:4:0:4:99999999:128): same bytes as the techniques agent's ref32_fzrel5.out (md5 79241366...), 66.6 s wall, 145.5 s user. The CPU path of that form costs 102.7 s a game per core (techniques agent), 3,286 core seconds for 32 games; the flight took 133 core seconds plus the card: 25 times less core time. My prediction (3 to 5 times) was wrong by far: the freeze cuts the leaves that the card serves well, and the tree walk on the CPU is small at these depths.
Second binary (net/luck_fzflight2, the live luck.rs of 14:20 with --tfplus), same slot, 14:37 to 14:43: --tfplus 1 form (ply 4, --plyempty 0:5,1:5,2:5, --cprob 0.05, --tfreeze 7:4:0:4:99999999:128, 32 games of the 31744 pool, seed 7): the card gives the same bytes as the CPU path (5.6 s against 3.1 s wall: these games are short and the card start dominates). fzlo5 check and the whole player without a freeze: same bytes again. The v20 candidate is $S/fastgpu_v20.rs and fastleaf_v20.cu (scratch); it goes live only on the coordinator's word.
LIVE (14:44:44, coordinator's word): src/fastgpu.rs and kernels/fastleaf.cu are v20 by mv; the live src equals the tested crate5 tree; target_speed/release/luck rebuilt (md5 in JOURNAL.md 14:46). No flight job was running at the swap.
The techniques agent's flight runs (14:50): 1,000 games from an empty board, seed 3, ply 4, --plyempty 0:5,1:5,2:5 --cprob 0.05 --fold --gpuflight 256, arms fbase (nothing more), ffz (--tfreeze 7:4:0:4:99999999:128), ffzp1 (the same with --tfplus 1); then the best arm and its base at seed 4. No --tend, --tprep, frames, tables or squeeze tables, so every search goes through the flight. Check: CPU references of the three arms on 32 games (speed_fjref, no card) against the first 32 lines of the flight outputs when they land.
CPU references (speed_fjref, 15:10, 32 games from an empty board, seed 3, 2 cores): fbase 402 s wall, 1,549 s user, 126.8 M values a game; ffz 427 s, 1,666 s, 117.8 M (the chain frozen on 1,438 boards a game); ffzp1 403 s, 1,585 s, 116.8 M (1,392 boards). From an empty board the freeze cuts only 7% of the values: it applies on a small part of the game (from a finished chain of 4 tiles of 128 and more, not within 128 of a carry).
fbase_s3 on the flight (the techniques agent's run, 1,000 games): its first 32 games give the same bytes as the CPU reference. 862 s wall and 2,211 s user for 1,000 games, against about 12,560 s wall and 48,400 s user on the CPU path at the same 2 cores (from the 32-game reference): 14.6 times the wall, 22 times less CPU.
A bug of the log only: the flight's "GPU busy" can print nonsense (4.9e9 s in fbase_s3.log). par_games adds tsc() - tg as u64; a worker that moves to a core whose counter is behind makes it wrap. Bytes are not touched. Fix for the next version: saturating_sub (not now: target_speed must not change during the techniques agent's slot).
ffz_s3 and ffzp1_s3 on the flight (1,000 games each, 15:10 to 15:40): their first 32 games give the same bytes as the CPU references. 890 and 928 s wall, 2,077 and 2,218 s user. All three seed-3 arms of the techniques agent ran on the flight with checked bytes, about 15 minutes each against about 3.5 hours each on the CPU path at the same cores.

## Rollout studies on the flight (2026-11-20 15:55)

The techniques agent's rollout studies need no new code on the flight. Its luck command plus --gpuflight 256 (declared --gpu 6800) runs them, because --pool, --pafter, --pstop and --fold all go through the same game closure in par_games.
Same bytes, first 64 games, binary tech_luck6: entry rollouts (tech_epool0.bin, seed 13) CPU = flight with the CPU stand-in; loss rollouts (tech_rpool2.bin, seed 17, --pafter --pstop 512) CPU = stand-in = the real card (the first 64 lines of roll2.out, 68,448 games in 644 s wall).
Rate: roll2 on the flight 107 games/s; an entry-rollout CPU job (1 core, 2 threads) about 7 games/s, so the 51,776-game entry study is about 3 jobs of 42 min on the CPU against about 10 min on the flight.
Script: scratchpad speed/net/rollchk.sh.

## v21: the busy counter (2026-11-20)

fastgpu v21 changes only the log: tsc() - tg becomes tsc().saturating_sub(tg) in par_games and Flight::run, and the same for the time since the card was ready. No value code changed. Built in scratch (net/luck_v21). Its same-bytes check against prof1.out (net/v21check.sh) is queued, and it goes live by mv only in a gap with no flight job.
v21 result (16:02): same bytes as prof1.out (whole player, 32 games, CPU stand-in, 716 s wall). But the log still reads "GPU busy 10369.8 s" of 712.8 s, so the wrap was not the cause and v21 does not fix the line. The counter sums the eval waits of all worker threads, and those waits overlap. The right counter is the server's own time in the chain. v21 stays out of the live tree.

## T6 on the flight: plan (2026-11-20 16:05, not built)

T6 adds a steering-key bonus (search::steer_key) at the look-ahead leaves. The CPU form has not landed yet. Only steer_key is in search.rs (16:06). The build waits for the techniques agent's value-bin check or T5 to show that the key carries information.
Where the bonus goes: on the flight the host sees only combined chance-node values, so the bonus must go on the card, between the leaf value and the spawn combine. Plan: a device copy of steer_key (16-cell scans, about 100 integer operations against 64 weight reads per value, cost predicted under 2% of the kernel), applied in the epilogue of ch_value_p before ch_combine_p, gated by a weight W sent with the chunk (W = 0: the old kernel, the same bytes).
Same bytes: the order of operations follows the CPU line exactly, with the floor (G2048_LEAFMIN) before or after the bonus as the CPU does it, and __fmul_rn / __fadd_rn so nvcc does not fuse a multiply-add the CPU does not fuse. Any host-side leaf values in GS (root and ensure paths) take the same bonus.
If the bonus depends on the root (for example a window under the next carry), the window goes in the per-node word as the freeze does (v20), and GS clears t1, t2 and m3 when it changes. If it depends only on the afterstate, the caches stay valid.
Check: 32 games CPU = CPU stand-in = card with T6 on, and prof1.out with it off.
T6 closed (16:07): the techniques agent's value-bin check came out flat (key 2 minus key 0-1 inside 5 bins of the search value +0.1 +- 0.4, inside 10 bins -0.2 +- 0.4). The leaf bonus was taken back out of search.rs, so the flight form is not built. The plan above stays on file. The CPU form had been a pure function of the leaf afterstate, applied after the LEAFMIN floor at every fast-path leaf.

## Where the flight's time goes now, and the levers left (2026-11-20 16:10)

Measured points:
- The whole player check (32 games, 2 cores): 35.8 s on the flight (v17, 11:33), of which about 3 s is start-up after startpar and about 1 s the card start. The rest is play.
- The card's own chain at rung 3 (v17 step bench): value kernel 51%, insert 20%, combine 13%, bucket order 11%, launch gaps 5%. The value kernel's known forms are all measured (orders, block sizes, regrouping, the cache across requests). See the sections above.
- A live 1,000-game flight job of the networks agent (luck_v20, 2 cores, 4 threads, 16:09): the card is in use 43% of the time (20 samples of nvidia-smi, SM at 2475 MHz), and the job uses 268% of its 400% of threads. The techniques agent's fbase_s3: 235,838 requests in 857 s, 3.6 ms a request.
- So in long runs the card is idle more than half the time, and the CPU side is idle a third of it. The two shares add to 1.1. That means the CPU work and the card work run one after the other, not side by side. The cause is in par_games: each worker runs all its games to their next request, sends one request, and blocks until the reply. The server merges every request already waiting, so the workers fall into step. They all wait together, then all compute together.

The three largest levers, with predicted sizes:
1. Two groups of games per worker, in turn (pipelining). The worker sends group A's request, plays group B while A is on the card, then takes A's reply and sends B's. Which values a game gets is unchanged, so the bytes stay the same. Bound: the lap falls from c + g to max(c, g), at most 1.5 times with the shares above. Prediction: 1.2 to 1.4 times the games per hour for 1,000-game runs on 2 cores, and less for the 32-game check, because its 32 games split into small groups. Odds 60%.
2. The feed's hash tables. On the feeding side, std HashMap is 20% of the CPU and the tree walk above the depth-1 nodes is 33% (perf of 2026-11-19). Fixed open-addressing tables like the fast path's: CPU side 10 to 20% faster. That is 5 to 12% of wall, but only once lever 1 has made the CPU side the limit. Odds 50%.
3. The value kernel, half of the card's time, through an L2 set-aside of the hottest weight rows. The card is not the limit now, so this gives 0 to 5% of wall until lever 1 lands, and the value kernel 0 to 20% after. Odds 25%. GeForce support for the set-aside is not checked.
Pick: lever 1. It is the largest, it is in my own file (src/fastgpu.rs) only, and it needs no new kernel. The busy counter is fixed in the same version: it times the server's own work.
v22 check (16:27): the whole player, 32 games, CPU stand-in: same bytes as prof1.out (769 s wall). The new busy line reads "the server busy 763.5 s" of 763.7 s, which is plausible here because the one-thread stand-in is the limit. The card timing (net/pipe_slot.sh, v20 against v22, 256 games of rung 3) waits for a slot.
v22b check (17:49): same bytes as prof1.out on the CPU stand-in (690 s). v22b = v22 rebuilt on the live luck.rs with --form and --blockstat (md5 eb145a8b385f).
v22 on the card (18:28, slot of 18:19 to 18:29). Full player, 32 games: same bytes as prof1.out, 32.7 s wall (v17 was 35.8 s). Rung 3 at --cprob 0.05, 256 games of the pool, seed 3, alternated, same bytes in all four (3b1d58d58fc0): v20 116.4 and 124.4 s, v22 113.6 and 114.5 s. That is 5.3% less wall, and user time is 13% higher (331 against 288 to 302 s). The prediction (1.2 to 1.4 times) was wrong on this bench: the server is busy 99 of 112 s (88%), so here the card was already the limit, and v22's requests are half the size (28,500 nodes against 57,000). The 43% card use was measured on the networks agent's job, which has more CPU work per value. Its gain must be read on such a job. Installed as $M/bin/luck_v22 (md5 eb145a8b385f, new file); BIN in runs/player.conf re-pinned; luck_v20 stays for running chains.

## Rung 4 check of v23 and v22 into the live tree (2026-11-21 13:41)
luck_v23 = the live tree of 13:15 (luck.rs c858ded92709, search.rs a4a9d1136ce8) + flight v22. Whole player at rung 4 (runs/player.conf of today), 32 games of the 16384 pool, seed 31: CPU path 282 s wall (output md5 88a7752930f2); the flight with the CPU stand-in 763 s, same bytes; player.sh with the pinned BIN (luck_v22) on the CPU path 289 s, same bytes. The card check and G2048_PIPE 1 against 2 at rung 4 wait for a slot (runs/sched/slot_r4.sh, job speed_1121_131714_2079808).
src/fastgpu.rs replaced by the checked v22 source at 13:41 (mv, md5 ff9d9cce3580). Before, the live file was v20, so the builds luck_v22g, g2, m and u lacked v22's flight loop.
v23 on the card at rung 4 (slot 14:09 to 14:15, recorded 14:16): whole player, 32 games, seed 31: same bytes as the CPU path (32.6 s). 100 games of the 16384 pool, seed 7, alternated, same bytes in all four (d7064bb7dc56): G2048_PIPE=1 (the old loop) 82.13 and 83.42 s, 1.21 games/s; G2048_PIPE=2 73.15 and 76.46 s, 1.34 games/s. That is 10.7% more games per second (wall includes about 5 s of start-up). The prediction (3 to 8%) was a little low. The server is busy 71 to 74% of the time with pipe 1, and 89% with pipe 2. So at rung 4 the card is now the limit, and the next lever is on the card side.

## The card side at rung 4: games in flight (prediction written 2026-11-21 14:21, before the measurement)
Facts: at rung 4 the server is busy 89% with G2048_PIPE=2, so the card sets the pace. The value kernel is half of the card's chain, and its known forms are measured (sections above). It is bound by L2 misses: the trainer's note in td.cu says that issuing the 64 loads early changes nothing. Its time per leaf depends on how many leaves of a request share table rows after the centre sort. A 100-game run from the 16384 pool has only 100 games in flight, because each game lasts about 70 s and all start together. A long run has 256.
Step: more games in flight, so the requests are larger and share more rows. That is FLIGHT 512 against 256, same bytes (which values a game gets does not depend on the flight size), 1,024 games of the 16384 pool at rung 4, wall time over the whole run (net/r4flight.sh, the conf copy net/player_f512.conf).
Prediction: 512 gives +4 to +12% games per second (per-leaf value time falls with the request size, and fixed costs per request are shared), odds 55%. If it gains, 1024 next.

## Value kernel plan (2026-11-21 15:00, CPU proxy measured, card bench queued)
CPU proxy (crate5 src/bin/mergeproxy.rs, net/mproxy.sh, on the saved node dump: rung 3, 24 requests of 23,326 nodes, 275,482 distinct leaves each): 10.65 distinct 32-byte sectors per warp load (32 lanes), so about 21 sector reads per leaf of its 64 loads. A simulated 24 MiB L2 (16-way, sector LRU, kept warm across requests) fetches 2.80 sectors per leaf from memory, an 87% hit rate. Merging 2 and 4 requests into one: 2.72 and 2.57 sectors per leaf (-3% and -8%). Leaves per node stay at 11.8, so merged requests share no leaves. So more games in flight cut memory traffic per leaf only a little, and I lower the FLIGHT 512 prediction to +2 to +6%.
What bounds the kernel: 275,482 leaves times 90 bytes from memory is 25 MB a request, about 0.09 ms at 272 GB/s, against 0.395 ms measured. So it is not memory bandwidth. The 5.9 M sector reads a request in 0.395 ms are 0.48 TB/s from L2, which is below what the L2 can deliver. So it is the latency of misses in flight: 37 to 40 registers per thread leave room for only a few of the 64 loads to be outstanding.
Step 1: early-load forms (crate2 kernels/valbench.cu vb_mlp4/6/8/12: all 64 loads into registers before the first add, the same adds in the same order, so the same bits; launch bounds trade warps for registers; vb_lb8 = the live code with bounds only). Prediction: the best form takes 0.75 to 0.95 of the live value kernel, odds 40%. The trainer's note in td.cu ("issuing the 8 x NP loads before the first use changes nothing", 2026-11-11) is the reason for the low odds. On the whole player that is at most about 0.5 x (5 to 25%), so 2 to 12% of card time. Runs first in the flight slot (net/r4flight.sh).
Results (slot 15:15 to 15:39, recorded 15:40):
- Early-load value kernels are dead. On 24 dumped requests, all forms gave the same bits and all were slower. Live ch_value_p (48 registers, 16 bytes of spill): 0.385 ms a request. Early loads with 4, 6, 8 and 12 blocks per SM: 1.07, 1.13, 1.35 and 2.86 times the live time (128 to 40 registers, 128 to 576 bytes of spill). The live code with only the 8-block bound: 1.09. The prediction (0.75 to 0.95) was wrong, and it agrees with the trainer's note: the loads in flight are not what holds the kernel back.
- FLIGHT 512 is dead. Rung 4 whole player, 1,024 games of the 16384 pool, seed 7, same bytes in both (ec34b7413f17): FLIGHT 256 took 707.4 s (1.45 games/s) and FLIGHT 512 took 728.1 s (1.41 games/s), 2.9% slower, one run each. The server was busy 92% in both. The prediction (+2 to +6%) was wrong.
- So the card's chain is near its floor for the same bytes, with every known value-kernel form and the request size measured. The lever left is to give the card less work. The CPU side can value a share of the depth-1 nodes itself: Search::after_v gives the same bits as the card, which is why the CPU stand-in matches.

## Rung 4 chain stages and the table-decided moves (predictions written 2026-11-21 15:42, before the measurement)
(1) Chain stages at rung 4 (net/r4dump.sh, card): a node dump of 100 whole-player games (every 40th request, 24 requests), then the step bench on it. Prediction, as shares of the summed steps: value 45 to 55%, insert 15 to 25%, combine 10 to 15%, sort 8 to 12%, the rest under 10%, much as at rung 3. If so, no single stage besides the value kernel holds more than a quarter, and fusing insert and combine is worth at most 10% of card time.
(2) Table-decided moves (net/tabc.sh, CPU path, a counter in scratch luck, same bytes required). luck.rs already skips the move search when a table or frame decides (pm is Some: choose_v is not called). What still runs is the luck block (prepare_after and the values of every new tile of the chosen afterstate), plus any scores() the enabled options ask for. Prediction: 10 to 25% of all leaf values are spent on table-decided moves, nearly all in the luck block. That block costs about one move's chance node, against the full search of a search move.
Result (1), slot 15:44 to 15:49, recorded 15:50. The dump run (100 games, luck_v23, G2048_NODEDUMP) gave the same bytes as the player. 24 dumped server laps of 50,583 nodes each. Steps, each synchronised alone, ms a lap: zero table 0.030, empty-cell list 0.026, insert 0.382, histogram 0.079, scan 0.015, scatter 0.064, value 0.921, combine 0.205. Summed 1.721 ms; the chain without waits 1.684 ms; the histogram counted inside the insert 1.683 ms (1.000). So the shares are value 53.5%, insert 22.2%, combine 11.9%, sort 9.2%, the rest 3.2%. The prediction held in every band. Fusing insert and combine can win at most their 34%, and only a part of that.

## Star1 cut count at rung 4 (for the Lean agent, recorded 2026-11-21 16:25)
A counter in a scratch crate (crate6: search.rs cutc, net/cutc.sh), whole player at rung 4, 100 games of the 16384 pool, seed 7, CPU path. Both passes gave the same bytes as the player. The cut applies at max nodes inside the tree only. The root is excluded because --tbx and the masked tables read the scores of every move.
- Sound bound U = j (ts + 4j) + vmax, where vmax = 8 x the sum of the pattern maxima, the largest over the 11 stages: vmax = 3.04e7, against a largest M actually seen of 5.3e5. The cut skips nothing: 0 of 611 M pairs at depth 2 and above, and 0 of 5.46 G pairs at depth 1.
- Oracle bound (the largest M seen per child depth, not sound): 7.0% of the pairs at depth 2 and above, 5.1% at depth 1, and 12.3% of the new leaf values. That is an upper bound, because the counter still stores the skipped nodes in the table.
- The prediction (under 1% sound, under 5% oracle) held for the sound bound and was low for the oracle. The sound bound saves under 5%, so the line stops: no proof and no code. On the flight the cut would also need round trips, because the card values the depth-1 nodes in bulk.

## Table-decided moves at rung 4 (recorded 2026-11-21 16:58)
Count (scratch luck with counters, net/tabc.sh, rung 4, 100 games of the 16384 pool, seed 7, CPU path, same bytes as the player): 385,277 table-decided moves and 345,948 search moves. Leaf values: deciding a table move 4.94 G, deciding a search move 3.44 G, the luck block after a table move 2.6 M, after a search move 86.8 M. So 58.3% of all leaf values are spent deciding table moves (12,832 per table move against 10,202 per search move), almost all in the masked tables' full search. The luck block is under 1.1%. My prediction (10 to 25%, mostly the luck block) was wrong: the masked tables search every board they advise (networks agent, 15:5x).
Masked-table searches by the number of allowed legal moves: 1 allowed on 110,098 boards (853 M leaf values, 10.1% of all), 2 on 94,788 (999 M), 3 on 82,716 (1,164 M), 4 on none.
Same-bytes candidate: when exactly one allowed move is legal, the scores choose nothing, so the move can be played without the search (G2048_UMFORCED=1 in scratch crate7 on the live luck.rs of 14:23, binary net/luck_umf; off when --umm, umdump, --losses or --tabcmp read the scores). Bytes: the skipped search no longer fills the caches that the next search reads. The keys of the fast path include the path probability, so I expect the same values, but cmp decides. Prediction: leaf values -6 to -10% (the chosen afterstate is then valued by the luck block and the next search), games per second on the card +4 to +9%, odds of the same bytes 60%. Card check queued (net/umf_slot.sh).

## Forced and shallow masked-table moves (recorded 2026-11-21 17:01)
G2048_UMFORCED is rebased on the live luck.rs (fee73d91e230, which already holds the P(4) fix; luck_v22p was built from it at 14:24). It is now also off under G2048_UMMFIRST, --cornerout and --cornerum (networks agent). Binary net/luck_umf2 (0ec750e459a6). The card check compares it on and off against luck_v22p itself. Coordinator's rule: if the bytes differ, it is a play change and needs 1,000 luck-adjusted pairs from the 28672 pool, within 0.3 and not negative.
Next candidate (coordinator): G2048_UMPLY=K runs the masked tables' search at min(K, ply) plies on boards with 2 or 3 allowed moves (binary net/luck_umf3, 3806b8248829, with UMFORCED). These boards hold 25.5% of all leaf values at rung 4. Predictions, written before the run: K=4 (keeps 4-ply, drops the 5 and 6 plies near full boards) games/s +5 to +12%, paired win rate -0.1 to -0.5 points; K=3 games/s +12 to +20%, paired win rate -0.3 to -1.0 points. I expect K=3 to fail the bar and K=4 to be close to it. Test net/umply_pair.sh: base luck_v22p, u4, u3, 1,000 games each of entry_28672, seed 11, luckfit --pair --both.

## Results: forced and shallow masked-table moves (recorded 2026-11-21 18:46)
G2048_UMFORCED=1, card, rung 4, 100 games of the 16384 pool, seed 7 (net/umf_slot.sh, 18:05 to 18:11): all four outputs have md5 b61e292c5191. on1, off1 and on2 have the same bytes as luck_v22p. Wall: luck_v22p 87.85 s, off 88.41 s, on 82.58 and 82.71 s, so +6.6% games/s (prediction +4 to +9%; odds of the same bytes 60%, and they were the same). It played 110,098 moves without the search, as the count said. Chance nodes per request 16,824 to 15,650, server busy 61 to 60 s. The drop-in file net/luck_umforced.rs (9fed71cfb81d, live luck.rs plus the 38-line diff net/umforced.diff) builds to the tested binary (0ec750e459a6). It goes to the networks agent.
G2048_UMPLY=K (with UMFORCED), card, 1,000 pairs of entry_28672, seed 11 (net/umply_pair.sh, 18:35 to 18:43), against luck_v22p:
- Wall: base 193.9 s, K=4 146.4 s (+32.4% games/s), K=3 130.5 s (+48.6%). Both include UMFORCED's 6.6%. My predictions (+5 to +12%, +12 to +20%) were far too low. From 28672 most masked-table boards are near full, where rung 4 searches 5 and 6 plies.
- Win rate: base 79.25%. K=4 luck-adjusted -1.09 +- 1.09, plain -2.10 +- 1.22 (64 gained, 85 lost). K=3 luck-adjusted +0.54 +- 1.18, plain +1.40 +- 1.27 (88 gained, 74 lost).
- Decision rule (coordinator): within 0.3 and not negative. Neither passes yet. The error at 1,000 pairs is 1.1 to 1.2 points, so 1,000 pairs cannot show 0.3. K=4 is negative at 1 sd and stops here. K=3 is open. Bounding it to +- 0.3 takes about 15,000 pairs (1,000 pairs of both arms take 324 s of card). Continuation queued: net/upair_more.sh, seeds 12 upward, one hour slot.
Plan of 18:48 (coordinator): K=3 needs 15,000 pairs of entry_28672 and 2,000 pairs from an empty board (pool_start.bin), within 0.3 and not negative on both. K=4 gets 3,000 more pairs on seeds 12 to 14 because -1.09 for K=4 and +0.54 for K=3 is not monotone and reads as noise. Script net/upair_more.sh (resumes, one lock), three one-hour slots. Order: seeds 12 to 14 with base, K=3 and K=4; then empty-board seeds 31001 to 31004 at 500 games; then seeds 15 to 25. That is 15,000 pairs of K=3 at the 28672 pool, counting seed 11. Prediction: K=3 at the 28672 pool -0.3 +- 0.3 (it changes play on 26% of the leaf values and near-full boards are where depth paid at rung 4), from empty -0.2 +- 0.6. Odds that K=3 passes both: 30%.

## Where a rung-4 game from 28672 spends its time, with UMFORCED (recorded 2026-11-21 19:09)
Timer build (scratch crate8, net/luck_umf_tim, Instant timers around the masked-table lookups, the envelope, the frames, the layer section, the other moves' search and the luck block; same bytes as the untimed build) and perf (net/luck_umf_prof), 8 games of entry_28672, seed 11 (14,368 moves, 1,796 a game), 2 cores, CPU only (net/tim28.sh, net/tim28b.sh, net/prof28.sh).
- CPU path, thread seconds: masked-table lookups 4.57 (8.0%), envelope 0.02, frames 0.03, searches of the table layers 32.45 (56.8%), search of the other moves 4.75 (8.3%), luck block 15.05 (26.4%; with UMFORCED and the envelope's 2,167 moves, 7,422 of the 14,368 moves get their only search there). perf: the leaf values (flast_g with net.rs inlined) 70% of the samples, the tree (search.rs, board.rs) about 20%.
- Flight with the CPU stand-in: the lookups take 1.58 s, 110 us a move (318 us on the CPU path, where the CPU leaf values share the caches). 41 us a lookup means about 2.7 lookups a move. The other timers include the waits of the coroutines, so only the lookups read cleanly there.
- Card run of the same player (upair_base, 1,000 games, seed 11, 1,870,476 moves): 193.9 s wall, of which 9.0 s setup before the GPU is ready (4.6%). The card was busy 115.7 s (60% of the wall); on the 16384 dump its chain is value 53.5%, insert 22.2%, combine 11.9%, sort 9.2%, transfers inside that (uploads 18 us median, measured 2026-11-20). CPU user 576 s on 4 threads (74% busy): masked-table lookups about 1.87 M x 110 us = 206 s (36% of the CPU work, about 51 s or 27% of the wall if it lies on the critical path), envelope and frames about 6 s (1%), tree building and the luck block's tree the rest, about 360 s (63%).
- Block tables (data agent, 2.3 to 4.4 us against 41 us a lookup) remove about 90% of the lookups: about 185 s of CPU per 1,000 games here. sq8y stays in the old form. Prediction on the card: +12 to +25% games/s at the 28672 pool, +2 to +6% at the 16384 pool, where the card is busy 92%.
- Largest part left after that: the card's leaf batches (115.7 s busy against about 90 s of CPU per worker thread). The chain is near its floor for the same bytes (the value kernel forms and FLIGHT 512 are dead). But at 28672 neither side is saturated (card 60%, CPU 74%), so the time is lost in waits. Proposed change: three groups in flight per worker (G2048_PIPE=3) on top of block tables, same bytes by construction. Prediction: PIPE 3 over PIPE 2 with block tables, 0 to +6% at the 28672 pool and -2 to +3% at the 16384 pool; PIPE 4 no better than 3. UMFORCED alone at 28672 (luck_v22f, old form): +3 to +7% over 193.9 s.
- Test queued: net/blkpipe.sh, card, luck_v22f with UMFORCED, frozen confs (net/player_frozen.conf, net/player_blkz_frozen.conf): old form PIPE 2, block form PIPE 2, 3 (and 4 at 28672), at both pools, a cmp of each against the luck_v22p references.

## Results: block tables and G2048_PIPE on the card (net/blkpipe.sh, slot 20:00 to 20:15, recorded 2026-11-21 21:40)
luck_v22f with UMFORCED, frozen confs, every output the same bytes as the luck_v22p references (seven of seven).
- 28672 pool, 1,000 games, seed 11: old tables PIPE 2 173.3 s (against luck_v22p 193.9 s at 18:35: +11.9% games/s for UMFORCED here; prediction +3 to +7%, wrong low). Block tables PIPE 2 167.7 s (+3.3%; user 495.5 to 437.1 s; prediction +12 to +25%, wrong high: the stand-in's 110 us a move overstated the lookups, they were about 58 s of CPU here, not 206). Block PIPE 3 157.0 s (+6.8% over PIPE 2; prediction 0 to +6%). Block PIPE 4 147.6 s (+6.4% over PIPE 3, +13.6% over PIPE 2; prediction "no better than 3", wrong). Server busy 96.5, 102.2, 104.3 s: the card fills as the groups grow.
- 16384 pool, 100 games, seed 7: old 82.9 s, block 76.9 s (+7.8%; prediction +2 to +6%), block PIPE 3 75.6 s (+1.7%; prediction -2 to +3%).
- Next: PIPE 4, 6 and 8 at the 16384 pool and from an empty board (the headline pool), same bytes by construction.

## UMPLY pairs after two slots (recorded 21:40)
28672 pool, K=3 against luck_v22p: 5,000 pairs, +0.33 +- 0.50 luck-adjusted, plain +0.02 +- 0.58. K=4: 4,000 pairs, -0.34 +- 0.53, plain -0.25 +- 0.62. Empty board, K=3: 2,000 pairs (seeds 31001 to 31004, complete), +1.33 +- 0.89, plain +1.50 +- 0.98. The third slot (seeds 16 to 25 at 28672) is queued. No decision yet.
Plan of 21:42 (coordinator): (1) G2048_PIPE 2, 4, 6, 8 at the 16384 pool (100 games) and from an empty board (500 games, seed 30001, against p4s_30001), live player (net/pipe2.sh). Prediction: at 16384 PIPE 4 -1 to +4% over 2 (the card is 92% busy there), from empty +3 to +10%; PIPE 6 and 8 within 2% of PIPE 4. The best PIPE with no loss on either pool goes to the networks agent as an env line. (2) The pair script now also runs K=2 (2,000 pairs from empty on seeds 31001 to 31004, 2,000 at 28672 on seeds 12 and 13), then K=3 from empty on seeds 31005 to 31012 (4,000 more pairs), then 28672 seeds 16 to 25. About 4.3 hours of card in four one-hour slots. Prediction for K=2: -0.5 +- 0.6 from empty, -0.8 +- 0.6 at 28672 (2 plies is the depth that rung 3 beat by 4.4 points from empty, on all boards).

## Results: G2048_PIPE 2 to 8 on the live player (net/pipe2.sh, slot 21:44 to 22:30, recorded 2026-11-21 23:13)
Live player (copy of runs/player.conf of 21:40: luck_v22f, blkz, UMFORCED), all eight outputs the same bytes as the references.
- 16384 pool, 100 games, seed 7: PIPE 2 73.1 s, 4 67.9 s (+7.7%), 6 73.8 s (-0.9%), 8 70.7 s (+3.5%). One run each; the spread says about +-5% noise at 100 games.
- Empty board, 500 games, seed 30001 (the headline pool): PIPE 2 603.3 s, 4 620.8 s (-2.8%), 6 616.8 s (-2.2%), 8 625.7 s (-3.6%). The server is busy 90 to 95% here, and more groups only cut the request size (36,892 to 9,234 nodes), which costs the card more per node.
- Prediction (from empty +3 to +10% for PIPE 4) was wrong: from an empty board the card is the bound. Decision by the rule (no loss on either pool): PIPE stays at 2 in player.conf. PIPE 4 helps only where the card idles (28672 pool +13.6%); a run from a late pool may set G2048_PIPE=4 itself.

## Memory of the flight player: first readings (recorded 23:13)
- Code: no CPU path of the flight player reads f94 after the upload (the fallbacks of GS are for ply < 2, depth 0, no flight, or a squeeze table; none is used by the player).
- CPU stand-in (net/memfake.sh, 32 games of entry_28672, scratch luck_mem): every variant the same bytes as the base run. The game tables held 66.6 MB on average at the requests and 138.4 MB at the peak (about 2.1 and 4.3 MB a game). G2048_TSHRINK=1: 21.5 and 95.9 MB (wall +2.8%). G2048_TCLEAR=16384: 27.2 and 40.6 MB (wall +4.8%). MALLOC_MMAP_THRESHOLD_=131072: no change in RssAnon at 32 games. The stand-in reads the network itself, so NETDROP is measured on the card only.
- A running pair job (luck_umf3, 256 games from empty): the f94 mapping 2.9 GB resident just after the upload, then 0.3 to 1.0 GB as the kernel takes the clean pages back; 139 malloc arenas of 64 MB with 0.7 to 1.2 GB resident and rising. So the 2.25 GB private memory is mostly the arenas: the game tables at 256 games (about 0.5 to 1.1 GB) and what the arenas keep after frees.
- Card test queued (net/memcard.sh, 47 minutes, 500 games from empty against p4s_30001, a sampler every 15 s): base, NETDROP, NETDROP + TSHRINK + MALLOC_MMAP_THRESHOLD_, and the same + TCLEAR=16384. Prediction: NETDROP takes the f94 mapping to under 50 MB for the whole run and VmHWM down by 2 to 4 GB; the full set takes the largest RssAnon from about 2.2 GB to 1.2 to 1.6 GB; time within 3% of base.

## Conditional evaluation by band and board class (2026-11-21 23:23)
Evaluate changes by where and why they help rather than closing on whole-game averages alone; adopt measured gains that carry no measured loss.
- UMPLY by where the games end (net/bandsplit.py on the pairs so far; the tile sum at the end of a lost game, discordant pairs per 1,000 pairs, arm minus base):
  - 28672 pool: K=3 (5,000 pairs) +2.6 at 30-31k, +2.2 at 31-32k, -4.8 at 32-33k; K=4 (4,000) +1.8 at 31-32k, -5.8 at 32-33k. So the shallow search may lose in the last band (tile sum 32768 and more), about 2 sd.
  - Empty board: K=3 (2,000 pairs) +4.0, +4.0, +5.0 at 30-31k, 31-32k, 32-33k; K=2 (2,000 pairs, luck-adjusted +1.77 +- 0.84, plain +2.40 +- 0.98) +3.5 at 16-24k, +11.0 at 31-32k, +4.5 at 32-33k.
  - Arms added to the pair script (binary net/luck_umf4: G2048_UMPLYB=LO:HI, G2048_UMPLYNA=2|3|23): K=2 below a tile sum of 32768 only (empty and 28672), K=2 on 2 allowed moves only, on 3 only (empty). Then more seeds of base, K=3 and K=2 on both pools. Prediction: K=2 below 32768 is at least as good as K=2 everywhere on both pools (the 28672 loss in the last band goes away); the 2-allowed and 3-allowed arms each carry about half of K=2's gain.
- Adaptive groups (scratch luck_auto2, G2048_PIPEAUTO=SUM:FRAC: four groups while FRAC of a worker's asking games are at SUM or more, else two, same bytes by construction): stand-in check queued (net/autofake.sh), card test queued (net/autopipe.sh: base, auto, auto, base, 500 games from empty against p4s_30001). Prediction: 0 to +2% from empty (few games are past 28672 at once).
- Table limits only where memory binds: G2048_TMEM=GB (in luck_auto2) turns on TSHRINK and TCLEAR=16384 while MemAvailable is under GB, read every 2 s. To be tested after the memcard reading.
Plan of 23:26: the pair script runs, in order, K=2 below 32768 (the candidate) on empty seeds 31001 to 31004 and 28672 seeds 12 and 13, K=1 below 32768 from empty (where the gain stops as depth falls), then seeds 31005 to 31008 with base, the candidate, K=2 and K=3 (the candidate reaches 4,000 pairs from empty), the 2-allowed and 3-allowed arms, seeds 31009 to 31012, then 28672 seeds 15 to 25. A why study is queued (net/whystudy.sh, one hour): a dump run of the base player with G2048_UMDIFF=2 (luck_umf5, the K=2 and full-depth choices on 2 or 3 allowed moves, no change of play, its bytes against upe_base_31001), 200 differing boards spread over the tile sum, 20 paired rollouts of the base player from each of the two afterstates (--pafter), and the win difference by tile sum, allowed moves, empty cells, the largest tile kept in a corner, and the empty cells the two moves leave (net/whyfeat.py). Predictions: K=1 below 32768 is worse than K=2 (-0.5 to -2 points against K=2); in the rollouts K=2's move wins +1 to +4 points on average on the differing boards, most where the full-depth move takes the largest tile out of its corner or leaves fewer empty cells.

## Results: memory of the flight player on the card (net/memcard.sh, slot 23:34 to 00:20, recorded 2026-11-22 01:13)
Live player of 21:40 (luck_v22f tree + blkz + UMFORCED) with the scratch build luck_mem, 500 games from empty, seed 30001; a sampler every 15 s.
- Base: 640.4 s, VmHWM 9.48 GB, largest RssAnon sample 2.41 GB, malloc arenas 1.55 GB resident, game tables 434.5 MB on average at the requests and 755.8 MB at the peak (1.7 and 3.0 MB a game for 256 games). Same bytes as p4s_30001.
- G2048_NETDROP=1: 637.0 s (no cost), VmHWM 8.34 GB (-1.14 GB), RssAnon 2.43 GB, no host read of the network after the drop (counter 0, no backtrace). Same bytes.
- NETDROP + TSHRINK + MALLOC_MMAP_THRESHOLD_=131072: 772.6 s (+20.6%), RssAnon 1.80 GB (-0.61 GB), arenas 0.34 GB, game tables 120.3 MB on average, 506.7 MB at the peak. Same bytes. The time goes mostly to the malloc setting (a fresh mapping and zeroed pages for every table; +10% on the stand-in), so that setting is dead.
- The fourth run (+ TCLEAR=16384) was cut by the slot's end: no output, so the cmp line "DIFFERENT" is an empty file, not a byte difference. On the stand-in TCLEAR gave the same bytes.
- The smaps line of the build reads the f94 mapping wrongly (0 kB in every run); the drop shows in VmHWM only.
- Prediction (f94 under 50 MB, VmHWM -2 to -4 GB, RssAnon to 1.2 to 1.6 GB, time within 3%): VmHWM -1.1 GB only, RssAnon 1.8 GB, and the full set cost 21%. Wrong on all three sizes.
- To declare per player job: the scheduling agent now gives 9 GB with the lazy flags. NETDROP takes about 1.1 GB off the peak at no cost, so 8 GB once it is in. TSHRINK alone (no malloc setting) goes in under G2048_TMEM only, where memory binds.

## Results: adaptive groups on the card (net/autopipe.sh, slot 00:21 to 01:01, recorded 01:13)
Live player, 500 games from empty, seed 30001, all four the same bytes as p4s_30001. Order base, auto, auto, base: 647.8, 615.8, 579.9, 585.5 s. The machine sped up by about 10% over the slot (base 647.8 then 585.5), so read neighbours: base then auto -4.9%, auto then base -1.0% (auto faster both times); mean auto 597.8 s against mean base 616.7 s, +3.2% games/s. Four groups in 15,129 of 117,802 cycles (13%). Prediction 0 to +2%. By the rule (faster with no loss): adopt, as a drop-in to src/fastgpu.rs plus the env line G2048_PIPEAUTO=28672:0.5.

## UMPLY pairs, more (recorded 01:13)
28672 pool, K=2 (seeds 12 and 13, 2,000 pairs): -1.10 +- 0.83 luck-adjusted, plain -1.00 +- 0.95. Against K=2 from empty (+1.77 +- 0.84), the shallow search helps from empty and may hurt on the late pool, which is where the candidate (K=2 below 32768 only) is aimed. The candidate's arms run now (slot of 01:11).

## 2026-11-22 03:26: the flight server thread is the limit of one player (architecture agent)

Live player (conf of 01:14), 500 games from empty, seed 30001, luck_dropin1 unless noted; every run gave the same bytes as p4s_30001.

| Run | Wall | Card busy | Server thread busy |
|---|---|---|---|
| 2 cores | 628 s | 21 to 63% | 80% |
| 4 cores | 540 s | 71% | 98% |
| 6 cores | 534 s | 73% | 99% |
| 4 cores, G2048_SERVERS=2 (luck_srv) | 461 s | 74% | two threads, 837 s together |

Prediction was 350 to 440 s at 4 cores: wrong. Past 2 cores the single thread that gathers requests and talks to the card holds the player. G2048_SERVERS=N (scratch tree crate12) runs N server threads in one context with one weight copy and one request queue: -14.6% wall at 4 cores (+17% games/s), same bytes. SERVERS=3 failed at start (a server thread died without a message; luck_srv2 prints it, a 50-game run is queued). Drop-in check of 01:15: NETDROP + PIPEAUTO 606.5 s and VmHWM 5.95 GB, + TMEM=64 603.1 s, against 628.5 s and 7.05 GB, all same bytes; folded into luck_v22n by the networks agent. The data agent's shared upload over CUDA IPC (G2048_GPUW) is reviewed and its two-player test is queued.

## 14:38 G2048_MAXLAM: the error-amplifying max backup (THEORY 9.63), architecture agent

Built in scratch tree crate14 (crate13 = live src + UMPLY, plus this). Binary luck_maxlam 8b6ce8298313. At every max node inside
the search the value backed up is best - L (best - mean of the legal moves' values). Sites: search.rs fbest, fbest_fz, best (CPU
path) through a thread-local mean read by the chance node right after the call; flast_g per spawn; fastgpu.rs host combine (per
spawn, after fb is stored, so the luck block keeps the plain best) and GS::fbest; the four combine kernels of fastleaf.cu under
-DMAXLAM. Root move choice stays argmax. Values asked from outside the search (state_v, state_p's depth-1 shortcut, the value calls at search.rs 407 and 412) stay
the plain best. Off (0) gives the same code path as before.

Predictions written before any game: CPU check (stand-in = CPU path at L=0.1, no L = luck_v22u bytes) passes. Card check
passes. Speed: within 2% of base (one more add per move). Play: from empty, L=0.1 gains +0.3 to +1.0 luck-adjusted at 4,000
pairs (3x3 lab gave +13 points at depth 8, the real game is much closer to the ceiling, so a fraction of that). From 28672 the
gain is smaller than from empty, because the last stage runs at depth 4 more often. L=0.15 about equal to L=0.1, L=0.05 half.
Odds of a measured gain above +0.5 from empty: 35%.
Plan: mlchk.sh (CPU, queued 14:37), then mlpair.sh on the card (base, l1, l15, l05; fixed reads R1 = 1,000 pairs from empty
plus 1,000 at 28672, R2 = 4,000 pairs from empty).
15:08 MAXLAM arms widened before any card game (THEORY 9.64: best L is about the leaf noise sigma at depth 4 and sigma/2 at
depth 8, and too much L loses fast). Arms now base, l03, l1, l02, l05, l15, run in that order. Prediction for the small arms: l03
gains at least as much as l1 from empty (55%), and the gain sits in the stage before the 32768 arrival and the last builds before it.
15:32 MAXLAM CPU check passed as predicted: at L=0.1 the stand-in and the CPU path give the same bytes (30 games of
entry_28672 seed 41), and with L off luck_maxlam gives luck_v22u's bytes. L=0.1 changes the end of 25 of 30 games, so it acts on
play. Card slot speed_1122_153244 queued at 15:32 (value 56); its first step is the card check against ml_fake.out.
16:02 THEORY 9.64's no-game tuning rule for MAXLAM queued (speed_1122_160145, CPU, 2 cores): N/lamtune (crate14 bin) gives the
plain-f94 search value at d and d+2 plies (cprob 0.05) for 3,000 boards (600 each from leaf_f94_16384 and the entry pools at 24576,
28672, 30720 and 31744), pairs 2/4 and 3/5, L in 0, 0.03, 0.06, 0.1, 0.15; lamread.py gives the rms of V_d - V_(d+2) per L and per
band. Prediction: the rms minimum is at L = 0.03 or 0.06 on the 3/5 pair (60%), lower at 2/4 than at 3/5 is not expected (the 3x3
best L falls with depth, so the 2/4 minimum is at the same L or higher).
16:18 THEORY 9.65 filter: G2048_MAXLAMLM=2,4 (the shrink only at max nodes with these legal-move counts; default every count) in
scratch tree crate15 = crate14 + the filter at every site (CPU fbest, fbest_fz, best and flast_g; host combine and GS::fbest; the
four kernels under -DMAXLAMLM). Binary luck_maxlam2 df1c4b3377f6; with no mask it is the same arithmetic as luck_maxlam. mlpair.sh
(still queued, not started) now runs luck_maxlam2 for every arm, checks the card at L=0.1 against luck_maxlam's stand-in bytes, then
runs a three-way check for arm m24 (L=0.1, counts 2 and 4: stand-in, CPU path, card on 30 games) inside the slot and leaves m24 out if
it fails. Arms: base l03 l1 m24 l02 l05 l15. Prediction: m24 is at least as good as l1 from empty (45%); on f94 most max nodes of the
late game have 2 to 4 legal moves, so m24 changes fewer moves than l1.
16:59 Dead-board slot (deadpair.sh) ended at 16:41. Fixed reading = first seed of each pool (1,000 pairs at 28672 seed 40,
1,000 at 16384 seed 60, 500 from empty seed 32001), plain paired difference (luck-adjusted in brackets, which is unstable here
because few games differ):
  28672: k02 +0.00 (-0.26), k05 +0.10 (+0.47), k1 -0.10 (+0.38), c4 +0.20 (+1.09), c5 +0.20 (+0.96), c3e5 +0.10 (-0.11), c6 +0.50 +- 0.36 (+0.94)
  16384: k02 +0.30 (+0.21), k05 +0.10 (-0.17), k1 +0.00 (-0.24), c4 +0.20 (+0.87), c5 -0.30 (+4.91 +- 4.88, fit broken), c3e5 +0.10 (+1.13), c6 +0.20 (+0.15)
  empty: k02 +0.40 (-0.64), k05 -0.20 (-1.25), k1 -0.20 (-2.08), c4 +0.40 (-2.62), c5 -1.20 +- 0.89 (-2.14), c3e5 -1.20 +- 1.10 (-3.56), c6 -1.00 +- 1.25 (-0.63)
Every plain error bar is wider than the difference: no gain and no loss is measured. Changed games per 1,000 grow with the gap:
k02 0 to 9, c4 6 to 12, k1 19 to 36, c6 33 to 42. No stage moves by more than its error bar.
k35 is a defect of the relative form, not a reading of the idea: 0% from empty and from 16384, 62.5% from 28672. deadk_mix gives
sum (1 - K dd/pl), which falls below 0 when dd/pl > 1/K, and a board with every spawn dead is worth 0. So at K = 3.5 a child with
29% dead spawn weight scores below certain death and the search walks into death. K = 1 crosses it only past half dead weight.
Fix for any later K arm: floor the mix at the death value (max(sum (1 - K dd/pl), 0)).
17:21 THEORY 9.67 (exact split on 3x3): the shrink gains by picking moves that suit the player's own later play (+13.2, only
+1.9 of it visible to the exact value), so agreement with a deeper search is not the measure. I withdrew the queued no-game tuning
run (lamrun.sh, never started; tool and boards kept in N). MAXLAM is judged only by our own outcome per stage at R1 and R2. If R1's
stage tables show the shrink losing in the last builds (from 32256), the next arm turns it off at max nodes with tile sum 32256 or
more (node-level gate, a new binary and a byte check first).
17:21 Correction: the withdrawal of lamrun.sh was wrong. Its rule compares our own search at d and d+2 plies, not the exact
value, and on 3x3 it found the win-rate-best L in four cases; 9.67 is about judging moves against the exact value. Requeued.
18:23 lamrun.sh failed at 17:34 in 0 s: lamtune panicked because the f94 layout (SUMSPLIT, TIGHT, TMAP) was not exported. Added the export from player_live5.conf; requeued as speed_1122_182319.
18:31 lamtune result (3,000 boards, plain f94 at cprob 0.05, 2 s of compute): rms of V_d - V_(d+2) in score units.
  3/5 plies, all boards: L 0 1336, 0.03 2479, 0.06 4484, 0.1 7156, 0.15 10306. 2/4: 2334, 3177, 5137, 8017, 11626.
  Band 16384-24000 (the broad leaf pool): 3/5 2779, 2488, 2423, 2682, 3408; 2/4 5457, 5274, 5264, 5515, 6185 (minimum at 0.06).
  Every later band (entry pools, about 1.8 empty cells): minimum at L = 0, and the mean difference grows by about 600 per 0.01 of L.
  By empty cells (3/5): 0 to 3 empty, minimum at 0; 4 empty 0.06 (n 68); 5 empty 0.03 (n 43); 6 or more 0.03 to 0.06 (n 214).
My prediction (minimum at 0.03 or 0.06 on 3/5 overall) failed: the overall minimum is at 0. It held only on open boards. The rms is
dominated by the bias: each max node lowers its value by L (best - mean), and on a tight board best - mean is large (one move keeps
the game, the others lose it), so the deeper search is pulled down further than the shallow one. In score units this rule charges
that bias; on 3x3 the values were win chances. Reading for R1: trust l02 and l03 over l1 and l15; an empty-cell gate (shrink only with
4 or more empty cells) is the arm this rule points to.
19:21 MAXLAM R1 (fixed read, 1,000 pairs from empty, seeds 34001-34002; 1,000 at 28672, seed 140). Plain paired difference:
  from empty: l02 +2.60 +- 1.70, l03 +2.00 +- 1.73, l05 -8.90 +- 1.86, l1 -27.60 +- 1.99, m24 -23.40 +- 1.99, l15 -42.40 +- 1.94
  (luck-adjusted l02 -0.49 +- 1.82, l03 +0.46 +- 1.79; the big arms lose about the same luck-adjusted).
  from 28672: l02 -0.90 +- 1.33, l03 -1.10 +- 1.31, l05 -0.30, l1 -1.10 +- 1.42, m24 -0.30, l15 -4.00 +- 1.47.
Where: the losses from empty sit in the stages before 28672 and grow with L: 0-16384 l05 -3.8, l1 -12.9, m24 -14.3, l15 -24.8;
16384-24576 l03 -2.71 +- 0.84, l05 -5.7, l1 -15.8, l15 -28.1; 24576-28672 l1 -8.0. From 28672 the first stage 28672-30720 loses for
L >= 0.05 (l1 -1.90 +- 0.62, m24 -2.00 +- 0.62, l15 -3.90 +- 0.75). The last stage 32512-32768 reads + in most arms (from empty
l03 +4.01 +- 1.62, l02 +2.37 +- 1.65; from 28672 m24 +2.50 +- 1.66, l1 +1.53 +- 1.68), but ungated arms are confounded by selection there.
Prediction check: wrong. I predicted +0.3 to +1.0 for L=0.1 from empty, it is -27.6. On f94 the shrink is a large loss in the open game,
the opposite of 3x3 and the opposite of the lamtune rule's direction (which favoured it on open boards). The m24 filter does not save it.
Closed on measured losses, each in its band: l05, l1, m24, l15 in 0-28672 and 28672-30720; l03 in 16384-24576. Open: l02 everywhere,
l03 outside 16384-24576, any L at tile sums from 30720.
Next (mlpair2.sh, binary luck_maxlam3 1e7cb13fe477 = luck_maxlam2 + G2048_MAXLAMLO=S, the shrink only at max nodes with tile sum S or
more, at every site): gated arms g1m (L 0.1, S 30720) and g1h (L 0.1, S 32512) from 28672, seeds 140-143, fixed read R2a at 4,000
pairs, after a three-way byte check; then l02 and l03 continue from empty to R2b (seeds 34001-34008). The R1 slot is stopped after
seed 34003's base and l03, because its later arms are closed. Prediction: g1h gains +0.5 to +2 at 28672 (40%), g1m is flat or loses
in 30720-31744.
19:24 THEORY 9.68-9.70 noted: the shrink gain tracks the player's own move losses per segment, so gate it to the bands where
our moves lose games (the gated arms g1m and g1h do that). Next candidate after R2a: a concave leaf transform (risk aversion at chance
nodes), u = C (e^(a v/C) - 1)/(e^a - 1), a < 0, C per band so that the curvature means the same in every band. f94's V clusters just
under a band ceiling with a long low tail (lamtune boards, V at 5 plies, 5/50/95% quantiles): below 24000 131k/279k/281k; 24576
191k/226k/226k; 28672 182k/190k/190k; 30720 174k/182k/183k; 31744 on 181k/188k/188k. So V/C behaves like a win chance and C = the 95%
quantile of the band (281k, 226k, 190k, 183k, 188k). Plan: G2048_LEAFA=a and G2048_LEAFLO=S (only leaves with tile sum S or more),
a in -1, -4, at every leaf site (fleaf, flast_g, the kernels' value), gated like g1h, byte checks first.
20:39 MAXLAM R2a (fixed read, 4,000 pairs from entry_28672, seeds 140-143; gated arms on luck_maxlam3 after a three-way byte check):
  g1h (L 0.1, only at max nodes with tile sum 32512 or more): +0.61 +- 0.27 luck-adjusted, +0.53 +- 0.36 plain (112 gained, 91 lost).
  Every stage before 32512 is the same game by construction (+0.00); 32512-32768: 85.29% through against 84.73%, +0.56 +- 0.83.
  g1m (L 0.1, from 30720): +0.49 +- 0.61 luck-adjusted, -0.12 +- 0.63 plain; 30720-31744 -0.08, 31744-32256 -0.21 +- 0.32, last +0.09.
Prediction check: g1h +0.5 to +2 (40%) held at the low end; g1m flat as predicted. g1h is a measured gain with no measured loss, so it
is adopted. Drop-in: crate18 = the live src as of 20:40 + G2048_MAXLAM and G2048_MAXLAMLO only (no DEADK, no SERVERS, no
legal-move mask), binary luck_g1h 335fb3cc9ee4, diff N/g1h_live.diff (search.rs, fastgpu.rs, kernels/fastleaf.cu). CPU checks queued
(g1hchk.sh: off = luck_v22u bytes, on = luck_maxlam3's g1h bytes, stand-in = CPU path); then to the networks agent with
"export G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512" for player.conf. The leaf-transform arms test on top of g1h's base or beside it.
21:41 Leaf arms queued (mlleaf.sh, card slot, value 56, after R2b): la4 (a = -4) and la1 (a = -1) at leaves with tile sum 32512
or more, C = 95% quantile of f94's 5-ply value in 32512-32767 (measurement queued). From 28672, seeds 140-143, against R2a's base files,
read once at 4,000 pairs beside g1h. A gate with no upper bound is a root gate here (tile sums only grow; THEORY 9.71). Predictions:
la4 above la1 (65%); la4 beats g1h's +0.61 (50%); la4 and g1h together are not tested until both are read. The seam arm (the map over the
16384 arrival boards) needs C per band and comes only if la4 gains.
22:18 Reviewed the data agent's runs/data_far_fastgpu.patch (LEAFFAR on the card through LEAF(W, x), refusal of other G2048_LEAF*
on --gpuflight): applies on the live files, builds with my g1h drop-in; two context conflicts resolved (crate19 = live + far patch + g1h,
binary luck_g1hfar d20935d6860a, N/g1h_on_far.diff). My leaf map's G2048_LEAFA/LEAFC/LEAFLO join the allow list when that map goes in.
arXiv 2212.11087 check (a dead successor worth 0 ranking above a live negative one): f94's searched values go negative on 2 of 6,000
(5 plies) and 9 of 6,000 (4 plies) lamtune values, min -76,861. The shrink keeps a node between its mean and its best, so it turns a
node negative only when some move is negative; the concave map keeps the sign of v. negchk.sh (queued, CPU, luck_negcount = crate16 with
counters) counts, over 30 games from 28672, the shrunk max nodes, those with a negative plain best, and those the shrink turns negative.
22:19 crate19 rebuilt on the data agent's final far patch (bcbafb3b6bc6, FAR_CB hook at the top of fastleaf.cu, no site edits) + g1h: binary luck_g1hfar2 f1a02a4c0fe1, N/g1h_on_far.diff regenerated. The first luck_g1hfar (old fastleaf.cu with LEAF sites against the new repr_far.rs, nvrtc would fail) never ran and is deleted. The merged kernels are not yet compiled on the card.
23:41 g1hchk passed: luck_g1h off = luck_v22u bytes, on = luck_maxlam3 g1h bytes, stand-in = CPU path; g1h changes the end of 19 of 30 games. Sent to the networks agent: N/g1h_live.diff (live files unchanged since 20:40, applies with no fuzz) or N/g1h_on_far.diff after the far patch, and export G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512; their card check is still to run.
23:51 C for the leaf arms: f94 on 394 leaf-pool boards of 32512-32767, value at 5 plies, quantiles 5/25/50/75/90/95/99/max =
2k/23k/202k/229k/236k/239k/246k/266k (3 plies the same within 1%). Unlike the earlier bands the values do not cluster under a ceiling:
a quarter of these boards sit near death. C = 239116 (95% quantile) in N/leafc.txt for mlleaf.sh.
23:51 MAXLAM R2b (fixed read, 4,000 pairs from empty, seeds 34001-34008, ungated small L):
  l02: plain -0.03 +- 0.86, luck-adjusted -0.95 +- 0.71. Stages: 0-16384 -0.78 +- 0.32, 16384-24576 -0.86 +- 0.36, 24576-28672
  -0.69 +- 0.33, 28672 to 32512 within +-0.2, 32512-32768 +1.72 +- 0.83.
  l03: plain -3.77 +- 0.89, luck-adjusted -2.43 +- 2.44. Stages: -2.52 +- 0.38, -2.59 +- 0.41, -1.19 +- 0.35, -0.44 +- 0.27, then flat,
  32512-32768 +1.85 +- 0.84.
Same shape as every arm: a loss in the open game that grows with L, a plus in the last stage. Closed on measured losses in their bands:
l02 and l03 in 0-28672 (l03 also 28672-30720). The last-stage plus is what g1h takes, gated. Prediction check: "l03 at least as good as l1"
held only trivially (l1 is -27.6); I gave no number for l02. Next: the queued leaf slot also runs g2h and g05h (the g1h gate at L 0.2 and
0.05) to find where L stops gaining at 32512.
23:52 Stopped the livepair2 slot (ub fixed 8,000-pair read, 9 of 16 seed pairs done, seeds 33001-33009 kept) by PID so the card goes to the g1h card check (networks, 62) and the leaf / L-tuning slot; requeued at value 55 for the 7 remaining seeds.
23:54 g1h is live (networks agent, 23:55): player.conf BIN=luck_v22g, export G2048_MAXLAM=0.1 G2048_MAXLAMLO=32512; their card check gave ml_ref0's bytes off and h_fake's bytes on. The leaf and L-tuning arms still run on the frozen pre-g1h conf (player_live5.conf) against R2a's base files; any of them that gains is then tested stacked on g1h (la4 and g1h act on the same band, so the stack is its own question).
00:11 THEORY 9.72's data rule for the leaf curvature, running beside the leaf arms (leafrun.sh, CPU, no games): N/leaftune (crate17
bin) takes every board to move with tile sum 32512-32767 of the arrival study's base traces (ar_base_31001/31002.tr, frozen conf, from
empty), the f94 search value U at 4 plies (cprob 0.05) under the map at C = 239116 for a in 0, -1, -2, -4, -6, -8, the points the game
really made from that board, and the win. leafread.py: rms of V - R (V = U mapped back) and the Brier score of a logistic fit of the win
on V, for 32512-32639, 32640-32767 and both. Caveats: 4 plies, not the play depth; f94 predicts points and the game stops at the win, so
the win column is the one that matters. Prediction: the rms minimum is at a = -1 or -2 (50%), the Brier minimum within one step of it.
00:26 9.72 rule result (101,370 roots of 32512-32767, 4 plies; 17 s per a). rms(V - R) / mean(V - R) / Brier of the win, all roots:
  a 0: 161.8k / 154.1k / 0.1062; -1: 161.3k / 153.5k / 0.1062; -2: 160.8k / 152.8k / 0.1062; -4: 159.8k / 151.2k / 0.1063;
  -6: 160.9k / 151.4k / 0.1065; -8: 312.9k / 232.4k / 0.1081. Sub-bands give the same order (32640 on: Brier 0.0935 at 0 and -1, 0.0937 at -4).
The points rule cannot be read here: V is about 150k above the points the game makes at every a, because the game stops at the 32768 and
f94 predicts the points after it. Its nominal minimum (a = -4) only follows the bias. The win column is flat from 0 to -4 and worse from
-6. So the data rule says: a = -6 and -8 are too curved, and it cannot separate 0 to -4; the la1/la4 play reads decide. My prediction
(rms minimum at -1 or -2) failed; the rule as stated does not transfer to a score-trained net with a stopping goal.
00:41 Leaf and L-tuning read (fixed, 4,000 pairs from entry_28672, seeds 140-143, frozen pre-g1h conf, against the same base as R2a):
  la4 (a -4 from 32512): -0.07 +- 0.33 luck-adjusted, +0.05 +- 0.25 plain (52 gained, 50 lost); last stage +0.05 +- 0.83.
  la1 (a -1): +0.01 +- 0.11, plain -0.07 +- 0.10 (15 games differ).
  g2h (L 0.2 from 32512): +0.58 +- 0.31, plain +0.75 +- 0.37; g05h (L 0.05): +0.58 +- 0.25, plain +0.53 +- 0.34; g1h +0.61 +- 0.27.
  Direct pairs against g1h: g2h -0.02 +- 0.16 (plain +0.22 +- 0.16), g05h -0.02 +- 0.15, la4 -0.68 +- 0.39 (plain -0.47 +- 0.36).
Predictions: "la4 above la1" held only in games changed (102 against 15), both flat; "la4 beats g1h" (50%) failed. The concave leaf map does
not act on f94 at 32512: it changes few moves and none for the better. The shrink is flat in L from 0.05 to 0.2. Not closed (no measured
loss), not adopted (no measured gain). Next: mlpair3.sh on the live conf (g1h live) with L 0.3 and 0.5 at the same gate, seeds 150-153,
to find where L stops; queued at value 56.
01:22 Record-program lead (RESEARCH.md 01:21: adaptive depth up to 9, deeper on tight boards). Past reads: rung 5 and aimed depth
in 28672-31744 (--plysum 28672:31744:1) closed flat. Not yet read: more depth in the last stage only, where the losses and g1h sit.
mlps.sh (queued, value 56, after mlpair3): --plysum 32512:32768:1 and :2 on the live player, from 28672, seeds 150-153, sharing
mlpair3's base. Prediction: ps1 +0.0 to +0.8 (35% for a measured gain), ps2 at most the same and about 2x slower in that stage. The
root pruning of the record program (catastrophic displacement) is a technique; it is the techniques agent's, and our --cornerum /
--tcorner already cover part of it.
01:34 Larger L at the 32512 gate (mlpair3.sh, fixed read, 4,000 pairs from entry_28672, seeds 150-153, live player with g1h as base):
  l3 (L 0.3): +0.23 +- 0.24 luck-adjusted, +0.03 +- 0.22 plain (40 gained, 39 lost); l5 (L 0.5): +0.43 +- 0.33, plain +0.05 +- 0.26.
With L 0.05, 0.1 and 0.2 equal against base (previous read) and 0.3, 0.5 flat against 0.1, the shrink at the gate is flat from 0.05 to
0.5: the live L 0.1 stays. Not saturated by a measured fall either; no arm closes. The L line at this gate is done.

01:38 (2026-11-23) THEORY 9.73, the near-death gate (architecture agent). Definition I chose: at a max node, the shrink of g1h
(L 0.1, tile sum gate 32512) applies only when the worst legal move's search value (reward + chance value, the same v that
feeds the mean) is below D. Off with G2048_MAXLAMD unset. D = 2000 points: the 5% quantile of the f94 leaf values in the
32512 band (leafc.txt, 1,951), and a dead child scores 0, so a move into a loss inside the search is always below D.
Built at every site of the shrink: fbest, fbest_fz, best, flast_g, the host combine, GS::fbest, and the four kernels (-DMAXLAMD).
Tree S/crate20 (live src 01:30, search.rs md5 cbca4dea), binary N/luck_g1hd a8d34b9c9484.
Byte check N/g1hdchk.sh queued: D unset = live bytes, D 1e30 = live bytes, D 2000 card = stand-in = CPU path, games changed.
Prediction before the check: fewer game ends differ from off than live does (live 19 of 30 at the g1h check): 75%.
Prediction for the arm gd (D 2000) against live g1h from 28672 at 4,000 pairs: a measured gain 35%, flat 50%, a measured loss 15%.
Order: after mlps (ps1/ps2 on the card now or next). The arm needs no new kernel source beyond the gate.
01:47 g1hdchk passed on the CPU: luck_g1hd with D unset = live luck_v22g bytes, D 1e30 = live bytes, D 2000 stand-in = CPU path.
Defect in my check: its "off" run set G2048_MAXLAM=0 in the environment, but player_live6.conf exports 0.1 over it, so that run was the live player
(0 of 30 differ). The true off bytes are h_off.out of 23:41 (same 30 games, live5 = live6 without g1h). Game ends changed: gd against off
16 of 30, gd against live 19 of 30, live against off 19 of 30. Prediction (fewer than live from off, 75%): holds, 16 against 19 on 30 games.
The card check is the head of mlgd.sh (queued, value 56, after mlps).
02:15 Cancelled speed_1122_035459 (srvmem.sh, G2048_SERVERS=2 and 3, card memory peak on 500 games), at the coordinator's flag. It declared
7800 MiB and could never start: at most about 7776 MiB of the card is free and the planner adds 300. It was also stale: built on player_live3.conf
and luck_srv2, before g1h. Lowering the declaration was not an option, because the job exists to measure an unknown peak near the whole card, so a
lower number could put another card job out of memory. The SERVERS line stays parked: srv3.sh passed with the same bytes on 50 games, and the 500-game
run of 02:58 died at start, card memory suspected. Its waiter (PID 19390) stopped too. To reopen it, port it to the live player and run it in an empty-card window.
02:40 mlps read (fixed, once, 4,000 pairs from 28672, seeds 150-153, against live g1h): --plysum 32512:32768:1 (ps1) +0.07 +- 0.19
luck-adjusted, -0.15 +- 0.24 plain (43 gained, 49 lost); :2 (ps2) +0.08 +- 0.19 luck-adjusted, +0.03 +- 0.25 plain (51 gained, 50 lost).
Stage 32512-32768: ps1 -0.16 +- 0.83, ps2 +0.03 +- 0.83. Flat, no measured gain or loss: not adopted, not closed. Only 92 and 101 games of 4,000
change their result: one or two more plies in the last stage almost never change a move that matters. Depth in the last stage is spent on the
live player; the record program's depth lead does not carry over here.

03:39 Luck audit (coordinator, networks agent). runs/luckfit.py --pair now checks the pairing (md5 3d0b4b81, old copy in S/luckfit.py.orig;
the main line is unchanged and stays the last line, so every "tail -1" reader is unchanged; single-file modes unchanged).
- New line "check": on the games that are the same in both arms (outcome, moves, score, last board), the relative difference of each
  luck column between the arms. Above 0.25 on the main column it prints a WARNING: read plain or a common column.
- If the second columns agree (under 0.02: --luck2 with one network in both arms), the read with the second column alone is printed.
- --common SUF: a common column from X.SUF beside every X.out (luckcol output, 33 numbers per game); two reads are printed, the common
  column alone and the common column with the main columns.
Is there a bias? In every run with --cprob > 0 (every live-player run, T1 included) luck.rs takes the explicit path (line 268): every new tile's
board is valued before the draw and E[u] is the mean of those same numbers under the game's law. So each column has mean zero exactly, for
any network and any search, and each arm's luck-adjusted rate is unbiased. A column that differs between the arms costs pairing only:
the luck of the shared spawns no longer cancels. The +- of luckfit is the spread of the per-game differences, so it already counts that.
The path that can be biased is the other one (cprob 0 and no tables: E[u] = q - reward from the root search); no live run uses it.
Measured: main-column luck sums of 92 runs of 1,000 games and more (mlm, ml3, lpe, gb, gs): t-values mean 0.24, sd 1.04, none above 3.
Relative difference of the main column on the same games: g1h at 28672 0.175 (1,119 same games of 4,000), ps1 0.115, L 0.3 0.347,
T1 freeze 0.019, T1 freeze + tfplus 0.201 (450 of 1,000), headline g1h from empty so far 0.119 (358 of 1,500, three seeds, not read),
f94 against w6 2.748 (138 of 1,000), against t8w 0.972 (803 of 1,000). Search changes keep the main column mostly paired; a new network does not.
w6 and t8w: luck-adjusted minus plain is +1.63 and +1.50 for the arm and -0.21 for f94. The w6 and t8w arms share most spawns with f94
(same seed and pool) and read them through related networks, so their two deviations are one draw of about 2 sigma, not two.
Direct test queued: N/lccommon.sh (card, value 57): luckcol with f94 in modes v1 and u2 on the traces gb_f94/w6/t8w.tr, then the pairs with --common.
04:01 Two flight jobs on one card (data agent): card buffers per client, read from live fastgpu.rs. They grow to the high-water mark of one part,
n = min(batch, G2048_GPUCHUNK), m = next power of two of n: order buffers 1.5 KiB per node (2 KiB with GPUSORT, the default), leaf hash
12 B x pow2(8 x the sum of empty cells), at least 2^16 slots, del 68 B per node, node list 12 B x max(m, 2^20). At 2^18: about 0.7 to 0.9 GiB (data agent
measured 730 MiB). Linear in the chunk: 2^17 gives 360 to 460 MiB. Parts keep the bytes (checked at GPUCHUNK=2000). Route: shared f32 weights (G2048_GPUW)
+ GPUCHUNK=2^17 per client. 16-bit net closed for play (move changes 0.2 to 5.3% a move, data agent).
04:03 Review of runs/data_gpushare_fastgpu.patch (data agent, md5 925c1d39 on fastgpu.rs 2d4008bd): approved for the fitted test (two2.sh).
dw is read only (kernel arguments, lines 218-233); the relabelled check matches the upload. Notes sent: a failed check is an Err that the
--gpuflight retry loop waits on for an hour (fail at once instead); re-open of the IPC handle on a retry after a partial start; the server's
pid is checked only at start (keep the server alive past both clients, check again at the end). Predictions: one17 costs 0 to 3% of games/s,
two17 1.3 to 1.6 times the games/s of the two ref runs back to back, card peak 6,700 to 6,900 MiB.
04:05 Re-review of the share patch b7bf99af: notes 1-3 fixed. New issue sent: the OPENED cache is keyed on the path only and returns the pointer before the size and bit checks, so a second network in the same process (two-network search) would get the first network's weights silently; key it on (path, host pointer, length, shift) and panic otherwise.
04:06 Share patch final: repr_gpushare.rs 1f5db78d keys the cache on (path, host pointer, length, shift) and asserts otherwise; luck.rs builds one Flight (line 512). Approved for data_1123_040254 (luck_gs2 31a800c8).
04:22 Luck audit, direct test (N/lccommon.sh; luckcol with f94 on the traces, 25 s v1 and 28 s u2 per 1,000 games on the card).
Common column checked: on games with the very same path (45 for w6, 88 for t8w) it is the same number in both arms (largest difference 0),
and the traces are in the order of the .out lines. Reads, B - A at 1,000 pairs, luck-adjusted, with the gap to plain:
- w6: main column +1.74 +- 1.19; common f94 v1 +1.34 +- 1.14, u2 +1.43 +- 1.10 (gap +1.53 +- 0.81); plain -0.10 +- 1.16.
- t8w: main +1.41 +- 0.81; common v1 +1.16 +- 0.85, u2 +1.24 +- 0.75 (gap +1.54 +- 0.61); plain -0.30 +- 0.73.
- One weight vector fitted on both arms together (pooled) changes nothing: w6 u2 +1.37 +- 1.10, t8w u2 +1.16 +- 0.75.
Prediction (the common read falls back to plain within its +-): wrong. The common column moves the read by 0.3 to 0.4 only. So the gap is
not the arm's own network: read through one fixed function, the spawns after the paths part were worse in the w6 and t8w games than in
f94's. Both reads are unbiased; their disagreement is +1.5 at 1.9 and 2.5 times its spread, on one seed and one pool shared by both pairs
(one draw). With most paths shared, plain paired is already as tight as luck-adjusted (+-0.73 against +-0.75), so luck adjustment buys
nothing on such pairs. Reading: w6 and t8w flat at 1,000 pairs on either read; a second seed decides. luckfit now prints the gap on every
extra read line (md5 below); its "same games" test is loose (same end, not the same path), noted in its doc.
a60a32885b97
05:42 Lean 9.76 (depth pays most at the fill) and agent A (d8's full-board hazard half ours in 20480-28672). Facts of the search:
--plyempty keys on the ROOT board to move (luck.rs line 538, count_empty(b) after the spawn), not on the afterstate. Rung 4 gives
roots with 0 or 1 empty cells 6 plies, 2 empty cells 5, all others 4 (--cprob 0.05 prunes below). So the move into the fill (root with 1 or 2
empty cells) already has 6 or 5 plies; the moves before it (3 or 4 empty cells) have the base 4. --plysum adds on top of --plyempty.
Arm (my call): G2048_PLYSUME=EMIN:EMAX gates --plysum on the root's empty cells (crate21 = crate20 + this, binary N/luck_fill e41d30269785).
fa: --plysum 20480:28672:1 at 3-4 empty cells (4 -> 5 plies, the moves before the fill). fb: the same at 0-2 (6/6/5 -> 7/7/6, the fill
and full boards). Byte check N/fillchk.sh queued (nothing set = live; PLYSUME 0:16 = plain --plysum; 99:99 = live; cost per game).
Pairs N/mlfill.sh: live against fa and fb from leaf_f94_16384, seeds 160-163, fixed read once at 4,000 pairs each, stage tables.
Card: about 770 s per 1,000 base games (gb_f94), arms 1.2 to 1.8 times: about 3 to 3.5 h for 12,000 games, one slot of 12,600 s at value 56.
Predictions: fa measured gain 25%, flat 65%, measured loss 10%; fb measured gain 20%, flat 70%, loss 10%. Reasons against: rung 4 over
rung 3 was +1.6 from empty but ps1/ps2 in the last stage were flat, and the fill already gets 5 to 6 plies. For: 3x3 exact says the
fill holds 92% of the decision cost.
06:12 Coordinator idea: quiescence at the fill (Eppstein, ICS 180 notes): at a leaf afterstate with 0 or 1 empty cells in 20480-28672,
one chance node plus one move before the network, extended once only. Plan (my call): built after the fa/fb read, not before. Reason: it
touches every leaf site (CPU fbest/fbest_fz/best, flast_g, the flight host path, and the card's last layer), so it is a larger port than
fa/fb. fb (one more ply at a root fill) tells first whether depth at the fill moves the win at all in this band. If fb or fa gains, the leaf
extension is the next arm. If both are flat, it is queued anyway at lower value, because it reaches fills deep in the tree that fb never sees.
Cost is small per leaf (1 empty cell: 2 new tiles x up to 4 moves = 8 network values in place of 1).
06:52 fillchk passed: luck_fill with nothing set = live bytes (30 games from 28672); PLYSUME 0:16 = plain --plysum, 99:99 = live (6 games
from 16384). In 20480-28672 the band has 3,724 roots per game; 2,160 of them (58%) have 0 to 2 empty cells (fb fires there), so fa covers at
most the other 1,564. CPU stand-in cost on 6 games (machine shared, rough): base 134, plysum everywhere 147, fb 228 s per game per core.
mlfill.sh stays as queued (12,600 s slot); fb may need a second slot.
06:53 Lean 9.77 arm, my order: e7 = --plyempty 0:7,1:7,2:6 at every tile sum (live binary luck_v22g, no new code), from 28672 against the
existing ml3_base files (seeds 150-153), 4,000 arm games only (about 15 to 30 min of card), slot N/mle7.sh at value 57 ahead of mlgd and mlfill.
Fixed read once at 4,000 pairs. Prediction: measured gain 35%, flat 55%, loss 10%; size +0.2 to +0.6 if it gains. Then mlfill (fb in
20480-28672 tells whether the same depth pays earlier). If e7 gains, the next arm is e7 from empty.
07:01 Coordinator: A's position test (342 boards 10 and 30 moves before band deaths in 16384-28672, --plyempty 0:7,1:7,2:6,3:5 against
rung 4): +0.29 +- 0.29 from 10 moves before, -0.49 +- 0.42 from 30, at 1.8x the time. My odds move: fb gain 20% -> 12%, fa 25% -> 18%,
e7 (from 28672, another band) stays 35%. Order unchanged: e7 (value 57), mlgd, mlfill (56). The leaf extension at the fill goes after
fa/fb at value 52, whatever they read (it reaches fills inside the tree, which a root gate does not test).
07:02 MERGED into live: runs/data_far_fastgpu.patch (ae0146b4, far-row leaf term on the card + the guard on unimplemented G2048_LEAF*)
and runs/data_gpushare_fastgpu.patch (b7bf99af, G2048_GPUW shared weights). src/fastgpu.rs 2d4008bd -> b0004983, kernels/fastleaf.cu
303d694a -> e504143a (old copies in S/fastgpu.rs.pre_merge, S/fastleaf.cu.pre_merge). Checks: the data agent's card checks of each patch
(DATA.md 13 and 14); mine on the combined tree (crate22, luck_merge): nothing set on the stand-in = live bytes (30 games from 28672), the
guard refuses G2048_LEAFBLK with exit 3. Live tree builds clean (N/luck_merge2 from live src). Still to do before a live binary: one card
check of the combined build (nothing set = live bytes), by the networks agent at the head of its next card slot.
07:09 Card check of the merged source passed (networks agent): luck_merge2 (md5 a211420fe3d4) = luck_v22g bytes on the card, nothing set, 30 games from 28672, both md5 418f445e50db, --gpuflight with 27,547 requests in both. A live binary can be built from live src.
07:10 e7 read (fixed, once, 4,000 pairs from 28672, seeds 150-153, against live g1h): --plyempty 0:7,1:7,2:6 -0.13 +- 0.52 luck-adjusted,
-0.35 +- 0.58 plain (266 gained, 280 lost). Flat: not adopted, not closed. Prediction (gain 35%): wrong side of flat. Stages: 32256-32512
-0.53 +- 0.27, 32512-32768 +0.42 +- 0.83, the others within 0.2. 1,636 of 4,000 game ends change, against about 100 for ps1/ps2: the
deeper search at 0 to 2 empty cells changes many games but not the win. The new luckfit check warned (main column 0.814 on the same games):
the deeper search reads luck with other numbers, and the luck-adjusted +- (0.52) is barely under plain (0.58). 4,000 arm games took 856 s.
With A's position test (+0.29 +- 0.29 and -0.49 +- 0.42), depth on nearly full boards is now flat on three reads. fb odds stay at 12%.
07:12 Live binary for shared card weights: $M/bin/luck_v23 (md5 a211420fe3d4) = live src after the merge, the same file as the card-checked
luck_merge2. Asked the networks agent to point player.conf at it. Arm binary N/luck_v23x (4db463f3491e) = luck_v23 + MAXLAMD + PLYSUME
(crate23; one fastgpu hunk refitted by hand), stand-in check N/v23xchk.sh queued (nothing set = live, D 2000 = luck_g1hd, fb = luck_fill).
Asked scheduling for SLOT_GSHARE=1 in slot.sh (--gpu 900 --gshared f94:5800). GPUWAIT (with data): planner clients 300 s (q.py), code
default 3600 kept (it is also the flight's card-room wait); a separate handle wait offered to data. Declined the coordinator's e7 follow-ups
(table 8 skipped: the other stages are flat and the last stage is ps1/ps2, flat; e7 on t8w: after t8w's second seed).
07:12 t8w second seed (coordinator): plain +0.50 +- 0.76, common column -0.18 +- 0.81; both seeds plain +0.10 +- 0.53, common +0.53 +- 0.55. Not a gain, so e7 on t8w is dropped. The first seed's own-column +1.41 and the second seed's common -0.18 fit the one-draw reading of the luck audit.
07:12 player.conf now BIN=$M/bin/luck_v23 (networks agent; conf md5 9debdcfc, old conf in scratchpad/player_pre_v23.conf).
07:13 mlgd read (it landed at 02:53; my waiter was missing, read now, once): near-death gate D 2000 against live g1h, 4,000 pairs from 28672:
-0.21 +- 0.25 luck-adjusted, +0.10 +- 0.32 plain (83 gained, 79 lost); stage 32512-32768 +0.11 +- 0.83, all earlier stages 0.00 (the gate acts
from 32512 only, as built). Flat: not adopted, not closed. Prediction (gain 35%): flat. Lean 9.73's +6.31 on the exact model does not show on f94.
07:15 First two-job card test on real arms: mlfill.sh (one slot) replaced by N/mlfill2.sh in two --gshared clients (SLOT_GSHARE=1, --gpu 900
--gshared f94:5800): group a seeds 160-161, group b 162-163, each base (player_live7.conf = live on luck_v23), fa, fb (luck_v23x). Same arms, same
seeds, same fixed read (4,000 pairs per arm, once, by the group that ends last). Each slot starts with a 6-game card check of fb on the shared
weights against the stand-in bytes, and waits for v23xchk. Card use every 10 s in mlfill2_{a,b}.smi. Keeper N/mlfill2_keep.sh requeues a group
that exits early (3 times at most). Reference for one job: gb_f94, 1,000 games from leaf_f94_16384 in 757 s of GPU (rung 4, 2 cores).
Prediction: 1.2 to 1.5 times the games per second of one job, card use 85 to 95% against 63 to 78% for one job.
07:30 v23xchk passed: luck_v23x nothing set = live, D 2000 = luck_g1hd, fb = luck_fill (stand-in). The mlfill2 slots may start.
07:56 Lean 9.78 and coordinator: the leaf extension at full leaves is predicted flat on f94 (70%; the tunnel meets exact deaths 100 to 500 times more often). It stays unbuilt behind fa/fb, at value 50 at most when built, never ahead of network card work. My odds for it: gain 20% -> 12%.
08:15 Card rule of 08:14 (scheduling): every card job through the shared f94 server; SLOT_GSHARE=1 default (--gpu 600). My livepair2 (ub, frozen on luck_v22n_up, 9 of 16 seeds, fixed read at 8,000 pairs) requeued with SLOT_GSHARE=0 (--oldbin) at value 52, so it runs only in gaps and never holds the card ahead of shared work. The mlfill2 pair keeps --gpu 900.
08:45 THEORY 9.79, the plug leaf term (my method). G2048_LEAFPLUG=P:LO in search::lv after the far row (CPU) and in the card's leaf hook
(fastleaf.cu, repr_far.rs FAR_CU: leaf_plug), listed in CARD_LEAF_OK. Plug = an edge line reading from a corner 16384 8192 4096 then a 2 or 4
(8 orientations), tile sum >= LO; value - P (one f32 subtraction, __fsub_rn on the card). crate24 = live src + this only, binary N/luck_plug d6feb6aa8349.
Size: 11.5 points of P x 66,000 points per unit of P (live games from 28672: mean score of a win 110,288, of a loss after 31744 43,620; f94 values
are points) = 7,600 points; arms 0.5x 3,800, 1x 7,600, 2x 15,200, gated from 31744.
Pool N/p31u.bin: the 1,301 distinct boards of the four 31744 arrival pools (7,392 boards, mostly repeats); none of them holds the plug at
arrival (it forms later in the stage). Pairs N/mlplug.sh as two --gshared clients (seeds 180-182 and 183-185, 1,301 games each): fixed read once
at 7,806 pairs per arm. Byte check N/plugchk.sh queued; each slot starts with a 40-game card check of 1x.
Movers: from 28672 the envelope table plays 16% of all moves (tile sums 30656-35250) and frames 5.5 moves a game. On envelope moves the term
cannot act; if the read is small, the next arm sends plug boards past the envelope to the search.
Predictions: some size a measured gain 30% (best guess 1x, +0.3 to +0.8), flat 60%, a measured loss at 2x 25%.
08:51 First two-job card window (networks agent's two --gshared clients, luck_v23, forced games, 2 cores each): card use 96% mean (min 92%) over 30 samples of 10 s, memory 6,715 MiB (server 5,726 + 2 x 470). Each client uses 38% of its threads: the card is the limit now. Against one job before: 63 to 78% card use. Games per second against one job comes from mlfill2 (same work timed alone in gb_f94 and the mlf seeds); queued behind the 85% third-client rule.
09:12 Lean 09:12 replay (coordinator): one move before the plug forms (631 boards), the plug move wins 66.7% against 35.9% for the best safe move; the plug is the survival move at its onset. My call: keep mlplug as queued (a fixed read of what a leaf penalty does, about 1 h of card, and the slots wait behind the networks pair anyway). Predictions revised before the read: a measured gain at some size 30% -> 12%, a measured loss at 2x 25% -> 60%, at 1x 35%.
09:22 Plug arms cancelled (Lean 9.80: two and three moves before the plug every other move loses 13 to 22 points; the squeeze starts earlier). Nothing to kill: both mlplug slots had started at 09:05 and exited at once (plugchk not passed yet), and they are not requeued. plugchk passed afterwards (P 0 = live, P 7600 stand-in = CPU path, 5 of 40 games changed); luck_plug stays in N for later use. mlfill2 group a runs as a shared client since about 08:59; group b waits for the third-client rule.
09:24 Data agent's layout proxy (DATA.md section 15): free sector-offset bits per tuple give 9.823 sectors a warp load against 10.653 live (0.922); L2 pinning at best 2% of the kernel. Call: measure the 0.922 once, in the same low-value slot as gprof.sh, after the networks queue. Prediction before the run: the value kernel gets 3 to 5% faster (the 7.8% sector cut is an upper bound, because part of the kernel is not memory-bound). Card games per second gain = that times the value kernel share from gprof. Adopt only if bytes match file order and the kernel time drops with no loss elsewhere.
09:30 gprof.sh queued as a shared-client slot at value 45, below every networks job and mlfill2. The data agent's WPERM patch is runs/data_wperm.patch (143584875f1e), with its own bench data_1123_092809 (tables 2 and 5, file order against permuted). If that bench gains, the player byte test with WPERM=1 needs either a whole-card slot or a permuted server key. I decide which when the bench reads.
10:10 mlfill2 first hour (net/mlfill2_a.smi, 428 samples, 08:56 to 10:07). The two groups never ran together: group b got the card only at 10:07, when group a ended. Group a ran beside one networks shared client. Correction: two shared clients keep the card at 64 to 66% mean use (13 to 17% of 10 s samples above 85%), not 96%. 96% was a peak sample. One client with the server: 49% mean. So the card is not the limit with two clients. Group a times: base 852 and 550 s, fa 701 and 636 s, fb 807 and 726 s on seeds 160 and 161. Base moves 1.5x between seeds with what runs beside it, so these wall times give no fa or fb speed read. The 4,000-pair read is still the measure. Group b (value 56) is cancelled through q.py and requeued at value 44 by net/mlfill2_keep44.sh, behind the networks jobs. The networks GPU jobs (57, 58) wait on system RAM (declared 10 and 12 GB, -1.1 and -9.1 GB short), not on my slot: cancelling b freed only about 1.6 GB real. gprof.sh (value 45) took the freed client place at 10:10.
10:12 Scheduling reload 10:11:57: shared clients on 1 core again; the third-client gate reads the mean card use over up to 10 minutes. To check: games per second of a 1-core client against the 2-core runs (group a, 08:56 to 10:07), from the gprof.sh wall times.
10:13 Card profile (net/gprof.sh, 10:10 to 10:12, one shared client of luck_v23, 200 games from 28672 seed 41, then 100 games seed 42 under nsys). It was not alone on the card: a networks shared client ran beside it, so the event times include that context's time slices.
- Server steps by CUDA events (200 games): busy 51.3 of 51.8 s. Collect 4.2, upload 3.2, zero 5.2, insert 7.3, sort 5.3, value 8.3, combine 5.4, download 0.8, send 0.4 s (40.1 s in steps). 5,909 server requests, 472,661 distinct leaves a request.
- Kernel time by nsys (100 games, 14,472 requests): 4.82 s in all. ch_value_p 50.6%, ch_insert_c 20.2%, ch_combine_p 17.8%, scatter 3.2%, scan_a 2.8%, hist 2.6%, rest 2.8%.
- Reading: kernels run about 9.6 s for 200 games against 40 s of server steps. So about three quarters of the server's step time is not kernel execution. It is launches, synchronisation, the zero step and the other context's slices. This gap is the largest card-side cost, and it fits the 49 to 66% mean card use.
- WPERM ceiling: 7.8% of ch_value_p is about 4% of kernel time and about 1% of step time. Worth one bench and no more.
- Mistake: nsys fetched symbol files from debuginfod.ubuntu.com (DEBUGINFOD_URLS is set in the user's environment), 44 files, 5.8 MB in ~/.cache/debuginfod_client. That breaks the no-download rule. gprof.sh now runs nsys with DEBUGINFOD_URLS empty. I leave the cache in place: it is not my file to delete, and the user decides.
- Next lines on the gap (predictions before any build): fold the zero step into insert, and capture the per-request launch sequence as a CUDA graph. Both keep the same bytes. To settle the split first: the same profile run alone on the card.
10:23 Correction to the 10:15 profile reading. gprof.sh ran G2048_GPUPROF=1, which syncs the card after every step (about 0.5 ms of sleep each, as the comment in fastgpu.rs says), so its step times are inflated. The nsys run had no step syncs. Its split for 100 games: server busy 13.8 of 16.1 s; card work 5.8 s (kernels 4.82, DtoH copies 0.71, HtoD 0.13, memsets 0.12); host API calls besides the waits 2.1 s (14,472 x 11 cuLaunchKernel at 6.9 us = 1.09 s, 4 memsets a request 0.59 s, uploads 0.40 s); other host work about 2.2 s. The rest, about 3.7 s, is the card idle while the server waits in cuMemcpyDtoH, from the other context's slices and the gaps between dependent launches. So the gap is about 40% of server time, not three quarters. gprof_alone.sh now uses G2048_GPUPROF=2 (card events) and adds the copy and API sums.
Zero fold: the memsets take 0.12 s of card time per 100 games and 0.59 s of host calls. As graph nodes their host cost goes, so folding them into insert adds nothing on top of the graph. Not built.
CUDA graph, built: crate25 = live src + G2048_GRAPH=1 (fastgpu.rs: struct Gr, a blocking stream of the server's own, the steps from the dk zero to the combine captured in relaxed mode, cuGraphExecUpdate_v2 on the previous graph, a new instantiation when the shape changes; every allocation made before the capture; off under G2048_GPUPROF and G2048_LEAFDUMP; cuda.rs: Kernel::raw). Binary N/luck_graph 939b64c4b86c; diffs S/graph_fastgpu.diff, S/graph_cuda.diff. Check N/graphchk.sh runs at the end of the alone slot: bytes of luck_v23, luck_graph off, luck_graph on (100 games of 28672 seed 7), then off, on, off, on at 200 games.
Prediction before the run: same bytes (odds 85%; the same kernels, arguments and order). Server busy per game -6 to -12% (host launch and memset calls about 1.7 s of 13.8 drop to about 0.5 s, and the gaps between nodes shrink). Wall per game on the alone card -3 to -7%, since the CPU side overlaps part of the server time.
10:31 MPS trial (user approval of 10:45, relayed by the coordinator): net/mpstrial.sh queued as speed_1123_103018 (4 cores, 12 GB, --gpu 7400, value 59; requeued as speed_1123_103403 after 7600 could never fit). It runs its own f94 server from a scratch handle and two clients of luck_v23 (300 games from 28672, seeds 51 and 52, 2 cores each) in four phases: time-sliced, MPS, time-sliced, MPS. The MPS daemon runs under our user with its pipe in S/mps; the compute mode stays Default. Byte check across the phases. I stopped mlfill2 b (value 44) so the card drains; keeper44 requeues it. Commands in runs/SCHED.md. Prediction before the run: same bytes (odds 90%). MPS raises card use from 64 to 66% to 80 to 90%, and cuts wall per 600 games by 10 to 25%, because the two clients' kernels then overlap in place of taking time slices.
10:46 MPS trial, first run (speed_1123_103403, 10:35 to 10:43): MPS never engaged, so it gives no MPS read. The control daemon started but could not bind its socket. The path $MP/pipe/control is 124 bytes and a Unix socket path holds 108, so no client joined, nvidia-smi showed no mps-server, and the quit found no daemon. The four phases were all time-sliced: wall 104.8, 99.9, 110.2, 103.7 s for 600 games (noise about 5%), card use 30 to 41%. The bytes were the same across them (seed 51 bc1984173537, seed 52 ac423c84b33e). The runs were also too short: 300 games each with a 60 s stagger and a 50 s load left little overlap. Fix: the pipe goes through the short link /tmp/claude-1000/g2048mps (the daemon binds there, tested at 10:45). Each MPS phase now stops if no mps-server is on the card, and runs are 1500 games, with card use read only while both clients play. Requeued as speed_1123_104557. runs/SCHED.md is corrected. The prediction of 10:30 stands.
10:58 Sizing of the record program's search (coordinator's candidate from A): net/nodecount (crate25 src/bin/nodecount.rs, no network, cprob 0.05, chance nodes shared by board and depth, leaves counted once per afterstate as the card dedups them). 200 entry boards each of 28672 and 31744, 1.7 empty cells on average. Leaves per move, mean, 28672 (31744 within 5%):
  ply 4 none 1,772 | row 326 | big 463
  ply 5 none 5,487 | row 621 | big 996
  ply 6 none 8,871 | row 915 | big 1,561   (live is ply 6 at 0 or 1 empty cells and ply 5 at 2: --plyempty 0:6,1:6,2:5)
  ply 7 none 11,747 | row 1,153 | big 2,060
  ply 8 none 14,700 | row 1,486 | big 2,679
 Cuts: row = no move that changes a cell of the largest tile's row; big = none that changes the cells of the two largest tiles; both allow a merge with reward of at least the second tile, and keep all moves when every move is cut (as the freeze).
 Reading: on these boards cprob 0.05 already bounds the tree, so plain ply 8 costs only 1.66 times live ply 6. Row cut at ply 8 costs 0.17 of live, big cut 0.30. Depth 8 is affordable today; the structure cut is not needed to pay for it.
 History of the same idea: the structure cut plus depth is technique T1 (--tfreeze, JOURNAL 2026-11-20 12:49 to 15:41): from 31744, freeze plus one ply +0.33 +- 0.35; from an empty board, freeze -1.04 +- 0.29 and freeze plus one ply -1.54 +- 0.50, closed. The 16384 corner freeze from 16384 to 24576 was -12.78 +- 0.85. THEORY 11.x: temporary order breaks are the lever (+10 points in the 3x4 model), and a row cut forbids exactly those. --tend (deep end search) +0.30 +- 0.38 in the whole player, closed. The untested parts are the margin cut and plain depth 7 to 8 late in the game.
10:59 Arm (b), coordinator's order: plain depth late in the game in the full live player. net/deep.sh: --plysum LO:2^40:2 with G2048_PLYSUME=0:2 (the 0:8,1:8,2:7 rule from tile sum LO, 4-ply at 3 or more empty cells), both arms on luck_v23x. Group a: from 31744, the 3,686 arrival boards (f94_3ply_31744), seeds 201 and 202, 7,372 pairs. Group b: from 28672, entry_28672 (1,856 boards), seeds 211 to 214, 7,424 pairs. Fixed read once per group (luckfit pair with the check line). Two shared-client slots at value 54.
Prediction before the run: a (31744) +0.3 +- 0.4 luck-adjusted, odds 20% for +0.3 or more. The tables decide most late moves, and --plysum +1 in 28672 to 31744 was -0.22 +- 0.39. b (28672) +0.2 +- 0.4, odds 15%. Cost 1.3 to 1.7 times the card time of base on the boards that go deeper, 1.1 to 1.3 times per game.
11:12 Star1/Star2 note for (c) (coordinator, RESEARCH.md; Ballard, Lanctot et al. arXiv 1304.6057), held until (b) reads. Three obstacles in our engine, from reading search.rs and fastgpu.rs. 1) Live max nodes are not a pure max: G2048_MAXLAM=0.1 from 32512 takes best - 0.1 (best - mean) over all legal moves (lam_mix), so a child cut by an alpha bound still changes the mean, and the cut is not exact there. Exactness needs MAXLAM off below the cut, or a bound on the mean as well. 2) The card flight collects every leaf of a request and values them in one batch. Star1 needs the values of the first children before it can cut the next, so each cut level costs a round trip. Today one request carries a whole search, so this is a different search loop, not a flag. 3) f94 leaf bounds: per-table min and max summed over 48 tables give a range far wider than the spread of real leaf values, so the stage bound cuts almost nothing. A useful bound must be measured (the range of f94 values per tile-sum band on real leaves, with a margin), and then the cut is exact only under that measured bound. Odds that Star1 pays in our engine, if (b) gains: 15%.
13:04 MPS trial, second run (speed_1123_104557, 12:44 to 13:03), MPS engaged (nvidia-cuda-mps-server on the card in both MPS phases). Two clients of luck_v23, 1,500 games each from 28672, 2 cores each, own f94 server, the card otherwise empty:
  TS1 wall 284.5 s, card use 70% | MPS1 286.1 s, 64% | TS2 284.0 s, 70% | MPS2 283.6 s, 68%. Server busy per client: time-sliced 182 to 184 s, MPS 178 to 180 s.
  Bytes: the same in all four phases (seed 51 2362d77ea1ca, seed 52 0fe40019002d).
  Result: MPS is flat on games per second (284.8 s against 284.3 s mean wall, +0.2%), and server busy is 2.5% lower. My prediction (-10 to -25% wall, card use 80 to 90%) was wrong. Reading: with two 2-core clients the card is at 70% and the clients wait on their own CPU side, so letting kernels overlap buys nothing. MPS is not kept. The daemon is stopped and the short link is removed. Dead idea, with these numbers.
  Correction: the two-client baseline on an empty card is 70% card use, not the 64 to 66% of the morning; the morning ran beside a networks client.
15:01 STRATEGY.md round 1: architecture section appended (ceiling-of-search run first, speed only as a measurement multiplier, third client).
15:08 STRATEGY.md round 2: 14 architecture ideas appended.
15:10 livepair2 (ub, frozen on luck_v22n_up, value 52, --oldbin) had taken the card at 15:00 and held a networks job (value 57) off it. Stopped through q.py and dropped, as proposed in STRATEGY round 1. Its finished seeds stay in N (lpe_*). Gap arms (strategy idea 4, net/gap.sh, --plygap 1000:8:3, same pools and pairing as deep.sh, seeds 221-222 and 231-234) queued at value 53. CPU diagnostic net/diag.sh (traces, srclog, dlog; 500 games each from 28672 and 31744 on the stand-in) queued at value 52 for ideas 6, 7, 8.
15:12 Correction to the 11:00 node count: nodecount keyed chance nodes by (board, depth). The live search keys depth 3 by cut bits, depth 4 to 7 by the exact path probability, and depth 8 and up is never shared (Search::pkey, fastgpu pkey). So the 11:00 counts over-merge at depth 4 and more, and the 1.66x for ply 8 is too low. Both tools are fixed to pkey and the count is rerunning. Also found: the flight's game tables are cleared at every new root once T1 holds over 2,048 entries (fastgpu new_root), so cross-move reuse (idea 6) is off in practice. treestat measures what it would save.
Design of idea 1, the whole search on the card level by level (G2048_CARDTREE, crate26 to come), first draft:
- Roots in: (board, depth, cprob, MAXLAM gate) for every board to move that the workers have. Scores of the 4 root moves out. Tables, frames and the envelope stay on the CPU at the root, as now. Inner-ply table masks (G2048_UMPLY) only change the root depth, so they stay on the host.
- Down pass, one level at a time. Kernel M expands max nodes into afterstates with rewards: row tables in global memory, L2-resident at 512 KB. Kernel C expands chance nodes into spawned boards: 2 times the empty cells, path probability, cut to depth 1 under cprob. Each level dedups by (afterstate, pkey) in a card hash table, which is exactly the CPU's sharing rule, so values are functions of the same keys. Children index lists are kept per node.
- Leaves: the existing value kernel on the distinct leaves of all levels.
- Up pass, levels in reverse. One thread per chance node sums its children in the CPU's order (cells 0 to 15, tile 2 then tile 4, the same f32 operations), and one thread per max node takes the max, or the lam_mix when gated. Same operations in the same order, so the same bits.
- Memory at ply 8 on late boards: 15,000 leaves and about 3,000 chance nodes a root by the old count. The rerun will raise this. At 256 roots a request that is under 4 M leaves, within the card's 1.5 GB of free memory at 2 clients.
- Order of work: (1) expansion kernels with node sets equal to the CPU tree on dumped roots, structure only; (2) up pass with bit-equal root scores on 10,000 roots against Search::scores; (3) flight integration behind G2048_CARDTREE=1, then the three-way player byte test; (4) a solve mode for the play-time last-stage solve: the same down pass run to terminal states, with anonymous tiles from the data agent's representation and exact values at the end.
15:13 Idea 1 groundwork: the flight already runs the last two levels on the card (depth-1 chance nodes: insert leaves, value, combine). The CPU walks every level above that down (ensure) and back up (fchance/fbest with f64 sums, LASTMEAN for MAXLAM). So idea 1 moves the depth-2-and-up walk and the up pass onto the card. Before building: net/perfcl.sh (a shared-client slot at value 55) profiles one card client under perf (600 games from 28672) to measure the share of client CPU spent in the tree walk against tables, frames, the envelope and the luck columns. That share is the most idea 1 can remove from the CPU bound.
15:17 Idea 1 design decision with the data agent: dedup per level by sort, unique and lower_bound on (afterstate, pkey), not a hash, for both the search and the last-stage solve. NVRTC has no thrust, so the radix sort is built from the existing bucket pieces (ch_hist, ch_scan_a/b, ch_scatter), LSD over 8-bit digits. The solve state is the data agent's u64 with tiles of 2048 and up relabelled as blocks 12 to 15 (src/bin/repr_solve.rs relabel, canon), so the move tables and syms() work unchanged. The frontier is valued by f94 through the leaf kernel: score mode first, win mode after calfit.
15:21 WPERM control (data agent, repr_wlbench, card idle): file order 48 registers 0.273 ms a request; WPERM code with identity offsets, 106 registers, 0.255 (0.935); WPERM with the sector layout 0.236 (0.867). The layout alone is 0.927 (the CPU proxy said 0.922). 0.935 comes from code generation. Bits: 0 of 6.6 M leaves differ. Next: the data agent benches the live kernel with --maxrregcount 64, 96 and 128 (a no-byte-change form of the 0.935), and the WPERM player byte test goes into the next whole-card window.
15:26 Networks agent's spread signal (G2048_ALTCV in tdalt: relative spread sd / max(|mean|, 1) of f94's 64 lookups flags the wrong 1-ply pick on 52 to 68% of disagreement boards in tables 0 to 7, inverted in 8 and 9). Built the search-side test: G2048_LEAFCV=K:LO:HI in kernels/td.cu value() (flight compile option, in CARD_LEAF_OK), leaf value minus K x relative spread for tile sums in [LO, HI). Binary N/luck_cv (b88d6f694cdf) = live src + the hook (crate27). Arm script N/cvarm.sh (groups a, b; seeds 241 to 244, 1,000 games of leaf_f94_16384 each; base = luck_cv unset; check K = 0 equals base bytes on 40 games first). K values come from N/cvstat (spread and 1-ply gaps by pool), queued. Prediction before any game: the root signal is weak (52 to 68% against 50%) and a search already averages 4 plies of leaves, so the most likely result is a change within +-0.5 points; a gain, if any, at the K whose penalty difference between sibling leaves is about a tenth of the median 1-ply gap.
15:28 cvstat (f94, legal-move afterstates by pool): median relative spread 14 to 23; median |cv difference| between best and second move 3.3 to 5.7; median 1-ply gap 148 (16384 to 20479) to 3111 (31744). A tenth of the gap over the cv difference gives K from about 3 to 30, so the arms are K = 3, 10, 30 (N/cvarm.k). Two slots queued (SLOT_GSHARE=1, 6000 s, value 55): cvarma, cvarmb.
15:36 Alarm speed_1123_151925_2697879 (signal 6 at 15:20): my first cvstat run. It hit the guard at src/net.rs:361 (f94's 11 tables with G2048_SUMSPLIT, TIGHT and TMAP unset), and panic = abort in Cargo.toml turns that into SIGABRT. It was not a crash of the LEAFCV build or a kernel. The rerun with the layout exported (speed_1123_152050) finished. Acked.
15:41 Data agent's solve sizing (29 of 200 arrival boards of f94_3ply_31744, anonymous blocks, 8 symmetries): no board solves. Layers grow 3.6 times each (steady from layer 6). A 3M-board layer is reached after 13 layers (median), with 10.9M states in total up to that point. The win is about 512 layers away. The exact play-time solve is closed by that count. Idea 1's solve mode becomes a deep deduplicated expectimax with an f94 frontier: 1.5 GB of keys holds about 15 layers (about 14 moves), and 10.9M frontier values at the card's 23M positions a second is about 0.5 s a board. That is too slow for every move, but it fits critical moves (the 31744 arrival, the corner exit at 16384), and it is about 3 times deeper than the live rung 4. The level engine (sort, unique, levels) is unchanged. Only the up pass differs: chance nodes average and max nodes take the best, with no win terminal inside 14 moves.
15:41 Coordinator: yes to the deep deduplicated expectimax on critical moves. The triggers are now (1) the 31744 arrival, (2) the 16384 corner exit, (3) any root in 20480 to 31744 where survive::survival_of_moves(t, b, n) gives the move to be played (the table's forced move included) a survival below 1. Lean's fact: losses there turn in the last 2 to 4 moves (survival 85% at 8 moves out, 40% at 1), and tables force the move on about 70% of those boards. So the deep search must also be allowed to overrule a masked-table move. With 14 moves of depth, deaths inside the horizon are exact terminals (value 0), and that is where this engine adds what rung 4 cannot see. First measure, before the engine: the trigger rate per game, from traces (a count of roots with survival below 1 at n = 4 and 8). It sets the cost per game at 0.5 s a trigger. A second frontier may come from data's retry: stage-goal success with a capped small sum.
15:43 Dead idea, with its numbers (data agent, repr_wlbench WL_REGS, card at 72% from other jobs, cycles 1 to 3 agree to 0.3%): --maxrregcount on the live file-order kernel. Live 48 registers, 16 spill bytes, 0.276 ms; 64: 0.305 (1.107); 96: 0.296 (1.072); 128: 0.294 (1.065). All bit-exact and all slower, because spill rises with the register cap. The 0.935 code-generation part comes from how the idx4 arithmetic schedules the loads, so it is taken only with WPERM (player byte test in the next whole-card window). Solve: the stage-goal form (success = the next cascade tile, failure past small sum + 96) is finite. Goal 64 took 14.8M and 10.1M states over 49 layers on 2 boards, with a peak layer of 0.75M; layers saturate, then shrink. Goal 32 took 0.25M, goal 16 took 8k. If goal 128 fits under 60M on the 29 boards, the critical-move engine becomes an exact stage-goal solve: goal reached = terminal 1, past the cap or dead = 0, no f94 frontier. The level engine is unchanged; the up pass gains the two terminals.
15:45 Data agent: on 31744 arrival boards the early cascade goals are certain (goal 32 has exact value 1.000000 with every move at 1), so those solves never change a move. The solve job now targets the final 2048 goal on the near-win pools (btb_sum32700, btb_sum32740, btb_over32766, 10 boards each), with small-sum caps of +64, +128 and +256. A cap of +32 gives value 0 on every move in 1.1M states. Per board it prints the peak layer, the totals, the layers, the exact value and the 4 root move values. The comparison with rung 4 is run only where the root moves differ. Engine consequence: trigger (3), survival below 1 near the win, is the one that matters; triggers (1) and (2) are for sizing only.
15:48 nodecount rerun with the live search's pkey keys (cprob 0.05, 200 boards a pool, mean 1.7 empty cells). Leaves, mean, no structural cut: entry_28672: ply 4 1772, 5 5487, 6 8970, 7 11929, 8 15158. entry_31744: 1861, 5724, 9525, 12535, 15892. Ply 8 over ply 6 is 1.69 and 1.67 times the leaves. The v1 count (1.66) was close, so the over-merge of deep chance nodes did not bias it much. Growth per ply falls from 3.1 to 1.3 because cprob 0.05 prunes the deep branches. Read: on these crowded boards ply 8 costs about 1.7 times the live ply 6 in leaves, and the wall cost follows the leaves on the card. The row cut keeps 10% of the ply-8 leaves and the big cut 18%.
16:21 Lean 9.83 via the coordinator: in 20480 to 31744 the moves near death are already right. The played move survives 73.2% against 59.7% for the best alternative, and masked tables force about 70% of them correctly. Losses there are spawns onto boards that are already full. Lean predicts the deep arms from 28672 at +0.0 to +0.3 in that band. Decision: the survival-below-1 trigger in 20480 to 31744 is demoted to a counted control (trigrate still reads, for the record). The deep search build targets the 31744 arrival and the stage after 31744, where Lean puts about 17 points of loss, with data's final-2048 stage-goal solve on the near-win pools as the exact frontier there.
16:45 trigrate (deep-search trigger rate in 20480 to 31744 on trace_player_20261117) did not run. My own timeout of 3000 s ended it while it waited for cores. I am not requeueing it: Lean 9.83 shows the moves near death in that band are already right (played 73.2% survival against 59.7% for the best alternative), so the trigger is demoted and its rate no longer drives any build. The tool stays at N/trigrate if a later reading needs it.
18:28 Merged scheduling's --follow TRACE:OUT:LO into src/bin/luck.rs (runs/sched/follow_anti.patch f7631935b5 with --anti removed: measured no gain, scheduling agreed). Base 938aa6740d, result 2bbacbcec867. Checks on the build N/luck_fol2 (87d348f7fdf8), CPU, 12 games of entry_28672 seed 7, live conf: (1) no flags = luck_v23 bytes (9931d9f4ed); (2) --follow 31744 = its base; (3) --trace --tracex = plain; (4) gated arm --plysum 31744:2^40:1 full = --follow bytes (0f3a2d4ffb), and that arm differs from the base, so check (4) is not empty. perfcl (perf on one card client, 600 games from 28672, alone with the server): GS::ensure 48.1%, fchance 15.9%, fbest 10.5% of client CPU, so the CPU tree walk is 74.5%; malloc and free 4.5%. The card server was busy 68.8 s of 174 s (40%). The client CPU walk is the limiter of a client, and idea 1 (the walk on the card) targets that 74.5%.
18:33 Idea 1 step 1 built: G2048_LEVELWALK=1 (crate29, N/luck_lv 99a099be723e) walks the tree of GS::scores and choose_v by levels on the CPU. Each chance node of depth 2 or more is expanded once, with its 8 children per empty cell and their rewards noted. The up pass reads them in the fchance order, with the same f64 sums, LASTMEAN and lam_mix. Depth-1 values come from T1 first, then one request; values of depth 2 and up are written to T2 as fchance writes them. Only for fz = 0 and ply 4 and up. It is the algorithm the card kernels will run, so its byte check is the structure and up-pass check of steps 1 and 2. Queued N/lvchk.sh (card slot, value 56): 100 games of entry_28672 seed 7, off on off on, same bytes, wall and CPU of each. Prediction: same bytes; client CPU down by 20 to 35%, because the up pass no longer expands and the hash work of T2 drops to one put per node; card work unchanged.
18:38 lvchk (card, 100 games of entry_28672 seed 7, off on off on): all four the same bytes (b4d82e9809), so the level walk's structure, keys and up pass equal the recursive walk bit for bit (idea 1 steps 1 and 2 on the CPU). Wall: off 32.4 and 33.5 s, on 31.5 and 29.9 s, so about 6% faster; card busy 10.9 s against 10.7 s, requests 14761 against 14759. CPU from bash times read 50 s on every run, too coarse to use. Prediction (20 to 35% less client CPU) missed: the second expansion was not the main cost of the walk. Queued perflv.sh: the perfcl profile again with the level walk on (600 games, seed 41, so also a 600-game byte check against perfcl's luck_v23 output), to see what the card port has to remove.
18:39 cvarm try 1 (18:27 to 18:34): the K = 0 check stopped both slots. K = 0 did not differ in play: its kernel did not compile, because tsumd sits under an #if that the flight does not take (k.cu(253): identifier tsumd is undefined). Fixed with an inline tile sum in the LEAFCV block; luck_cv rebuilt (4c2de70c5c74); both slots requeued. Lesson: a new kernel option gets a compile run on the card before its slot (the K = 0 check caught it, but it cost two slot starts).
19:14 perflv (level walk on, 600 games of entry_28672 seed 41): the same bytes as perfcl's luck_v23 run, so the level walk is exact on 600 games. Wall 181.5 s since the GPU was ready, against 174.0 s (card busy 65.7 s against 68.8, two different card loads). Profile: lv_scores 48.2%, ensure 20.7%, fchance 3.5%, fbest 2.8%, so the walk is still 75% of client CPU. Reading: (1) the walk costs the same done once by levels as done twice by recursion, so its cost is the node expansion itself (spawned, mv4, keys and hash lookups), and only the card port removes it; (2) 20.7% of ensure is not the search's own tree: it is luck's state_vp and prepare_after (luck columns), whose roots do not find the search's T2 entries. The card port must serve those calls too, or they keep a fifth of the client. Dead idea, with its numbers: the level walk on the CPU as a speed change (+0 to 6%, inside noise); it stays as the reference of the card kernels.
19:17 Coordinator: take the 21% first. Cause found: luck gives the spawn boards of the played afterstate the probability (p / ne) as f32, rounded from f64, while the search's fchance computes 1.0f32 * p as f32 / ne as f32. The two differ in the last bit for ne = 3, 5, 6, 7, 9, 10, 12, 13, 14 (tile 2), and chance nodes of depth 4 to 7 are keyed by those bits, so luck's state_vp and prepare_after never find the search's nodes there and walk again. Built G2048_LUCKPQ=1 (N/luck_pq 1fc1683bea3b, crate30): luck_pq(p, ne) in fastgpu.rs, used by luck's state_vp call and by prepare_after. The probability only decides cuts, so values change only if a cut threshold (cprob 0.05) falls between the two numbers. Check N/pqchk.sh (card, 600 games of perfcl's entry_28672 seed 41, off on off on, every .out against perfcl's luck_v23 bytes, perf on the first on). Prediction: same bytes; ensure falls from about 21% to under 5%; wall 15 to 25% less.
19:31 pqchk (card, 600 games of entry_28672 seed 41, off on off on): all four the same bytes as perfcl (luck_v23). But the walk stays: ensure 46.5%, fchance 16.2%, fbest 11.4% with G2048_LUCKPQ=1, requests 43734 and 43624 against 43973 and 43925 (0.6% fewer), and the wall is inside noise (176, 164, 154, 160 s). Prediction missed: the f32 mismatch was real but not the cause of luck's walks. Next, measured instead of guessed: N/luck_ens counts ensure calls, the calls that walked and the nodes popped, by caller (scores, choose_v, state_p, after_v, prepare_after), on 200 games (enschk.sh, queued). Suspect: moves chosen by tables or frames, where no search ran, so prepare_after walks the full tree of the played afterstate for the luck column.
19:57 diag + diagana read (CPU stand-in, 500 games each from 28672 and from 31744 arrivals). (a) dlog, ply 6/5 on 0 to 2 empty cells against ply 4: the deeper search changes the move on 20.8 to 25.1% of boards at 28672, 18 to 22% at 30720 to 32256, 11 to 14% at 32512. (b) treestat on the 31744 traces (every 5th board): 23.0 to 24.3% of a root's leaves (11.5k a root) and 16.4 to 17.8% of its chance nodes (1.6k) were already in the previous move's tree. A cross-move table (idea 6) can save at most about a fifth of the leaf work and a sixth of the walk. (c) Only 12.0 to 12.6% of the 64 f94 reads per leaf are distinct within one root's tree, so 87% of the weight reads repeat inside a root. That is the room for partial evaluation of f94 (idea 8) on the card, where the leaf kernel is bound by L2 misses.
19:57 Techniques agent A: the record program's deep pruned search, played in full from 240 of our 30720 afterstates (one free thread per game), wins 66.1% where our games won 81.8% from the same boards (121 games, -15.7 +- 5.2). Its depth plus locked-block pruning does not beat our 4 to 6 ply on our frame. The lock stays a speed device only: it keeps about 32% of the 4-ply leaves, and a locked 5-ply tree costs 1.3 to 1.9 times the plain 4-ply. For my plan: A's lockcount play flag stays closed as a strength line. As a speed device, it competes with the card walk, and comes after it.
20:41 THEORY 9.86 CUT/OFF leaf penalty (G2048_LEAFCUT=CLO:CHI:OLO:OHI, src/repr_cut.rs, N/luck_cut 3bb8fc9df380): 0 mismatches of 30,000 vectors on the CPU port and 0 on the card's cut_flags. Shares in the live traces (dg28, afterstates with a 16384 and no 32768): CUT 6.33% at 28672 to 30719, 2.18% at 30720 to 31743 (67% from 31744, outside the gate); OFF 0.07 to 0.33%. Mean f94 value: 188716 (24576 to 28671), 177373 (28672 to 30719), 181069 (30720 to 31743), 158930 (31744 and up). Points at x1 (the coordinator's win-probability penalties x the stage's mean f94, approved): CUT 0.01 x 177373 = 1774 and 0.05 x 181069 = 9053; OFF 0.05 x 177717 = 8886 (24576 to 30719, weighted) and 0.475 x 170216 = 80853 (from 30720). Arms queued (value 56): cutarm_cut (split28672, LO 27648, 7200 s) and cutarm_off (own23552, LO 23552, 10800 s), x1 and x2 each, 5000 games seed 51. Lean's odds: 35% for +0.3 or more. My prediction: CUT within +-0.5 at both scales, with first differences mostly search moves; OFF almost never fires (0.3% of afterstates), so its arms should leave the base on few games.
20:44 enschk (200 games of entry_28672 seed 41, G2048_LUCKPQ=1; the bytes equal perfcl's first 200). ensure calls by caller: scores 151361 (148935 walked), choose_v 22685 (22598), state_p 2245488 (658210), after_v 0, prepare_after 377466 (195421 walked). The node counts are not usable: a game yields inside ensure, and the other games' nodes land in its count. Reading: 377k moves, 174k of them searched (scores or choose_v), so 203k moves (54%) were chosen by a table, a frame or the envelope with no search. On those, prepare_after walks the full tree of the played afterstate for the luck column (195k walks, about the number of unsearched moves). That is the 21%. It is real work for the luck column, not a cache miss. So no byte-neutral fix exists on the CPU: the values must be computed. Two ways remain: (a) the card walk (idea 1) removes that CPU cost along with the search's, bytes unchanged; (b) the luck column of an unsearched move valued at a lower depth changes the luck-column bytes, not play. That is a measurement choice for the coordinator. G2048_LUCKPQ stays unmerged: it is byte-neutral on 800 games but buys 0.6% of the requests.
20:45 Networks' defect (flight, every board from 30720 on the CPU searcher: 'a game did not finish' after 8 of 16 games). Cause: par_games let a worker leave its loop when all its groups were empty and no request was out, without checking that every game had started. Games that never ask the card end in their first turn, so after one turn each worker had empty groups and left: 2 workers x 4 games a group = 8 of 16. In live play games ask the card on every move, so a group is never empty while games remain, and live is not hit. Fix (crate32, N/luck_pgfix 8543c8385a99): the loop also needs next >= games to end. Which worker plays a game changes no byte. Check N/pgchk.sh queued: the repro on the shared build and the fixed build, fixed flight against PLAYER_FLIGHT=0, and 100 live games against lvchk's bytes.
20:47 Coordinator's call (b): measure the shallow luck column, then decide by cost per unit of error. Built G2048_LUCKSHALLOW=D (crate33 = luck_cut + flag + the par_games fix; N/luck_ls 6fdb799e3679): GS notes the last board scores, choose_v or choose was asked for, and when the board to move was not searched, the luck column values the afterstate's spawns at depth min(D, PLY - 2). Queued N/lsarm.sh (value 55, after the CUT/OFF slots): base against CUT x1, 2000 games of split28672 seed 52, full and shallow (D = 1) columns, each run timed, luckfit both ways. Rule: adopt for screens if (se_new / se_old)^2 x (cost_new / cost_old) < 1; headlines keep the full column. Prediction: cost per game 15 to 20% lower; se up by 0 to 10%; ratio about 0.85 to 1.0.
21:17 Idea 1, the card walk, steps 3a and 3b built. Wire: G2048_CARDTREE=1 makes the flight send roots as quads (afterstate, depth | prob << 32, freeze word, cprob) as kind 3 (par_games and the batcher take the stride from wire()). GS::ensure becomes ensure_card: the roots not held in T1/T2 go out, and their values come back into T1/T2, where fchance and fbest find them. The CPU walk is gone from the game threads; luck's state_vp and prepare_after use the same path. src/cardtree.rs holds the reference walk (tree_down, tree_up: the level walk with keys, freeze and fz_ok, exact). (3a) N/luck_ct 5a7a8bc34ad7: the CPU fake server (G2048_FAKEGPU=1) answers kind 3 with tree_walk; check ctfake.sh queued (20 games, off and on, against the card run's bytes). (3b) N/luck_ct1 1b863ae8d7d8: the card server answers kind 3 by running tree_down and tree_up on its own thread, and the depth-1 nodes go through the card's chain as an internal request of kind 2. Check ct1chk.sh queued (card, 100 games, off and on, against b4d82e9809). Prediction: same bytes both; 3b slower than off, because one server thread now walks for every game (the step that the kernels replace next).

21:36 Idea 1, step 4 built: the card walk in kernels (G2048_CARDTREE=2, kernels/cardtree.cu, crate36, N/luck_ct2 md5 ecd932d8b268). One table per request holds every node, keyed by (afterstate, pkey | depth << 32, freeze word), the depth-1 nodes under (afterstate, 1 | 1 << 32, freeze word) as Tree's l1 map. A slot is claimed by atomicCAS on a state word; the claimer takes the next id of its list (main list for depth 2 and up, levels in contiguous ranges; depth-1 list). The down pass runs per level as (node, empty cell, tile) threads (ct_ecnt, the scans, ct_elist, ct_expand); the depth-1 list goes through the kind-2 chain on the card in place (ch_insert_cz, the sorted ch_value_p, ch_combine_p, written into the depth-1 values); the up pass (ct_combine) finds each child again by its key, so no child lists are kept; ct_answer gives the roots. The table grows by rehash with the ids kept, the lists by copy. Host syncs: one count read per level and one block-total read per scan. NVRTC compile checked on the CPU only with the live options (N/nvrtc_chk.py, result 0): no card needed for the syntax check. The queued ct1chk slot now runs luck_ct2 off, 2, 1.
Prediction: mode 2 gives b4d82e9809 (same bytes); mode 1 the same bytes and slower than off; mode 2 faster than off by 20 to 40% wall, because the client threads no longer walk (74.5% of their CPU in perfcl) and the card was 40% busy. The risk is the per-level syncs on small requests: a request with few roots pays about 10 host round trips.

22:01 THEORY 9.86 CUT arms read (cutarm_cut, split28672, 5000 pairs seed 51, --follow, luck_cut). x1 (CLO 1774 = 0.01 x f94 left in 28672 to 30719, CHI 9053 = 0.05 in 30720 to 31743): -0.05 +- 0.13 luck-adjusted, -0.04 +- 0.16 plain (31 gained, 33 lost). x2 (3548:18106): -0.11 +- 0.14 luck-adjusted, -0.14 +- 0.18 plain (36 gained, 43 lost). The follow check kept 4890 and 4873 of 5000 games identical in both arms. First differences: 57 to 62% at table-kept moves, 38 to 42% at search moves. No gain at either scale: the CUT leaf penalty is flat, with x2 leaning negative. The OFF arms are next.

22:23 CUT visits under the CUT arms (coordinator 22:00; N/cutvisit.py on the srclogs, games that differ, from the first difference on). Port check: the Python CUT test gives 6.05% and 2.27% CUT of base afterstates in 28672 to 30719 and 30720 to 31743, against cutcheck's 6.33% and 2.18% on traces (another board set, so this is a sanity check and not a byte check). Arm 1 (x1): CUT share of gate afterstates 4.52% base, 3.40% arm, a 25% fall (61.0 to 45.9 CUT afterstates per game). Gate visits are the same (1350.6 and 1349.1 per game). Arm 2 (x2): 4.52% to 3.42%, 61.3 to 46.4 per game. Deaths: 964 and 966 lost games (arm 1 pair). The last afterstate is CUT in 75.2% (base) and 74.8% (arm). Only 5.1% and 5.2% of deaths end on a CUT afterstate inside the gate band. The x2 pair gives 75.1% and 74.4%, with 5.1% and 5.2% in the gate. Reading: the penalty steers (CUT visits in the band fall by a quarter), wins do not move, and the CUT share of deaths does not move. In the band, CUT is a symptom and not a cause. Deaths end on CUT shapes outside the gate band, where the penalty does not act.

## 23:13 Speed ideas, round 3 (coordinator 23:09: more search per second or more games per test, any field)
Where the time is now: the client walk is 74.5% of client CPU (perfcl), and the card is busy about 40%. On the card, value is 53.5% of the chain and insert 22% (16384 dump). Leaves repeat 23 to 24% across moves and chance nodes 16 to 18%. 12.5% of f94 reads are distinct. ct1chk measures the walk on the card (mode 2). Once the walk is on the card, the card becomes the limit, so the ideas below aim mostly at card time and at games per test.
1. Group-sequential paired arms (clinical trials, fishtest SPRT). Four looks at 25/50/75/100% of the pairs, O'Brien-Fleming efficacy bounds (classic form 2.024 x sqrt(4 / k), two-sided alpha 0.05: z 4.049, 2.863, 2.337, 2.024), a non-binding futility stop when conditional power at the design effect is under 10%. Alpha, beta and the effect are journaled before each arm. Flat arms stop at 50 to 75%, so a test of a flat idea costs 0.5 to 0.75 of today's. Rule lifted for designed tests by the coordinator (message after 23:09). BUILD.
2. Cross-request leaf cache on the card (database buffer pool, chess transposition table across moves). Two generations of (leaf, value) hash tables per client. ch_value_p looks a leaf up before reading f94, and the leaves of a request go in after. 23 to 24% of leaves repeat across moves. A hit costs one random read against 64-plus weight reads, so value time falls about 20% at the same bytes (the value of a leaf is a function of the leaf). BUILD.
3. No host syncs in the card walk (persistent kernels). Today every level reads its count back, and every scan reads its block totals. A cooperative kernel with grid.sync per level, or launches sized by a device-side bound with early exit, removes about 10 round trips per request. After ct1chk, if mode 2 shows many small requests.
4. CUDA graphs for the fixed tail of the chain (sort, value, combine): about 12 launches become one graph launch. Server-thread CPU per request falls. It needs fixed grid sizes, so it comes after idea 3.
5. Two requests in flight on two streams (pipelining, as GPU MCTS virtual loss keeps many leaves in flight). The down pass of request k+1 overlaps the value kernel of request k. It helps only while the card is not full.
6. Late materialisation of the depth-1 leaves (vectorised query engines). The kind-2 chain writes mine and rew, 128 words per node (384 MB at 2^18 nodes), and combine reads them back. Recomputing the moves in combine (ch_combine with hget) trades 1 KB of traffic per node for ALU. It also frees card memory for idea 2.
7. f94 partial evaluation per depth-1 node (compilers: constant folding). The leaves of one node share the cells that neither the spawn nor the move touch. Patterns whose cells are all unchanged under a move have the node's own weight row, so read it once per node and move, not once per leaf. About 30 to 50% of pattern reads on rows and columns that the move leaves unchanged. Needs a per-pattern unchanged-cell test.
8. Stage-sorted leaf buckets. Today's bucket is cells 5, 6, 9, 10. Putting the stage index (SUMSPLIT band) first makes each warp's weight block one stage's tables, so L2 sectors are shared. A cheap spec change, measured as value-kernel time at the same bytes.
9. L2 persistence window on the hottest f94 rows (hardware: cuCtxSetLimit persisting L2 and an access-policy window on the stream). The 4060 has 32 MB of L2. A per-context limit, not a system setting. Uncertain with four clients sharing the card.
10. Common random numbers deeper (statistics: CRN with branching). At the first move where arms differ, play K continuations of both arms from that position with shared spawn seeds. The information per CPU second rises on the decision that differs, and the luck of the prefix is shared exactly.
11. Second luck column from a win network (variance reduction). luckfit's variance ratio on the full player is weak (1.7 to 1.8 plain games). A column from x19x or the envelope win estimate could cut the SE per pair by 10 to 20%. lsarm measures the cost side of the column (shallow luck) now.
12. Multi-arm lockstep for leaf-additive arms (shared-scan query plans). Arms that differ only by a leaf term (CUT, OFF, LEAFCV) share the tree and the f94 reads. One walk can return K root values per request for K arms, so one run serves K arms for the cost of one plus the term.
13. Discordance-only reruns. With --follow, games where the arm never leaves the base (2 to 23%) are still played in full. A pre-pass that checks the arm's choice on the base's own boards above LO, batched as one card request per move number, skips them. Saves 2 to 23% of arm time depending on the arm.
14. Half-precision weights as a move-ordering screen (not exact). The card reads f16 f94 for a first pass, and only near-ties are re-read in f32. The player is exact only if every near-tie is re-read. A large bandwidth gain, but the bytes change unless the tie margin is proven. Listed, not built.
15. One f94 server process for all card clients (MPS was flat at 2 clients, +0.2%, 11-23 13:04). After the card walk the clients are no longer CPU bound, so MPS could matter again. Retest MPS once mode 2 is live.
Picked: 1 and 2. Idea 1 cuts the cost of every test of a flat idea, which is most of them. Idea 2 is exact, independent of the walk's check, and lands on the part of the card (value) that becomes the limit once the walk moves there.
Design for 1, written before any sequential arm runs. Pairs come in four equal looks. The statistic is z = mean(B - A) / SE, in the column the arm's design names: luck-adjusted, or plain when luckfit warns of different searches. Stop for gain if z >= c_k, for harm if z <= -c_k. Futility at looks 1 to 3: stop if the conditional power at the design effect delta is under 0.10. Defaults: alpha 0.05 two-sided, beta 0.2, delta +0.5 percentage points. An early stop frees the machine and does not close the idea, and the data is still split by where the arm acts.

23:14 pgchk read (slot 23:08 to 23:12). (1) The repro did not fail on the shared build this time: 16 of 16 games finished with no "a game did not finish". So the defect is timing-dependent, and this check does not show the fix curing it. (2) The fixed flight gives the PLAYER_FLIGHT=0 bytes. (3) The fixed build on 100 live games gives lvchk's b4d82e9809. Merged into shared src/fastgpu.rs (one condition: a worker leaves only when nextr >= games), because it is byte-neutral and the logic is plainly right: a worker must not leave while games are unstarted.

23:19 Speed idea 2 of round 3 built: the leaf cache across requests (G2048_LEAFTT=BITS, kernels/fastleaf.cu ch_value_pt, crate36, N/luck_ct3 md5 3c8829ccccfd). There are two generations of 2^BITS (leaf, value) slots. A leaf found in either generation takes the stored value. A leaf found in neither is valued and inserted, and one found only in the previous generation is copied into the current one. When the current generation is half full, the server swaps the two and clears the new current one. Counts are warp-aggregated. One 16-byte read per request feeds the log line "leaf cache: ...". At 22 bits it holds 2 x 48 MB on the card. NVRTC check result 0. The queued ct1chk now runs luck_ct3: off, CARDTREE=2, LEAFTT=22, both, CARDTREE=1, then off again.
Prediction (LEAFTT=22, 100 games from 28672): same bytes; 20 to 25% of leaves served from the cache (diag measured 23 to 24% across moves), value step 15 to 20% shorter, wall 3 to 8% shorter with the CPU walk still on the clients, more with CARDTREE=2. Risk: within one request the leaf hash already dedups, and the reuse across requests of other games in the same client may be lower than within one game.
Speed idea 1 built: luck --first K (shared src/bin/luck.rs md5 24452b72a8cc: games K .. K+GAMES-1 with absolute game numbers for pool, seed, --follow and logs) and runs/seqarm.py (group-sequential paired arm driver, the design of the 23:13 entry). Byte checks queued (N/seqchk.sh on the CPU path: plain run, chunks, --follow chunks). Shared src/fastgpu.rs also has the pgfix now (23:14 entry).

23:22 Leaf-cache sizing (coordinator: a game's next request comes back only after every other game in flight has had its turn). G2048_LEAFTTHIST=1 now keeps the request number in each slot. A hit counts into a histogram by request distance in powers of two, and the log gives the inserts per request. The ct1chk run tth (LEAFTT=22 with the histogram) gives the hit curve against distance and the inserts per round of the games in flight, and the generation size is set from that. Data withdrew its 0.0% (the dump keeps every 40th request). The 23 to 24% from treestat stands until the real stream reads. Card memory at 22 bits: 96 MB, plus 32 MB of stamps with the histogram, inside the slot's 600 MB declaration. A larger generation needs a larger declaration, so it waits for the curve. ct1chk now runs N/luck_ct4 (md5 ad272d486a6a): off, ct2, tt, tth, ct2tt, ct1, off2.

23:36 Rayon pool of the flight (scheduling's memory finding: a live card client runs 264 threads, 258 of them idle, with 144 glibc arenas of 64 MB = 1.43 GB). The games run as coroutines on cores() workers, so the global pool only serves the loads. Shared src/fastgpu.rs flight_pool now builds the pool with cores() threads, and G2048_POOLK=K restores the old size. No path of the flight plays games on the pool: par_games without a flight uses it, but then there is no card wait. envtab's region count follows the pool size and changes only where keys sit in the table, not their values. N/luck_pool (shared tree, md5 accdca78269f) is added to the queued ct1chk as runs pool and pool256 (G2048_POOLK=256), with peak RSS for every run (/usr/bin/time). Prediction: same bytes (b4d82e9809); peak RSS 1 to 1.5 GB lower; the load phase a few seconds slower or the same (the loads are I/O and table builds on 8 CPUs, not 256).

23:37 Deep arm b read (from 28672, base against +2 plies at 0 to 2 empty cells, 7,424 pairs over seeds 211 to 214): plain -0.40 +- 0.42 (465 gained, 495 lost). luckfit warns that the main column reads luck through different searches, so the luck-adjusted +0.08 +- 0.36 is not the read. The arm costs 2.0 to 2.4 times the base's wall time (1,192 to 1,367 s against 476 to 611 s per seed). With deep arm a (-0.56 +- 0.35 plain), two plies more on crowded boards gain nothing at more than twice the cost. Deep arm b is closed as a whole-game change. The deeper search changes 11 to 25% of moves (diag), so this is the case for search on the critical moves only (the 14-move deduplicated expectimax), not for more depth everywhere.

23:46 ct1chk read (slot 23:39 to 23:44, N/luck_ct4, 100 games of entry_28672 seed 7, 2 cores). All runs that played gave b4d82e9809.
- off 55.5 s wall (the first run, cold), off2 45.8 s: 14,761 requests, 11,148 depth-1 nodes per request, server busy 22.2 s of 36.8 s (1.5 ms per request).
- CARDTREE=2 (walk in card kernels): same bytes, 71.0 s wall. 22,251 requests of 187 roots, server busy 63.0 of 63.3 s (2.83 ms per request).
- CARDTREE=1 (walk on the server thread): same bytes, 56.2 s wall. 22,237 requests, server busy 45.4 of 45.6 s (2.04 ms per request).
- LEAFTT runs (tt, tth, ct2tt): did not play. The flight's G2048_LEAF* guard refused G2048_LEAFTT because it is not in CARD_LEAF_OK. My miss: the guard is the one I listed for LEAFCV and LEAFCUT.
- Pool fix: luck_pool 46.6 s, the same with G2048_POOLK=256 47.9 s, same bytes. Peak RSS 6,454 against 6,568 MB, only 114 MB lower, against my 1 to 1.5 GB prediction. Peak RSS counts the f94 file pages, so the anonymous part needs a /proc read, not /usr/bin/time.
Prediction for mode 2 missed (I said 20 to 40% faster; it is 55% slower than off2). Two causes, both measured. (1) 51% more requests: 22,251 against 14,761. Off mode leaves the interior node values of every walk in the client's T2, and later searches of the same game find them (the luck column's roots are interior nodes of the main search). With the walk on the server, only the roots come back, so those searches ask again. (2) Per request, the kernels cost 0.8 ms more than the server-thread walk (2.83 against 2.04 ms) on requests of only 187 roots. That is the host round trips: about 4 count or total reads per level, each a blocking sync. With the walk anywhere on the server, the single server thread is saturated (63.0 of 63.3 s), so the client side is no longer the limit.
Fixes, in order: (a) send back the values of the interior nodes (main list: afterstate, key, freeze, value, a few thousand per request) and of the depth-1 list into T2/T1, so the request count returns to off's. (b) One sync per level: count the empty cells of new nodes when they are claimed (atomic per depth), so the scan totals need no read. (c) Test G2048_CUSCHED=spin for mode 2, since the client CPU is now idle. (d) Add G2048_LEAFTT and G2048_LEAFTTHIST to CARD_LEAF_OK and rerun the cache.

23:50 Card walk, fixes (a), (b) and (d) built (crate37, N/luck_ct5 md5 0eaa46c78caa, NVRTC result 0). (a) G2048_CARDEXP (default on): ensure_card sends a root of depth 2 or more as its children (freeze applied as fbest does) and makes the root's value on the client from theirs, so the interior nodes land in T1/T2 as with the CPU walk. (b) One count read per level: a node claim adds its empty cells to a per-depth count and its id to a per-depth list, all roots go in with one launch, and each level reads the counts once (node count and empty cells), with no scan total. The depth-1 chain reads a total only when the list takes more than one part. (d) G2048_LEAFTT and G2048_LEAFTTHIST are in CARD_LEAF_OK. Coordinator 23:52: raise the games in flight so that requests carry thousands of roots. ct5chk (slot, --est 3000) runs 1,500 games of split28672 seed 51 against the first 1,500 lines of ca_cut/base.out: off and mode 2 at FLIGHT 256, mode 2 at 1024 and at 4096, off at 1024, the cache with the histogram at 256, and mode 2 with the cache at 1024. The card walk line logs requests, roots, main nodes and depth-1 nodes per request.
Prediction: same bytes in all; requests back to about off's count (within 10%); mode 2 at 256 about equal to off; at 1024 and 4096, time per request grows slower than roots per request, and mode 2 beats off by 15 to 30% wall once the client CPU walk is gone and syncs are spread. The cache: 15 to 25% hits, most at request distance 1 to 3.

00:31 seqchk read (CPU path, N/luck_seq = shared tree of 23:15). (a) 40 games of entry_28672 seed 7 equal the first 40 lines of the b4d82e9809 run. (b) 20 games with --first 0, then 20 with --first 20, concatenated, equal (a). (c) --follow of ca_cut's base, 10 + 10 games with --first 0 and 10, equal the base's first 20 lines. --first is exact, so group-sequential arms (runs/seqarm.py) can run. Each arm on a catalog base still takes --precheck, because those bases were played by luck_fol.

01:07 ct5chk read (slot 00:11 to 01:05, N/luck_ct5, 1,500 games of split28672 seed 51, 2 cores, G2048_GPUCHUNK=32768 in every run). All seven runs give the first 1,500 lines of ca_cut/base.out byte for byte.
| run | wall s | server busy s | client requests | depth-1 nodes per server request | peak RSS MB |
| off FLIGHT 256 | 510.6 | 335.6 of 491.0 | 88,165 | 32,530 | 6,501 |
| off FLIGHT 1024 | 272.0 | 238.7 of 263.5 | 58,891 | 48,701 | 6,916 |
| card walk 256 | 583.0 | 570.9 | 92,146 | 130,023 (23,584 walks, 8,008 roots) | 4,883 |
| card walk 1024 | 528.0 | 512.7 | 30,851 | 374,841 (7,898 walks, 23,912 roots) | 5,636 |
| card walk 4096 | 396.1 | 368.6 | 15,963 | 606,880 (4,732 walks, 39,910 roots) | 6,662 |
| leaf cache + histogram, off 256 | 459.6 | 451.3 | 176,084 | 16,288 | 6,901 |
| card walk 1024 + leaf cache | 462.7 | 451.5 | 61,534 | (7,455 walks, 25,332 roots) | 6,913 |
1. The largest result is not the card walk. FLIGHT 1024 in the plain player plays the same games in 272.0 s against 510.6 s: 47% less wall time (1.88 times the games per hour), the same bytes, game tables 608 MB against 205 MB. Bigger requests make each depth-1 node cheaper on the card: 83 ns against 117 ns (server busy over 2.87 G depth-1 nodes in both). At 1024 the server is 90% busy, so the card chain is now the limit, not the client.
2. The card walk is exact (client request expansion and one sync per level work). The request count fell from 22,251 to the same order as off at FLIGHT 256. But it loses at every size. At 1024: 528.0 against 272.0 s. At 4096: 396.1 s. The server is saturated in every card-walk run, and its depth-1 work equals off's (2.87 G nodes) at 128 ns per node against 83. The walk's depth-1 list is in claim order across all games of a request, so a 32 K-node part shares fewer leaves. It looked up 32.3 G leaves against 26.5 G with the plain chain, 22% more. Once the client is not the limit, moving the walk to the server only adds work where the limit is. My premise (the client walk is 74.5% of client CPU, so moving it frees the player) held at FLIGHT 256 and 100 games, and it is wrong at large flights. Card walk parked: the code stays (mode 2, off by default), and it is the reference for a later walk that orders its depth-1 list by game.
3. Leaf cache: 14.9% of leaves from the cache (11.8% previous generation, 3.1% current). Hits by request distance: 1: 1.41%, 2 to 3: 12.05%, 4 to 7: 0.76%, beyond: 0.13%. So the PIPE groups put a game's next move 2 to 3 requests later, as the coordinator said. A generation (2 M inserts) lasted 2.6 requests (1.09 M inserts per request), and it was too small at FLIGHT 1024 (3.78 M per request). With the card walk at 1024 the cache cut wall time 12% (462.7 against 528.0 s, 19.6% hits). In the plain player at 256 it ran slower (459.6 against 510.6 s wall, but server busy 451 against 336 s). That run carried the histogram, whose per-hit atomics on 16 words cost the server. A clean read without the histogram is next.
Predictions: card walk 15 to 30% faster than off at 1024 and 4096: wrong, 94% and 46% slower than off at 1024. Request count within 10% of off: roughly right at 256. Cache 15 to 25% hits: 14.9% plain and 19.6% with the walk; the distance prediction (1 to 3) held.
Next: ct6, FLIGHT 1024, 2048 and 4096 in the plain player at the default chunk, and the cache without the histogram at 1024, to set the live FLIGHT.

01:09 gwchk (slot 01:07): def and full both give md5 b4d82e9809 (the ct1chk bytes) and both did a full 5,632 MiB compare in 2.7 to 2.9 s. The f94 server (pid 3508750) is still the old binary and writes no HANDLE.verified, so the sampled path stays untested until the server restarts on its own. Rerun then.
01:09 Coordinator 01:10: FLIGHT 1024 goes live (same bytes, faster). The size is set by total games per hour per GB across clients that share the f94 server. ct6chk (N/ct6chk.sh, one qrun job, 6 cores, 16 GB, --gpu 1800): part A, one client: FLIGHT 2048 and 4096, 1024 at the default chunk, leaf cache BITS 24 at 1024 and BITS 22 at 256 without the histogram. Part B: three clients at once (20 s apart) at 256, 1024 and 2048. Peak Pss_Anon is summed over the clients and sampled every 5 s. Other agents' clients also share the server, so part B reads the real shared load.
Prediction: one client at 2048 runs in 220 to 250 s and at 4096 in 200 to 240 s, because the server is about 90% busy at 1024. Three clients: at 256 about 1,000 s wall for 4,500 games, server bound (3 x 336 s busy). At 1024 about 750 s (3 x 239 s busy). At 2048 within 10% of 1024. Anonymous memory per client about 1.6 GB at 256 and 2.0 GB at 1024. So 1024 wins on games per hour per GB, and 2048 adds no games because the server is the limit. Leaf cache BITS 24 at 1024: 15 to 20% hits and 5 to 10% less wall than f1024. BITS 22 at 256 without the histogram: server busy below 336 s.
01:13 ct6 resized (coordinator 01:13). The 1,800 MiB job drained the card and could never fit while the server held 5.6 GB, so the card sat at 0%. Split into ct6a (part A, one client, --gpu 600, running since 01:12) and ct6b (part B, three clients, --gpu 1450 at 470 MiB per client, value 57). I told scheduling that a drain should not hold the card for a job that cannot fit.
01:40 seqarm --first probe (coordinator 01:37: a binary built before --first ignores it, so chunk 2 replays games 0 on and the precheck still passes; this voided A's dsq0). runs/seqarm.py now plays 1 game at --first J (J = 3, or n - 1 for small chunks) with the arm's env before chunk 2. That game must equal line J + 1 of chunk 1 and differ from its line 1, or the run stops with "FIRST PROBE FAILED" and exit 3. A run whose chunks hold 1 game stops too. Tested with a fake player.sh: an honouring player gives the full run, games 0 to 15 in order. A player that ignores --first stops before chunk 2 with "it replays game 0". Audit: luck_dsq (00:44), luck_v23 and tgt_net/release/luck (19:17) have no --first string. techA/src_surv2 lacks --first and techA/src_t3 has it. Networks' cf0s and ul0 seqarm runs have not started: ul_go.sh waits for a tgt_net build newer than luck.rs, and the shared luck.rs has --first, so that build will carry it, and the new seqarm.py would stop them anyway. A check costs 1 game per run.

02:18 ct6a read (one client, 01:12 to 01:39, 1,500 games of split28672 seed 51, N/luck_ct5). All runs give the same bytes as ca_cut/base.out head -1500. Other agents' clients shared the f94 server throughout.
| run | wall s | server busy s | requests | game tables MB | peak anon MB |
| FLIGHT 1024, chunk 32768 (ct5) | 272.0 | 238.7 | 58,891 | 608 | - |
| FLIGHT 1024, default chunk | 250.2 | 151.2 | 58,785 | 566 | 3,155 |
| FLIGHT 2048, chunk 32768 | 235.9 | 159.9 | 30,322 | 1,201 | 3,998 |
| FLIGHT 4096, chunk 32768 | 199.5 | 140.0 | 30,287 | 1,206 | 4,038 |
| leaf cache BITS 24, FLIGHT 1024 | 465.0 | 242.7 | 29,503 | 602 | 3,133 |
| leaf cache BITS 22, FLIGHT 256 | 439.2 | 272.6 | 88,073 | 206 | 1,726 |
Steady anonymous memory per client (scheduling, from N/ct6_anontrace.txt): 1.63 GB at 256, 2.4 GB at 1024, 3.6 GB at 2048 and 4096.
Reads. (1) 2048 and 4096 make the same requests (30.3 K, 94.6 K nodes each), so something caps a request near 2048 games. The 4096 run gains nothing in work, and its 36 s are noise from the shared server. (2) FLIGHT 1024 at the default chunk is the best single client: 250 s against 510 s at 256. (3) Leaf cache. At 256 without the histogram it saves 19% server time (273 against 336 s) and 14% wall. At 1024 with BITS 24 it takes 86% more wall than without the cache, despite 30.7% hits, and with it on the request count halves (29.5 K against 58.8 K). With the cache on the flight batches differently, so this is not a clean cache read. The cache stays off, and the line is parked until the request halving is explained.
Prediction check: 2048 at 220 to 250 s, right (236). 4096 at 200 to 240 s, right (200), but it gives no added work per request. BITS 24 at 1024 5 to 10% faster: wrong, 86% slower.
Part B (ct6b, three clients at 256, 1024 and 2048) now runs at the default chunk, because the live player would use it. N/gputrace.sh logs card memory per client for scheduling.
03:14 Coordinator 03:12 decision: ct6b cancelled (its drain held the card near 50%). runs/player.conf is now at FLIGHT=1024, with a comment that gives the numbers. follow.sh, reread.sh and basegen.sh all play through runs/player.sh and so take it from the conf. Trap found: runs/sched/bases.py keys a base on the conf file's full md5, so any edit to player.conf would orphan all 7 catalog bases and replay them. I added SAME_CONF (new conf md5 7e65e204e3 maps to old c0761c277b, in the style of SAME_BYTES). The present key is again a81d905e0877, the key of the 6 live bases. fl1024chk (slot, --est 400) checks that 32 games plain and 32 games --follow ...:31744 with bin/luck_fol2 at FLIGHT 1024 equal the split28672 seed 1 base (played at 256).
03:18 fl1024chk read: at FLIGHT 1024 with bin/luck_fol2, 32 plain games and 32 --follow 31744 games both equal the first 32 lines of the split28672 seed 1 base (played at 256) byte for byte, in 21 s and 8 s. The bases stay valid and FLIGHT 1024 is live. Scheduling has since keyed bases on the moves-only form of the conf (no comments, no FLIGHT line), and SAME_CONF is kept.
03:25 cvarma read (slot 01:56 to 03:20, luck_cv on the live7 conf, leaf_f94_16384 pool, seed 241 only because the slot ran out before seed 242): K = 0 gives the base bytes. Against base, 1,000 pairs each: K = 3 luck-adjusted -1.42 +- 1.14 (plain -0.50 +- 1.39), K = 10 -1.07 +- 1.21 (plain -2.00 +- 1.52), K = 30 -1.40 +- 1.20 (plain -1.40 +- 1.55). All three are negative and none is beyond 1.3 sigma. Cost: 1,190, 1,227 and 1,400 s against 1,126 s for base (+6%, +9%, +24%). This is an interim read with nothing closed. cvarmb (seeds 243, 244) is still queued. My expectation is a close as flat to harmful when cvarmb lands.
03:39 gprof_alone (queued since 2026-11-23 10:16, value 43, --gpu 2100) cancelled. Scheduling's new check says it never fits beside the resident f94 server (at most 1,566 MiB free). A card profile of the server alone needs a time when no client runs, so it is parked.
03:50 luck --arms NAME:LO:DROPS built (scratch crate_arms = the shared tree of 01:14 + the patch, N/luck_arms md5 ea8a776f1ab2). K arms play the same GAMES games in one par_games of K x GAMES (game g0 is arm g0 / GAMES, game number g0 % GAMES + first), with one flight and one card client. An arm leaves out layers through a per-game mask: --umask tables by base name, rel_ and rel2_ tables, frames (as if no --tb and no --tbx were given, so envlast sees no frame), tbx, env. With --follow it replays A's moves under its own LO, and LO 0 means a full game. Outputs: OUT gets the K blocks in arm order, and OUT's stem + .NAME.out gets each arm's own lines. It is refused with --trace, --dump, --srclog, --rollout, --slog, --clog and --dlog, without --cprob, with an unknown layer name (so an arm cannot add or change layers, the rule or the flight), and with LO > 0 and no --follow. Without --arms the code path is one arm with nothing left out.
armchk (slot): 24 games of the split28672 seed 1 base, FLIGHT 1024, seven arms (base 31744, sq8y 31744, env 30720, frames 28672, tbx 28672, rel_st11j 24576, st13c+env at LO 0). Each arm's lines from --arms must equal its own separate run (PLAYER_DROP, --follow T:B:LO), and plain without --arms must equal the base. Prediction: all same bytes; one process about 1.5 to 2.5 times faster than the seven runs, because one start-up replaces seven and the flight fills.
04:13 armchk read (slot 04:10 to 04:12, N/luck_arms on the live conf at FLIGHT 1024, 24 games of the split28672 seed 1 base). Plain without --arms equals the base (31 s). For all seven arms (base 31744, sq8y 31744, env 30720, frames 28672, tbx 28672, rel_st11j 24576, st13c+env at LO 0), the lines from one --arms process equal the arm's own separate run byte for byte, and ARMS.out equals the seven separate outputs in order (168 lines). Five arms differ from the base, so the masks do act. rel_st11j equals the base on these 24 games. Wall: 156 s for the seven separate runs against 52 s for one process, 3.0 times faster (predicted 1.5 to 2.5). Adopted. The patch is in the shared src/bin/luck.rs (no one had edited it since 01:14). The binary is bin/luck_arms (md5 ea8a776f1ab2), and runs/sched/bases.py SAME_BYTES maps it to the old base key, so 'bases.py key' with PLAYER_BIN=bin/luck_arms is still a81d905e0877 and no base is replayed.
Use: bash runs/sched/follow.sh LO GAMES SEED POOL OUT --arms NAME1:LO1:DROPS1 --arms NAME2:LO2:DROPS2 ... with PLAYER_BIN=/mnt/steamlibrary/g2048math/bin/luck_arms, and no PLAYER_DROP, because every layer must be loaded and each arm leaves its own out. Read each arm with python3 runs/luckfit.py BASE --pair OUTSTEM.NAME.out. An arm can only leave layers out. Env options (G2048_UMLOOSE and the like) and luck options apply to every arm.
shallow luck column read (lsarm, slot 03:23 to 04:08, 2,000 pairs base against CUT x1, split28672 seed 52): the arm reads +0.21 +- 0.23 luck-adjusted on the full column and +0.03 +- 0.23 on the shallow one, with plain +0.20 +- 0.28 on both. Play is unchanged in both columns (2,000 of 2,000 games have the same win and final sum). Wall: 623 s shallow against 684 s full on base, and 623 s against 714 s on the arm, so cost ratio 0.89. Adoption rule (se_new / se_old)^2 x cost ratio = 1.00 x 0.89 = 0.89 < 1, so the rule says adopt. But the two columns differ by 0.18 on the same games, and I have not yet run the mean-zero check on the shallow column (its per-game mean over games against 0). I hold the adoption until that check.
04:14 lsarm mean-zero check (N/ls, 2,000 games each): the per-game main luck has mean -68 +- 3,600 (full) and +649 +- 3,514 (shallow) on base, and -257 +- 3,602 and +1,227 +- 3,513 on the arm (sd about 160,000). Full minus shallow per game: -717 +- 3,110 (base) and -1,484 +- 3,091 (arm). Both columns are mean zero within 0.4 se, so the 0.18-point gap between the two reads is noise. Adopted for screens: G2048_LUCKSHALLOW=1 gives the same se at 0.89 of the cost. It is a reading option only, and play is unchanged.
04:33 --armopt NAME:FLAG=VALUE built (crate_arms2, N/luck_arms2 md5 cb4105cdaefc), per the coordinator 04:15. Arm NAME plays with search option --FLAG VALUE in place of the run's own ("off" removes it). Allowed: cprob (must stay > 0), plyempty, plysum, cfull, cdanger, cdgate, umloose, shield, tend. These are the options the game loop reads per game and the flight does not, and each is shadowed at the top of the game loop from a per-arm ArmVals. The flag and the arm name are one token, so the run's own opt() never reads it. armchk2: 10 arms on 24 games at --follow 30720 (base, cprob 0.03, plyempty 0:5,1:5,2:5, cfull, cfull+cdanger+cdgate, umloose, shield, plysum, tend, sq8y dropped + cfull), each against a separate run with that option (PLAYER_CONF with the RULE changed for cprob and plyempty). Prediction: all same bytes, and at least 6 of the 10 arms differ from base.
05:00 cvarm read on 2,000 pairs (seeds 241 and 243; both slots ran out of time before seeds 242 and 244), leaf penalty K x relative spread on leaves of tile sum 16384 to 31744 against base: K = 3 luck-adjusted -0.59 +- 0.80 (plain +0.20 +- 1.00), K = 10 -0.75 +- 0.85 (plain -0.50 +- 1.07), K = 30 -0.70 +- 0.87 (plain -0.40 +- 1.09). Cost per 1,000 games: base 1,126 and 1,296 s; the arms are 6 to 24% slower. No K gains, and all three sit slightly below zero. Parked as a whole-game leaf change: it gives no gain and costs card time. The hook (G2048_LEAFCV) stays in luck_cv for a stage-local test if networks find boards where the spread flags a wrong pick at play depth. Prediction (flat to harmful) held.
05:11 --aftershock ported from techA/src_t3 (coordinator: A read +0.67 +- 0.78 plain at 2,964 pairs) into crate_arms3 = crate_arms2 + the port, copied line for line: pairs_of, the LO:HI:N:ADD parse with asn and ascn, the per-game asl, asp and aswin, the depth block after --plysum, the diagnostic after the final choose_v, and the print line. It is also an --armopt (aftershock=LO:HI:N:ADD). Note: the diagnostic calls choose_v at the usual depth on window boards. With cprob pruning a value can depend on the first path that computed it, so the diagnostic may touch play. It is kept as is so the arm equals A's measured arm. aschk (slot): own16384 seed 2, 24 games, --follow 16384: flags off against the base, --aftershock 16384:31744:40:1 against A's as40 chunk 0, and --arms base + as40 against both. Prediction: all same.
05:14 armchk2 read (slot 04:35 to 05:13, N/luck_arms2, 24 games, --follow 30720). 9 of 10 arms equal their separate runs byte for byte: base, cprob 0.03, plyempty 0:5,1:5,2:5, cfull, cfull+cdanger+cdgate, umloose, shield, plysum, and sq8y dropped + cfull. All 9 option arms differ from base. The tend arm 'differs', but its separate run had panicked at '--tend: PLY must be 6 or more', which is my test's error (PLY 5). It also showed a real gap: --armopt skipped that check. Fixed in crate_arms3 (the same assert in the armopt tend parse). Wall: 1,124 s for the 10 separate runs against 1,187 s for one process. This time the one process is not faster. These arms are full-depth searches on the card from 30720 with little start-up per run, so one client with 10 x 24 games is server bound like ten runs in a row. The 3.0x gain of armchk came from start-ups and from short follow arms.
05:17 aschk read (luck_arms3, own16384 seed 2, 24 games, --follow 16384): flags off equals the base. --aftershock 16384:31744:40:1 equals A's as40 chunk 0 byte for byte (and differs from the base). In one --arms process, base and as40 (by --armopt) each equal theirs. The 4-field port is exact. Coordinator 05:20: also port A's fifth field P (window cprob: asprob, the second searcher s_as on the flight, asin, and the diagnostic now on s_base). Copied from techA/src_t3 of 05:11 into crate_arms3, also as the 5th field of --armopt aftershock, with the --tend PLY check added to --armopt. luck_t3p is 78cc4b11b0c5 now, not the 3c88dd93aa0d named, so A rebuilt it at 05:15. A has no asp0 lines yet, so aschk2 checks against luck_t3p run on the same 24 games: flags off, as40, asp0 (16384:31744:40:0:0), tend 30720:6:0.05, and the four as --arms in one process.
05:34 aschk2 read (luck_arms4, own16384 seed 2, 24 games, --follow 16384): flags off equals the base. as40 equals A's as40 chunk 0. asp0 (--aftershock 16384:31744:40:0:0, window cprob 0) equals A's luck_t3p (78cc4b11b0c5) run on the same games, and it differs from the base. tend 30720:6:0.05 runs. In one --arms process, base, as40, asp0 and te each equal their own runs. Installed in the shared src/bin/luck.rs (no one had edited it since 04:13): --arms, --armopt (cprob, plyempty, plysum, cfull, cdanger, cdgate, umloose, shield, tend, aftershock with the optional 5th field), and --aftershock with its window cprob. Binary bin/luck_armo (cdcab784f454), added to bases.py SAME_BYTES, so its key is a81d905e0877 and the bases are reused.
05:34 Coordinator 05:30: the card sits near 70% with four clients at 68 to 76% of their threads, so the clients wait on round trips and the next gain is inside the client. pipechk (slot): live conf (PIPEAUTO 28672:0.5: 4 groups, paired before the late stage), against G2048_PIPE 4, 6 and 8 without PIPEAUTO. 1,000 games of split28672 seed 51 each, two interleaved rounds, bytes against live round 1, and wall, CPU, server busy and requests per run. Prediction: same bytes in all. At FLIGHT 1024 a group is 128 games per worker (256 at PIPE 2), so requests are already large, and deeper pipes cut client waits: p4 5 to 10% faster than live, p6 and p8 within 3% of p4. With 4 to 8 requests in flight per client, the card queue grows and other clients wait longer, so the card total moves less than one client's wall.
06:13 pipechk read (slot 05:40 to 06:12, live conf and binary, 1,000 games of split28672 seed 51, two interleaved rounds, other clients on the server). All 8 runs give the same bytes. Wall: live (PIPEAUTO 28672:0.5) 302.9 and 250.2 s, PIPE 4 206.6 and 236.5, PIPE 6 198.3 and 220.7, PIPE 8 230.3 and 304.0. CPU is the same in all (502 to 529 s). PIPE 6 beats live in both rounds (by 35% and 12%, mean 25%) and beats PIPE 4 in both. PIPE 8 is worse and noisy, likely because more requests in flight queue behind the other clients. Prediction (PIPE 4 5 to 10% faster, PIPE 6 and 8 within 3% of it) was too small for PIPE 4 and 6 and wrong for PIPE 8. Adopted: runs/player.conf now has G2048_PIPE=6 in place of G2048_PIPEAUTO=28672:0.5 (same bytes, faster). bases.py: SAME_CANON maps the new conf form (e10c5bf641ec) to the old base md5, and G2048_PIPE and G2048_PIPEAUTO are NEUTRAL, so 'bases.py key' is still a81d905e0877. The server read is noisy. The card total across four clients is the number that matters, and scheduling's card trace will show whether deeper client pipes raise card use or only reorder the queue.
06:57 excbench read (round 4 pick, crate_exc, 1 core). uni8q F0 L32: 6,008,064 states, 2,126,658 stored (35.4%). The block file is 1.1 MB (0.50 bytes a stored state). The succinct store (u32 offset per 4,096 states, u16 low bits, 4-bit mask) is 5.3 MB (2.50 bytes a stored state), plus a 2.7 MB gate. Check: every stored state and 20,000 random states give BlockZ::read's mask (0 differ). Query time: BlockZ 5,430 ns random and 4,445 ns stored. Store 170 and 234 ns, so 25 times faster. The gate is useless at 35% density (it passes 36% of random states, and stored queries cost 496 ns with it). The F8 L110 run (the largest layer, about 300 M stored states) died with no output under the 3 GB job cap, because my extraction holds 16 bytes a state. It needs a streaming build. Reads: (1) the masked tables are not sparse (35% of the states of this layer hold a stricter mask than legal), so as exception lists they are large, and a rule must remove most of them before a succinct store is small. (2) zstd blocks are 5 times smaller, and the flat store is 25 times faster per query. At the 4 to 5 us a query of BlockZ, a board that walks the six tables in turn spends up to 30 us in lookups. That is about 2% of a game's client time at FLIGHT 1024, so lookup speed is not today's lever. It becomes one if exact play from a store replaces searches. (3) Plan for the data agent's rule-plus-exception lists: the same store with the gate on (it pays below about 5% density), held in /dev/shm and shared by clients.
07:03 Coordinator: does the player still run the f94 search where the mask leaves one legal move, or where every legal move is allowed? Read of luck.rs: on the --umask tables (sq8y, uni8q, st11k, uni6x, st13c, st12i) a board with one allowed legal move already plays without the search. That is G2048_UMFORCED=1, mine from 11-21, live in player.conf since 20:28 that day, +6.6% games/s, same bytes. A board where the mask allows every legal move needs the search (it chooses among them), so no skip there. Envelope and frame moves never search. Not covered: the relabelled table st11j (--umaskrel) with one allowed legal move, and boards with one legal move where no table answers. The luck column also searches every afterstate at PLY-2 (prepare_after), the only search of a forced move, and that search stays. Census binary N/luck_skipcnt (live luck.rs plus counters only, built from crate_skip) per tile-sum band: moves, umask forced, umask searched (one allowed, all allowed), st11j searched (one allowed, all allowed), last search (one legal move). Runs: 1,000 games of split28672 seed 51 (bytes against pp_live1.out) and 300 games of own16384. Prediction: st11j one-allowed plus last-search one-legal is 3 to 8% of the searched boards from 28672, so a skip there is worth 2 to 5% wall at most.
07:19 skipcnt read (slot 07:05 to 07:18, census binary N/luck_skipcnt a9a7d7797ff1, live conf). The 1,000 games of split28672 seed 51 give the same bytes as pp_live1 (the live binary), so the counters change no move. A searched board is one where a masked-table search, an st11j search or the last search ran. A decided board is a searched board where the mask leaves one allowed legal move, or where the board has only one legal move. From 28672 (1,000 games): 28672 to 30720: 678,222 searched, 65 decided (0.01%). 30720 to 31744: 263,661 searched, 2 decided. From 31744: 124,262 searched, 0 decided. From 16384 (300 games of own16384 seed 52): 16384 to 24576: 1,011,429 searched, 20,041 decided (2.0%, nearly all st11j with one allowed move: 20,031 of its 101,067 boards). 24576 to 28672: 453,275 searched, 162 decided. Over all 300 games: 1.1% of searched boards. Two more reads. (1) On the --umask tables, una == 1 never reaches the search (um1 = 0), because UMFORCED already plays those moves without it. A mask never allows every legal move (umall = 0): every stored advice removes at least one. (2) The share of advised boards with one allowed move in play is 30% from 28672, 38% from 30720 and 74% from 31744, not 94%. All of them already skip. From 31744: 70.6% of moves skip the play search, 24.3% get a masked-table search among two or more allowed moves, and 2.6% get the open search. Prediction (3 to 8% from 28672) was wrong: it is 0.01%. Call: no skip build. The only open case is st11j at 16384 to 24576, 1.1% of searched boards in a band of cheap searches, which is too small to measure against the card noise. The late game's remaining search time is the masked-table search among 2 to 3 allowed moves (G2048_UMPLY already cuts its depth below 28672).
07:30 Scheduling's follow_trim.patch (scratch sched/mem, for RAM for a fifth client): --follow streams A's trace and keeps each game only up to its first board with a tile sum at or above the largest LO of --follow and --arms. My review: it is exact. Boards are read at even indices, the tile sum rises by the new tile on every move, and the cut leaves an even length. So the replay loop (while i + 1 < len and tsum(b) < lo) stops at the same index in every case, including games that end before LO and lo < lomax for an arm. Built from crate_trim (live luck.rs 142bd2429a8d + patch = 5147a615078b), binary N/luck_trim 8073204318f6. Check (slot, N/trimchk.sh): live conf, own16384 seed 1, 32 games, follow at 16384 and 31744 against luck_fol2, and --arms a:0, b:24576, c:31744 against luck_armo (OUT and each arm's file). Prediction: same bytes in all, and peak RSS about 0.7 GB lower at LO 16384 and about 0.2 to 0.4 GB lower at 31744.
08:22 trimchk read (slot 07:56 to 08:01): luck_trim gives the same bytes as luck_fol2 at --follow 16384 and 31744, and as luck_armo with --arms a:0, b:24576, c:31744 (OUT and all three arm files). The peak RSS of 32-game runs (5.8 to 7.5 GB, either binary) is the load peak and does not show the trace. Kept trace data from a count of own16384_1/base.tr (691 MB, 86.4 M words, 5,930 games; N/trwords2.py): at LO 16384 nothing (0 MB, so the full 691 MB of data and about 766 MB with Vec capacity go, plus the 691 MB read buffer at load); at 24576, 351 MB; at 28672, 523 MB; at 31744, 649 MB (94%). With --arms the largest LO sets the cut. Installed M/bin/luck_trim (8073204318f6). Merged the patch into src/bin/luck.rs (142bd2429a8d -> 5147a615078b, written as a new file and moved). Scheduling maps the md5 in SAME_BYTES and switches the follow scripts. The live conf stays on luck_v23.
08:30 Scheduling: re-read clients grow from 1.8 GB to 4.4 to 4.6 GB of anon memory in 1 to 2 h. Malloc knobs (MALLOC_ARENA_MAX=2, MMAP and TRIM thresholds) cut 0.1 to 0.15 GB and cost 12 to 40% speed, so scheduling rejected them. The T1/T2 game tables peak at 702 MB. Measurement: N/luck_mall (luck_trim + G2048_MALLSTAT=SECS in fastgpu.rs: mallinfo2 summed over arenas, RssAnon and TCAP every SECS s, measurement only), on scheduling's re-read client command with 2,000 games (N/mallrun.sh, card slot). Question: is the growth bytes in use (something that accumulates) or free bytes inside the heap (fragmentation)? Prediction: mostly free bytes in the heap. In use should stay near T1/T2 plus about 1 GB, while free in heap climbs past 1.5 GB, because T1/T2 double and are freed in many sizes on 12+ threads.
09:14 mallrun read (slot 08:31 to 09:10, N/luck_mall = luck_trim + G2048_MALLSTAT, scheduling's re-read client command, 2,000 games of own16384 at follow 16384, FLIGHT 1024). The first 300 games give the same bytes as scheduling's A_base. Memory over time:
- 30 s: heap in use 1.58 GB, T1/T2 0.40 GB, free inside the heap 0.17 GB.
- 300 s: in use 1.69 GB, T1/T2 0.48 GB.
- 360 s: in use 2.88 GB, T1/T2 1.65 GB. This is the step when the 1,024 games in flight reach the late stage.
- 630 to 1,230 s: in use 3.2 to 3.7 GB, T1/T2 2.0 to 2.3 GB.
- 1,350 s: the first wave of games ends. T1/T2 drops to 0.46 GB and in use to 1.88 GB, but the heap stays at 3.94 GB (2.06 GB free inside it), so RssAnon stays at 3.76 GB.
- 1,590 to 2,310 s: the second wave reaches the late stage. T1/T2 1.6 to 1.95 GB, heap 4.32 GB, RssAnon 4.14 GB, about 1.0 GB free inside the heap.
mmapped stays at 28 MB. Reads:
(1) The variable part is the T1/T2 game tables: about 2 MB per game in flight in the late stage against 0.4 MB early. It is not a leak.
(2) RssAnon follows the high water of the heap, because glibc keeps freed chunks. So a client's RSS is its largest late-stage T1/T2 plus about 1.3 GB, and after an hour about 4.1 to 4.6 GB, as scheduling saw.
(3) The fixed part is about 1.2 GB in use besides T1/T2. luck_mall2 counts the per-thread fast-path contexts and CACHE/SEEN.
Build trap found tonight: two scratch crates of the same package that share one CARGO_TARGET_DIR collide on the library artifact. luck_trim2 first linked crate_mall's library (it carried mallstat), and a fresh-looking build then skipped the copy. Each scratch crate now gets its own target dir. luck_mall2 (8ae26ecc4604) is correct (it has its own strings). The installed luck_trim has no foreign code (strings checked) and passed its byte checks. luck_trim2 rebuilt in its own target: e7a9dae4721b. trim2chk queued.
09:31 trim2chk read (slot 09:29 to 09:31). N/luck_trim2 (e7a9dae4721b) is luck_trim plus scheduling's window lead: games outside [first, first + games) keep an empty trace. It gives the same bytes as luck_trim on 16 games at --first 0 and at --first 40 with --follow 31744 (the two windows differ from each other, so --first is used), and with --first 40 and --arms a:0, b:24576, c:31744 (OUT and each arm file). Installed M/bin/luck_trim2. Merged into src/bin/luck.rs (5147a615078b -> 2132af09ebec). A chunk of K games now holds K games of trace. Scheduling registers it in SAME_BYTES.
10:24 tshrun read (slot 09:14 to 10:23, N/luck_mall2, scheduling's re-read client command, 1,000 games, two interleaved rounds). All 4 runs give the same bytes as off1, and their first 300 games match A_base.
- Max RssAnon: off 3,944 and 3,924 MB, G2048_TSHRINK=1 2,213 and 2,271 MB.
- Peak T1/T2: off 2,234 MB, on 767 and 670 MB.
- Wall: off 1,127 and 1,067 s, on 944 and 1,020 s, so on is 16% and 4% faster.
My prediction was a small cut at a small speed cost. The real cut is 1.7 GB a client, and it is faster, likely because the smaller tables stay in cache.
The fixed part is not search contexts: luck_mall2 counts 0 fast-path contexts and 0 CACHE/SEEN on this path. About 1.2 GB is in use at 30 s besides T1/T2, so something loaded at start, not identified yet.
Adopted: `export G2048_TSHRINK=1` as the last line of runs/player.conf, with its comment. Scheduling put G2048_TSHRINK in NEUTRAL and the new conf form in SAME_CANON first. `bases.py key` is a81d905e0877 before and after. luck_v23, luck_trim2 and luck_armo all read the variable. A byte check on luck_v23 itself (N/tsv23.sh, split28672 seed 51 against pp_live1) is queued.
10:29 tsv23 read (slot 10:24 to 10:28). Live conf with G2048_TSHRINK=1 on luck_v23, 1,000 games of split28672 seed 51: same bytes as pp_live1 (the live conf before TSHRINK), wall 278 s (pipechk's PIPE 6 runs: 198 and 221 s, other clients on the card both times). T1/T2 averaged 521 MB at the requests and peaked at 1,017 MB, on a pool where every game is late from the start. The peak RSS of 6.9 GB is the load peak. TSHRINK stays.
10:34 Coordinator 10:35, two leads. (1) The card. The "f94 server" (repr_gpushare servenet) only holds the weights for the clients through CUDA IPC. Every client runs its own kernels on its own context, one stream, one request chain at a time, and the card time-slices between contexts (no MPS). So there is no shared server batch to enlarge. Each client already merges every request waiting in its queue into one chain (fastgpu serve, try_recv loop). Card now (net/cardmon.sh, every 2 s, nvidia-smi): 2 clients, SM busy 44% mean over 172 s, never at 95% or more. The planner shows cores 8 of 8 given out and 1,092 MiB of card memory free, room for 2 more clients at 470 MiB. So at this moment cores are the limit, not the card. Earlier reads agree: two 2-core clients on an empty card ran at 70% card use, MPS was flat (11-23 13:04), and the 05:30 reading with four clients was about 70%. The card lever left is the latency of each request, because clients wait on round trips. nsys (11-23 10:23) found about 40% of server time not in kernels: 11 launches and 4 memsets a request, gaps between dependent launches, and the other contexts' slices. The CUDA graph build of 11-23 (G2048_GRAPH=1) was never checked, because gprof_alone was cancelled. It is ported onto the live luck.rs as N/luck_graph2 (084f4336b343, crate_graph2 with its own target dir, compile check passed). Check queued: net/graphchk2.sh, 1,000 games of split28672 seed 51, off, on, off, on, bytes against tv.out. Prediction: same bytes (85%), server busy per game -5 to -10%, wall -2 to -6% with the card shared. A second CUDA stream per client would only help if a client had two independent chains ready at once. It does not, because the serve loop merges all waiting requests into one chain. (2) Shifted lookup sketch: STRATEGY.md, "Architecture agent: how a shifted table lookup plugs into the search leaves".
10:45 graphchk2 read (slot 10:34 to 10:44, shared card, 1,000 games of split28672 seed 51 per run). G2048_GRAPH=1 gives the same bytes as tv.out in both rounds (1 graph instantiated, 31,902 updates). Wall: off 157.3 and 163.8 s, on 167.8 and 153.9 s (means 160.6 and 160.8). Server busy: off 115.8 and 124.4 s, on 129.3 and 127.7 s. CPU is the same (481 to 490 s). My prediction (server busy -5 to -10%, wall -2 to -6%) was wrong: the graph is flat on wall and adds 3 to 12% server busy. Dead idea with these numbers. luck_graph2 stays in N and is not installed. Card occupancy (net/cardmon.sh, 2 s samples, 10:28 to 10:45): 2 clients 40 to 44% SM busy over 252 s, 3 clients 64% over 602 s, never 95%. That is about 20% of the card per client at FLIGHT 1024 with PIPE 6. So the card saturates near 5 clients. Card memory allows about 4 (5,765 MiB server + 470 MiB per client on 8,188 MiB). With 4 clients the card has about 15% left. The live limits now are cores (8 of 8 given out) and card memory, not card time.
11:56 Coordinator 11:57 (1): can card clients share a core? The box has 8 cores with 2 SMT threads each (Ryzen 7 7840HS, siblings 0-1, 2-3, ...), and the planner hands out whole cores of 2 threads. Test net/smtchk.sh in one planner job of 1 core (both threads). Client A is the live conf, 500 games of split28672 seed 51. Rate is games per hour over its play time (s since the GPU was ready). Runs:
- R1: A on both threads.
- R2: A on one thread.
- R3: A plus two spin loops at nice 10 on the same 2 threads.
- R4: A plus a second client B (3,000 games of seed 52, started 100 s before A, killed after A ends).
- R5: R4 plus the spin loops.
- R6: R1 again.
Byte check of R2 to R6 against R1. Predictions:
- R2: -15 to -30%. A client keeps its second thread busy part of the time, and SMT gives a sibling about 25 to 35%.
- R3: -5 to -15%. nice 10 against nice 0 gives the client most of the time slices, but the sibling's ALU use still slows it.
- R4: each client -35 to -50% against R1, so two clients on one core give 1.0 to 1.3 times R1's games per hour in all.
- R5: worse than R4 by 5 to 10%.
So I expect two card clients on one core to lose more than the 20% bar, while one client beside a niced CPU job passes it.
12:09 Coordinator: build the root gap shift (G2048_GAPSHIFT=1, rel3-like, into st11k, st12i, st13c). Built in crate_gap (live luck.rs 2132af09ebec plus the site after the rel3 site: at a root no masked table, relabelled table or frame answered, shift the board, ask the named --umask tables on the image, and let the search choose among the allowed moves). The map keeps equal tiles equal and distinct tiles distinct, so move legality is the same on the board and its image. Counters print hits by stage and table. Techniques agent A's count (gapcov, 6 M boards of r4_s30001/2) is 0.00% image coverage in every band. The reason: st11k, st12i and st13c all hold a parked 16384, and my map lowers the largest tile. So my 12:20 sketch was wrong about which stage each table serves. I added G2048_GAPKEEPTOP=1: the largest tile stays, and only the levels between the gap and the top drop one (G2048_GAPTABS picks the tables, all six can be named). A is counting that variant now. Plan: the off byte check and a 64-game on check as soon as the build lands. The 2,000 pairs run only for a variant with nonzero coverage, because with 0 hits the arm is the base.
12:30 smtchk read (job 12:08 to 12:30; the planner gave cpus 4-7, so T0 = 4 and T1 = 7 were on two different cores; the 1-core job ran on a loan). Client A, 500 games of split28672 seed 51, rate over play time:
- R1, both threads: 13,636 games/h.
- R6, both threads again: 15,152 games/h. Mean 14,394.
- R2, one thread: 8,043 (-44%).
- R3, both threads with two spin loops at nice 10 on the same threads: 14,670 (+2%, inside the R1 to R6 spread).
- R4, A plus a second client on the same 2 threads: 7,816 each (-46%; both together 15,632, +9%).
- R5, R4 plus spin loops at nice 10: 7,765 each.
Same bytes in all 6. Reads:
(1) A CPU job at nice 10 on a card client's threads costs the client nothing. So card clients can sit on the threads of CPU jobs if those jobs run at nice 10. The CPU job keeps only the time the client leaves idle while it waits on the card.
(2) Two card clients on the same threads split them: each at about half speed, with no gain in total. A client is CPU-bound on its own threads.
(3) One thread gives 56% of two threads.
Predictions: R3 -5 to -15% (wrong: 0); R4 -35 to -50% per client (right: -46%); R2 -15 to -30% (wrong: -44%). The SMT-sibling form (one client on each sibling, a spin on the sibling, nice 10 on both siblings) is queued as net/smtchk2.sh, which checks the sibling pair from the topology.
12:31 Correction to the smtchk read: q.py starts every job at nice 10. So in R3 the client ran at nice 10 and my "nice 10" spin loops at nice 19 (10 + 10, capped). The usable rule is: a CPU job that shares a card client's threads raises its own nice to 19, because no job can go below the nice 10 it starts at. smtchk2's S3 spin ("nice 0" in the script) runs at the client's own nice 10, so it measures equal priority on the sibling. Its S5 spin runs at 19.
Gap shift root form closed on techniques agent A's counts (gapcov, 6 M boards to move of r4_s30001/2). Lower the largest tile: 0.00% image coverage in every band. Keep the top (GAPKEEPTOP): 1,590 boards (0.027%) are uncovered with a covered image, all from 28672 (st13c 1,208, rel3 st11j 382, the other tables 0). A paired read cannot see a change on 0.03% of moves, so no pairs. The queued build (crate_gap, never compiled) is cancelled. The source stays in crate_gap for the record. The leaf form meets the same wall. Search leaves are boards within a few moves of the root, so their shifted images miss the stage tables as the roots' do. A value store for st13c would serve under 0.3% of late leaves. I do not build it unless a map with real coverage is found.
12:45 Profile of one card client (coordinator's order of 12:35: client CPU per game is the limit). Live conf on luck_v23, 500 games of split28672 seed 51, perf record -F 1999 (user and kernel, no system change), net/prof1.sh. The planner gave cpus 4-7 (4 threads, so 4 workers). Perf run 70.5 s of play and plain run 69.2 s, so perf costs about 2%. Same bytes. CPU 231 s user+sys for 500 games, 0.46 s per game. Samples of the play window only (434,046 samples, 217 s of CPU):
- ensure (the tree walk that collects the depth-1 chance nodes): 42.3%. By code region, the pop and T1 insert loop is about 45% of it. Its hot instructions are the stores into a new T1 slot and the probe compares, which means cache misses. The write of the card's values back into T1 by slot is about 10%. The expansion (mv4, the pushes, the T2 put) is the rest.
- fbest and fchance (the second walk, which reads the values back): 27.6%. The T1 find is the hottest load (the 11% instruction of fchance is the load of the value), and the rest is move generation and recursion.
- kernel: 9.9% (no kallsyms, so not split; sys time is 12 to 17 s of 231).
- server thread (packing the requests, launches, the replies): 7.4%.
- copies and allocation in the workers (request vectors, reply to_vec, malloc): 5.2%.
- frames and envelope: 5.2% (zstd 4.5%, the frame index 0.5%, pread 0.1%).
- masks and tables: 0.5%. Coroutine switches: 0.4%. libcuda: 0.1%.
Wait on the card: each worker was busy 75% of the play time. The card was busy 57.4 of 70.5 s, because other card clients ran at the same time.
Read: 70% of client CPU is the two walks of the search tree. Most of it is latency on T1 slots, because T1 and T2 are 260 MB on average at the requests (1,024 games), far above the 16 MB L3. So nearly every T1 touch is a DRAM miss, and each depth-1 node takes three: the put, the value write, and the find. 964 M nodes per 500 games at about 270 ns per node of thread time fits that.
Plan, bytes equal by construction:
(1) Software prefetch of the T1 slots: of the children when a node is expanded in ensure, ahead in the value write loop, and of the four children in fbest before fchance reads them.
(2) Then one walk instead of two. ensure records the tree as a tape, and the values are combined from the tape in the same order of sums, with no second move generation and no T1 finds.
Prediction for (1): CPU per game -15 to -25%.
12:49 smtchk2 stopped by me at S3: the planner re-pinned the job to cores 2,3 at 12:48 and gave cpus 12,13 to pf1, while smtchk2's inner taskset kept its client on 12/13. S3 onward is void. Valid: S1 (client on two SMT siblings 12,13) 15,332 games/h, CPU 236 s; S2 (one sibling, the other idle) 9,404 games/h (-39%), CPU 196 s.
13:03 pf1 read (net/pf1.sh, slot 12:48 to 13:02). Client pinned to the two threads of one core, live conf, 500 games of split28672 seed 51, perf stat. Same bytes in all 6 runs. All runs had 964 M depth-1 nodes.
| run | CPU s/game | cycles/node | DRAM fills/node | IPC | games/h |
|---|---|---|---|---|---|
| A luck_v23 (first 2 min overlapped my smtchk2, which I then stopped) | 0.448 | 854 | 3.46 | 1.16 | 14,988 |
| B luck_pf TPF=0 | 0.434 | 869 | 3.34 | 1.15 | 17,045 |
| C luck_pf TPF=7 (prefetch on) | 0.410 | 793 | 3.13 | 1.48 | 18,293 |
| D luck_v23 FLIGHT 128 | 0.502 | 931 | 3.51 | 1.07 | 12,129 |
| E luck_pf TPF=7 FLIGHT 128 | 0.451 | 880 | 3.20 | 1.35 | 9,434 |
| F luck_v23 again | 0.454 | 889 | 3.29 | 1.11 | 15,915 |
Reads:
(1) Prefetch saves 8% of CPU per game (0.410 against the 0.445 mean of A, B and F). IPC rises from 1.1 to 1.5, but the DRAM fills per node stay at 3.1 to 3.5, so the misses are overlapped, not removed. My prediction of -15 to -25% was wrong: -8%.
(2) FLIGHT 128 (coordinator's locality angle): the same DRAM fills per node (3.51 against 3.3 to 3.5), 4 times the requests, +12% CPU per game, and 1.7 times the card time. 128 games' tables (about 32 MB) still exceed the 16 MB L3. Closed.
(3) Fills beyond L1 per node: 10 to 13, so about 3 come from DRAM and 7 to 10 from L2 or L3. pf2 (queued) splits them and counts L2 TLB misses.
13:44 pf2 and tp1 read. Same bytes in every run, against pf1_A.
pf2 (cpus 0,1,14,15, 4 workers), counts per depth-1 node. luck_pf TPF=0 (G): L1 misses that hit L2 9.75, L3 0.99, DRAM demand 2.35 (all DRAM fills 3.39), L1 TLB misses 6.3, L2 TLB misses 0.33. TPF=7 (H): L2 8.85, L3 0.60, DRAM demand 1.53 (all 3.22), L2 TLB 0.29.
So page walks are few (0.3 per node), and huge pages are not the lever. DRAM fills sampled (pf2 R, TPF=7): ensure 51%, memmove 20% (the reply and request copies, streaming), fchance 8%, fbest 3%. In ensure, 40% of the DRAM fills are the loop that writes the card's values back into T1. The game's T1 lines left the cache while the other games ran, so each new leaf costs a second miss there.
tp1 (luck_tape, G2048_TAPE=1 = one walk: ensure records the expanded nodes and computes their values from the record once the card answers, depth 2 first, with the same sums):
| run | CPU s/game | cycles/node | requests |
|---|---|---|---|
| K luck_v23 | 0.490 | 907 | 22,427 |
| L TAPE=0 TPF=7 | 0.410 | 775 | 22,412 |
| T TAPE=1 TPF=7 | 0.318 | 582 | 44,652 |
| U TAPE=1 TPF=0 | 0.392 | 695 | 22,405 |
| K2 luck_v23 | 0.501 | 908 | 22,415 |
T against the mean of K and K2: -36% CPU per game. Caveat: the planner lent and moved cpus during these jobs, and luck sets its worker count from its affinity at start (T ran with 4 workers, hence twice the requests), so the runs differ in workers. The next test pins each run to 2 cpus taken at its start.
Built: luck_tape2, with G2048_TAPE=2 = TAPE 1 plus no write of the values into T1. A leaf's T1 slot keeps, in its NaN, an offset into T1.rv, the game's replies in request order since the last clear, and fchance reads it there.
13:52 Correction from techniques agent A: in the stage tables' meta.txt (g, target, hcap, families, eps, scap, dup, gsteps), 31232, 29184 and 25088 are the scap of st11k, st12i and st13c, the highest tile sum each one covers, not floors as written in my summaries. The gap-shift closure stands, because each st table holds a parked 16384.
13:59 tp2 read (net/tp2.sh, 13:45 to 13:58). Each run pinned at its start to the two threads of one core, so 2 workers and 22.4 k requests in every run. Same bytes in all 7, against pf1_A. CPU s per game:
| run | CPU s/game | cycles/node | DRAM fills/node |
|---|---|---|---|
| K luck_v23 | 0.453 | 853 | 3.67 |
| K2 luck_v23 | 0.500 | 904 | 3.56 |
| P prefetch only (TPF=7) | 0.436 | 845 | 3.21 |
| T one walk + prefetch (TAPE=1 TPF=7) | 0.328 | 604 | 3.31 |
| W no write-back (TAPE=2 TPF=1) | 0.330 | 595 | 3.03 |
| W2 = W again | 0.332 | 591 | 3.00 |
| W0 no write-back, no prefetch | 0.399 | 721 | 3.21 |
Reads:
(1) One walk with prefetch: -31% CPU per game against the 0.477 mean of K and K2. That is 1.45 times the games per CPU second.
(2) Prefetch is worth 0.07 s/game once the second walk is gone (W0 0.399 against W 0.330). Alone it was worth 0.02 to 0.04.
(3) Dropping the T1 write-back takes 0.3 DRAM fills per node and no CPU (W = T). TAPE=1 is the simpler candidate.
(4) Card time per run rises (45 to 56-68 s), but other clients shared the card, so this is not read yet.
prof2 (a flat profile of T) is queued, to find the next share toward 0.24 s/game (2x).
14:01 Coordinator: adopt the one walk with prefetch (TAPE=1, TPF=7). Merged: net/tape2.patch applied to src/fastgpu.rs (the repo file was the same as crate_trim2's before, backup net/fastgpu.rs.before_tape). Both variables default to 0, the old path. The change is in src/fastgpu.rs, not src/bin/luck.rs, whose source is unchanged. Building net/luck_v24 from the repo tree (own target dir target_live_tape). net/adchk.sh is queued: v24 on, 1,000 games of split28672 seed 51, against pp_live1; v23, v24 on and v24 off on 500 games at seed 52 (there is no own31744 pool in pools/own).
14:13 adchk read (net/adchk.sh, 14:03 to 14:12). Results:
| run | CPU per game | 32768 | bytes |
|---|---|---|---|
| luck_v24 TAPE=1 TPF=7, 1,000 games of split28672 seed 51 | 0.283 s | 81.00% | same as pp_live1 |
| luck_v23, 500 games seed 52 | 0.435 s | 81.40% | reference |
| v24 on, seed 52 | 0.351 s | 81.40% | same as v23 |
| v24 off, seed 52 | 0.513 s | 81.40% | same as v23 |
The off run's CPU is noise or a small cost of the checks on the old path. Nothing live runs it.
Memory at 500 games in flight: RssAnon 1,825 MB on, 1,605 MB v23, so the record buffers cost about 14%.
Installed /mnt/steamlibrary/g2048math/bin/luck_v24 (md5 0ad7eb0f1110).
Asked scheduling to map, before the new conf goes live:
- SAME_BYTES 0ad7eb0f... to 5f0c6a2e;
- SAME_CANON of the new conf form (72c3acf8a9b1, BIN luck_v24 plus 'export G2048_TAPE=1 G2048_TPF=7' last) to c0761c27...;
- NEUTRAL for G2048_TAPE and G2048_TPF.
The new conf waits in net/player.conf.v24.
14:14 Scheduling mapped luck_v24, the new conf form and the two variables (bases.py). runs/player.conf replaced by net/player.conf.v24 (mv): BIN luck_v24, 'export G2048_TAPE=1 G2048_TPF=7' last. bases.py key a81d905e0877 before and after, also with PLAYER_BIN=luck_v24 and the two variables in the env.
14:24 zc1 read (net/zc1.sh, 14:16 to 14:23): the decoded block cache of the masked tables (luck_z, G2048_ZCACHE=N) on the one-walk client. 500 games of split28672 seed 51, same bytes in all 4 runs.
Block reads: 837 k per 500 games, about 0.9 per move.
| run | hit rate | CPU s/game | sys | page faults | context switches |
|---|---|---|---|---|---|
| ZCACHE=0 | - | 0.316 | 13.6 s | 619 k | 354 k |
| ZCACHE=256 | 7% | 0.330 | 14.5 s | 640 k | - |
| ZCACHE=4096 | 30% | 0.323 | 13.8 s | 573 k | - |
| ZCACHE=0 again | - | 0.332 | 10.8 s | 610 k | 246 k |
Dead: the cache misses too often to help. A 30% hit would save about 2% at about 14 us a decode, inside the run-to-run spread of 5%. Not adopted. Kernel time is about 8% of CPU; the two preads per block read (837 k reads) are a likely part of it.
Next: the order of the prefetches in the walk. Children are pushed in spawn order and popped last first, so the first child popped was prefetched last, right before its use. Prefetching them in reverse order gives the first popped child the longest lead.
14:38 rv1 read (net/rv1.sh, 14:30 to 14:38, A B A B, same bytes in all 4): prefetching a node's children last child first (luck_rv, TPF bit 8) against the live order (TPF=7). CPU per game: A 0.358 and 0.348, B 0.405 and 0.357. Dead: no gain. The live TPF=7 stays.
The same live configuration gave 0.316 to 0.358 s/game across today's jobs (0.33 in tp2), so a single change under about 8% needs A B A B runs to be seen.
14:40 Walk census (net/luck_cnt, the live walk with counters, 500 games of split28672 seed 51, same bytes):
- Calls: 929 k calls walk, and 6.03 M calls are answered at once because every root is held. That is 537 k new roots, so 1.7 walking calls per root.
- Leaf pops: 1.76 G. Of these, 964 M are new (55%), 132 M were held from an earlier call (7.5%), and 666 M were asked earlier in the same call (38%).
- Interior pops: 180 M. Of these, 120 M were expanded, 2.4 M had a value from an earlier call, and 58 M were seen earlier in the call.
- So a walking call has about 1,037 new leaves and 130 expanded nodes. Its record (2,600 spawns of 52 B, about 135 KB) is written before the switch and read after it. It goes cold in between, like T1, so it costs about 2 lines per new leaf each way. That is a large part of the 3 DRAM fills per node.
prof3 (DRAM fills sampled on the live client) is queued to split them by buffer.
14:44 Where the rest goes, live one-walk client (luck_v24, live conf).
prof3, DRAM fills sampled: ensure 67.5% and memmove 17%. Inside ensure, 35% of the fills are the T1 write-back loop, which TAPE=2 removes. TAPE=2 gave 0.3 fewer fills per node and no CPU change in tp2. The stores are prefetched and the store buffer hides them.
st1, strace -f -c, 200 games. Per game:
- pread64 3.7 k: two per masked-table lookup, the frame offset in L.zo and the frame in L.zk. The live tables are blkz/*, with 36 k layers, 1.5 GB of .zo and 72 GB of .zk.
- rt_sigprocmask 3.6 k: one per coroutine switch, glibc swapcontext.
- clock_gettime 0.9 k: a system call here because the clock source is hpet.
- futex and poll 0.7 k.
- openat, close and fadvise: 1.1 k per game in this 200-game run, all at startup (the layer files).
At about 2.7 us each this matches the sys time (8.6% of CPU, 13.6 s of 158 s in zc1).
Levers left and their sizes, each bytes-equal by construction:
- a context switch without the signal mask, about 3%;
- the .zo offsets through a per-thread page cache, about 1.5%;
- the server's request split in one pass (FlatMap + collect is 4.7% of client CPU), about 3%;
- fewer copies of requests and replies in par_games, about 3%;
- TAPE=2, 0 to 3%.
Together about 13%, so 0.33 to about 0.29 s per game, 1.65 times the v23 rate. 2x (0.24) needs fewer CPU leaf pops: 1.76 G pops for 964 M new leaves, most of them on the cold per-game T1 and record. One way is to send the card the depth-2 nodes, so the card expands one more level. That moves CPU time onto the card, which the clients share.
14:59 Levers in one binary, luck_lev (scratch crate_lev), toggled by G2048_LEV bits, all bytes-equal by construction:
- 1: the coroutine switch in own assembly (callee-saved registers, MXCSR, x87 control word), no rt_sigprocmask per switch. Predicted -2 to -3% CPU.
- 2: the .zo offsets through a read-only mapping made on the first lookup of a layer (pread when it fails); 32 maps the .zk frames too. Predicted -1.5% for 2, -1% more for 32.
- 4: the coordinator's dedup idea, done at push time. A filter of 1,024 slots keeps the depth-1 leaves already popped in this call with their tape reference; a child that hits is written into the tape and never pushed. A first visit is never a hit, so the pending order and the requests stay the same. Predicted -3 to -6%: the dups are 38% of pops, but most of them hit T1 lines that are still in L2.
- 8: the server's request split in one pass, and its busy time read from the TSC instead of two clock_gettime per batch. Predicted -1 to -2%.
- 16: the games write their requests into one buffer per worker, which is sent without the concatenation copy. Predicted -2%.
strace stacks (st2, 24 games): 70% of the clock_gettime calls are inside libcuda during the blocking waits (G2048_CUSCHED=block is already the default); 30% are the two Instant reads per request in serve, which bit 8 removes.
lev1 queued: A/X/A/X with X = 31, then each bit, then 63, then A again, and luck_v24 with G2048_GPUPROF=2 for the card time per step.
15:27 lev1, luck_lev, 500 games each of split28672 seed 51, pinned to 2 cpus. All 13 runs gave the same bytes as pf1_A. CPU per game, then user cycles per new leaf:
- LEV 0 (three runs): 0.336, 0.351, 0.342 s; 626, 639, 631 cycles.
- 31 (all of round one): 0.351, 0.358 s; 657, 658. 63: 0.348 s, 663.
- 1, own switch: 0.344 s, 625. No gain visible. strace overstated the cost of rt_sigprocmask.
- 2, .zo mapped: 0.348 s, 635. No gain. 2+32 (.zk mapped too): 0.340 s, 648. No gain.
- 4, leaf filter: 0.402 s, 746. +17%, dead in this form. The filter was per game, so its 24 KB were cold after each switch, the same trap as T1. Round two keeps one filter per worker thread.
- 8, one-pass split and TSC timing: 0.333 s, 614. About -3%.
- 16, one request buffer per worker: 0.325 s, 596. About -5%. DRAM fills per leaf 2.89 against 3.36, the clearest change of the round.
- luck_v24 with G2048_GPUPROF=2: 0.320 s, 602 (one run; luck_lev at LEV 0 may cost a little more than v24, round two runs v24 twice to see it).
Card time per game, from the events of the G run (500 games): upload 1.8 s, zero 4.0, insert 6.6, sort 2.7, value 20.0, combine 4.7, download 6.4. That is 46.2 s, so 92 ms of card time per game, an upper bound because other contexts can share the card. The server thread's host work before the upload ("collect", the request split) is 12.1 s, 24 ms per game, 7.5% of the client CPU. Bit 8 cuts part of it.
lev2 queued: the filter per thread at 2^10 and 2^12 slots with hit counts, 8+16, 8+16+4, 8+16+1, luck_v24 twice.
15:27 Sketch: the card expands depth 2 (the coordinator asked for card time per game against CPU saved, and the client count that saturates the card).
What changes: the one walk stops at depth-2 nodes that T2 does not hold and sends them, with their freeze word, in place of their depth-1 leaves. The card expands each one into its spawns and moves (fz_ok on the card, as ch_insert_cz does now), inserts the depth-1 children into the same hash as today, runs today's insert, value and combine on them, then a new kernel sums each depth-2 node in fchance's order: spawn cells ascending, tile 2 then 4, best move by f32 r + v, the sum in f64, then divided by ne as f32. The CPU writes the reply into T2 (has = 1) and evaluates depth 3 and up from the tape as now.
Card time per game, scaled from the G run step by step:
- depth-1 nodes on the card +14%, because the CPU's T1 no longer serves the 12% of leaves held from earlier calls; value 20.0 to 22.7 s, zero 4.0 to 4.5, sort 2.7 to 3.1;
- insert 6.6 to 8.1 s and combine 4.7 to 5.8 s with the depth-2 layer (0.24 M depth-2 nodes per game, 14.7 raw children each, against 39 M raw leaf inserts);
- upload and download 8.2 to about 1.5 s, because 8 times fewer nodes go each way.
Total about 46 to 50 s per 500 games, so 92 to 100 ms per game, against 92 now.
CPU per game: the leaf pops (1.76 G per 500 games) and the T1 work go; the walk pops about 10 times fewer nodes; the server split and the request copies shrink 8 times. Estimate 0.13 to 0.16 s per game against 0.33.
Saturation: the card serves at most about 10 to 11 games/s either way. Today that takes 10.9 x 0.33 = 3.6 cores of clients; with depth 2 it takes about 1.5 cores. So depth 2 is worth about 2.2 times the games per client thread, and the card ceiling stays the same. It gains machine throughput only while the card clients hold fewer than about 3.5 cores in all, which is the present state (the card is at 40 to 65%).
Hard parts: the exact f64 order on the card (a per-node loop in one thread, no reductions), the cprob cut (a depth-2 node's children are always depth 1, so the cut does not enter the card), and the freeze word at two levels.
15:43 Depth 2 on the server, stage 1 (coordinator's decision: build it, exactness first). G2048_LEV bit 64: the one walk sends each depth-2 node it would expand (T2 has no value and it is new in this call) with D2F (bit 31) in its freeze word, and writes the reply into T2. A T2 entry sent in this call holds D2N | reply index, so a second visit in the call reads the reply. Stage 1 expands and sums on the server's host thread, in fchance's order, to check the protocol before the kernels. d2chk (64 games of split28672 seed 51, luck_lev3): LEV 64 and LEV 88 (64+16+8) give the same bytes as luck_v24, and also with --tfreeze 7:4:0:4:99999999:128 (814.8 frozen boards per game), so the freeze word is right at both levels. Entries per request fall from 6,045 to 2,107, not 8 times: many leaves are depth-1 nodes cut from deeper nodes by cprob, and those still go as leaves.
Stage 2 (bit 128) is building: d2_cnt, ch_scan, d2_list make the children on the card, they come back to the host and go out with the depth-1 nodes, and d2_comb sums the depth-2 nodes on the card from dv. The download and re-upload of the children is a first form, to be removed once the bytes hold.
15:50 lev2 (luck_lev2, 12 runs, all the same bytes as pf1_A). CPU per game:
- LEV 0: 0.335, 0.336, 0.319 s. luck_v24: 0.334, 0.336 s, so LEV 0 costs nothing.
- Leaf filter, one per worker thread: 2^10 slots 0.359 s, 2^12 0.369 s. It catches 315 M and 360 M of the 666 M repeats (18 and 20% of the 1.76 G pops), but each pop now pays a probe. Dead, at +9 to +12%. The repeats are cheap because the T1 line is still in L1 or L2.
- 8+16: 0.309, 0.299 s (543 to 558 cycles per new leaf against 586 to 623). This is the stack to keep, about -8%.
- 8+16+1: 0.304 s. The own switch adds nothing; dropped.
- 8+16+4: 0.328, 0.311 s. The filter hurts on the stack too.
The "server busy" of the bit-8 runs read 7,000 to 9,800 s: the TSC is not synchronized across cores on this machine (the reason the clock source is hpet), so a batch timed on two cores gets a wrong length. Bit 8 now keeps Instant (two reads per batch, about 0.3% of CPU) and keeps only the one-pass split.
15:52 Depth 2 on the card, stage 2 (luck_lev4, G2048_LEV 192 = 64 + 128): the kernels d2_cnt, d2_list and d2_comb, children made on the card and summed from dv when the list fits one part (host sum from the downloaded cref and crew otherwise). d2chk: LEV 192 and 216 (192+16+8) give the same bytes as luck_v24 on 64 games, with and without the freeze. d2sp queued: 500-game speed runs V, Q (216), B (24), D (192), V2, Q2, and Q and V with G2048_GPUPROF=2 for the card steps.
16:12 d2sp (luck_lev4, 500 games, 8 runs, all the same bytes as pf1_A). CPU per game and play time (one client on 2 cpus):
- luck_v24: 0.309 and 0.330 s, play 89.7 and 111.1 s.
- 24 (16+8): 0.265 s, play 71.5 s.
- 216 (depth 2 on the card + 16 + 8): 0.228 and 0.249 s, which is -25% CPU against v24. But play is 109.9 and 114.8 s and the server is busy for nearly all of it, so the card is the limit.
- 192 (depth 2 alone): 0.266 s, play 142.8 s.
Card steps (G2048_GPUPROF=2, 500 games), 216 against v24:
- depth-1 nodes on the card: 1.55 G against 0.96 G (1.6 times, because the children are not made unique);
- zero 11.0 against 7.3 s, insert 11.6 against 6.7, sort 4.6 against 2.9, value 32.5 against 21.6, combine 7.1 against 4.9;
- "send", the step after the part loop where d2_comb and the host sum run: 36.6 s against 0.7;
- "collect", which includes the children's round trip: 22.4 s against 12.4.
So this first form doubles the card time per game (110 s against 50 s per 500 games). Three fixes, built as luck_lev6 and luck_lev7:
- bit 256 writes the children straight into db (no round trip);
- bit 512 makes the children unique on the card (dd_ins, dd_own, dd_rep, scan, dd_put, dd_map; equal boards with different freeze words stay apart);
- db, dfz and dv now hold the whole list and each part works at its offset, so d2_comb always runs on the card (the 36.6 s came from the host sum of the requests bigger than one part).
16:26 luck_lev7 (bits 256, 512 and whole-list buffers) passed the 64-game byte check (LEV 960 and 984, with and without the freeze) but died at 500 games with CUDA error 700 (illegal address) at LEV 984 and 472. The server error was silent: serve() sent it to the ready channel, which nobody reads after the start, and the clients only saw RecvError. The server now prints it ("gpu server stopped: ..."). Cause: a part that holds only some of the children made on the card took 8 x (empty cells of all children) as its count. That is a safe bound for the leaf table but not for ch_insert_c, which runs one thread per (cell, tile) entry and read past the written entries of del. Fix (luck_lev8): for those parts the exact count comes from the scan totals (one 4-byte-per-block download). The 64-game check missed it because no 64-game request is larger than one part (2^18). The check is now repeated with G2048_GPUCHUNK=4096, so every request spans parts.
Dead: the host sum for requests larger than one part (36.6 s of 133 s card time per 500 games). Removed by the whole-list buffers.
16:41 Prediction for sat.sh (two clients at once, 500 games each): Q (luck_lev8, LEV 984) together 1.3 to 1.5 times one client (about 33 to 38k games/h); V (luck_v24) together 1.6 to 1.8 times one client (about 33 to 38k games/h).
16:41 d2sp8: luck_lev8 (md5 54fa50d2). The 64-game byte check passed at the default part size and again with G2048_GPUCHUNK=4096 (LEV 960 and 984, with and without the freeze). Then 500 games per run, all the same bytes as pf1_A. CPU per game, play time and server busy per 500 games (one client on one core pair):
| run | CPU s/game | play s | server busy s |
|---|---|---|---|
| V luck_v24 | 0.311, 0.306 | 93.1, 80.3 | 46.3, 46.4 |
| Q 984 (8+16+64+128+256+512+... = depth 2 on the card, children resident and made unique) | 0.167, 0.161, 0.158 (GQ) | 71.5, 68.2, 68.1 | 65.4, 64.3, 64.9 |
| R 472 (children resident, not made unique) | 0.192 | 96.2 | 90.9 |
| B 24 (16+8) | 0.287 | 81.8 | 39.9 |
Q against V: CPU -47% (0.162 against 0.309 s/game), play -21%, server +40% (130 against 93 ms per game). Making the children unique saves 28% of the server time (R against Q). One Q client keeps its server busy 95% of the play time.
Card steps (GPUPROF=2) for Q against v24 (GV of d2sp): collect 15.0/12.4, upload 0.6/1.9, zero 2.0/7.3, insert 11.4/6.7, sort 6.5/2.9, value 19.0/21.6, combine 4.9/4.9, download 3.0/5.8, send 2.3/0.7. The totals are equal under GPUPROF (64.7/64.2 s). So the 19 s gap without the profile is lost overlap: Q has three more syncs per request (the nc, nu and ce downloads) and more host work in collect.
16:49 sat2 read (two client jobs of one core each at the same time, 500 games each, all four outputs the same bytes as pf1_A; the Q pair started 9 s apart):
| phase | each client, play s | server busy s | together games/h | one client alone games/h (d2sp8) |
|---|---|---|---|---|
| Q luck_lev8 984 | 102.4, 100.3 | 99.1, 99.4 | 35,500 | 25,200 to 26,400 |
| V luck_v24 | 90.3, 88.1 | 62.2, 62.2 | 40,300 | 19,300 to 22,400 |
Prediction was 1.3 to 1.5 times one client for Q: measured 1.37. For V: 1.6 to 1.8, measured about 1.9. Q is at the card limit with two clients (each server busy 99% of its play). V is not yet at the limit with two (servers 69% busy).
Cores at these rates: Q 35,500 games/h x 0.162 s = 1.6 cores. V 40,300 games/h x 0.309 s = 3.5 cores. So Q gives about 88% of the V rate on 46% of the cores. The card ceiling is lower with Q (about 35 to 36k against 40k or more), because the depth-2 work on the card costs more than it saves there.
17:00 luck_v25 built from the repo tree (own target dir target_live_tape): md5 54fa50d265da, the same file as luck_lev8, so every lev8 check applies to it byte for byte. adchk25 queued (1,000 games seed 51 at LEV 984 against pp_live1, 500 games seed 52 at 984 and at 0 against luck_v23). The conf waits in net/player.conf.v25 (BIN luck_v25, 'export G2048_LEV=984' last).
17:01 Coordinator: adopt v25, then build the adaptive switch. Written as luck_lev9 (net/levpatch10.py on the v25 source): G2048_D2AUTO=T steers the share p of calls that send their depth-2 nodes. Every 100 ms the server reads its busy fraction b and moves p by G2048_D2GAIN (0.5) x (T/100 - b), within 0 to 1. A call picks depth 2 by a running sum per thread. Both kinds of call give the same values, so the bytes cannot depend on p. The log line gives the share of depth-2 calls.
Predictions for d2au (one client, 500 games): A92 0 to 8% faster than Q in play time, CPU per game 0 to 15% above Q, with a depth-2 share of 70 to 95%. A85: play the same as Q to 5% slower, share 50 to 80%. With two clients (next test), A92 together 38 to 41k games/h against Q's 35.5k.
17:05 adchk25 read (net/adchk25.sh, 16:59 to 17:05), all three the same bytes:
| run | CPU per game | 32768 | bytes |
|---|---|---|---|
| luck_v25 LEV 984, 1,000 games of split28672 seed 51 | 0.158 s | 81.00% | same as pp_live1 |
| v25 LEV 984, 500 games seed 52 | 0.163 s | 81.40% | same as luck_v23 (ad_v23s52) |
| v25 LEV unset, 500 games seed 52 | 0.313 s | 81.40% | same as luck_v23 |
The v24 rows of adchk (14:13): 0.283 s on seed 51 at 1,000 games, 0.351 s on seed 52. Installed /mnt/steamlibrary/g2048math/bin/luck_v25 (md5 54fa50d265da). Scheduling asked to map, before the conf swap: SAME_BYTES 54fa50d265dafc635ee6abd0445658b0 to 5f0c6a2e; SAME_CANON of the v25 conf form (fb29c2a47171f7acc0373aa25fa8b35b, net/player.conf.v25) to c0761c277be8d18daf8a2d745154ad8d; NEUTRAL for G2048_LEV (G2048_D2AUTO and G2048_D2GAIN only after their own byte check).
17:06 Scheduling mapped luck_v25, the v25 conf form and G2048_LEV (bases.py, 17:07). runs/player.conf replaced by net/player.conf.v25 (mv; the old one is in net/player.conf.before_v25): BIN luck_v25, 'export G2048_LEV=984' last. bases.py key a81d905e0877 before and after. Note for tests from now on: the conf exports G2048_LEV, so a G2048_LEV given in the environment is overridden. Use PLAYER_CONF with a copy to test other bits.
17:18 d2au first read (one client, 500 games, same bytes as pf1_A in all): Q (984) play 71.9 s, CPU 0.163 s/game, server 64.8 s. A92 play 77.1 s, CPU 0.226, server 66.0, depth-2 share 68.2%. A85 play 75.7 s, CPU 0.255, server 62.5, share 46.8%. V play 94.3 s. The prediction (A92 0 to 8% faster than Q) is wrong: the switch is 5 to 7% slower than pure depth 2 at one client. The server time hardly falls as the share falls, because every request still carries depth-2 nodes and pays the fixed cost of the depth-2 block. A fit to the three points: about 14 s per 500 games (0.63 ms per request) is that fixed cost, and Q's node work is about 51 s. The 64-game checks at targets 30 and 60 drove the share to 1 to 2%: with 64 games the server is busy most of the time whatever the share.
So the sync merge is the larger lever: if the fixed cost goes, Q's server time would be near V's (46.5 s) and Q would beat V at every client count. Two-client test of the switch (sat3) queued.
17:21 Sync merge written ahead of the switch's two-client read, because the one-client read showed the fixed cost of the depth-2 block (net/levpatch11.py, bit 1024, luck_lev10). The host sizes the depth-2 buffers from a bound (8 per empty cell of each depth-2 node, at most 2^20), nsum writes the children count and the unique count into a device word, the dd_*2 kernels read the count there, and the host downloads (count, unique count, empty cells) once. That is one sync where there were three. Predictions for d2s1 (500 games, one client): S1 (LEV 2008) server 50 to 56 s per 500 games against Q's 65, play 60 to 68 s, CPU per game the same as Q (0.16 s). Test conf: net/player.conf.lev (the live conf with 'export G2048_LEV=${G2048_LEV:-984}').
17:25 d2au second round (one client, same bytes): Q2 play 69.5 s, CPU 0.153; A92b play 69.5 s, CPU 0.246, share 47.2%; A85b play 75.8 s, CPU 0.258, share 41.6%. Over both rounds the switch at one client is no faster than pure depth 2 (A92 77.1 and 69.5 s against Q 71.9 and 69.5 s) and costs 40 to 60% more CPU. sat3 (the switch with two clients) did not run as a pair: the planner held the second client for card memory (1,359 MiB free, 1,161 + 300 needed), so I stopped both jobs (by PID) instead of letting one hold a core at the barrier. To be run again when the card has room.
17:41 d2s1 read (luck_lev10, 17:28 to 17:40, ended before the union's window). The 64-game byte checks at LEV 2008 passed at both part sizes, and all six 500-game runs gave the same bytes as pf1_A. The card was shared with the scheduling filler (a v25 client, 874 MiB on the card) for the whole job, so every play time is under contention:
| run | play s | CPU s/game | server busy s |
|---|---|---|---|
| Q 984 | 98.6, 99.3 | 0.159, 0.154 | 97.6, 98.1 |
| S1 2008 (one sync) | 96.0, 101.1 | 0.164, 0.151 | 94.4, 98.7 |
| V luck_v24 | 83.0 | 0.312 | 60.9 |
The one-sync path gives nothing measurable (-3% and +2%), so the prediction (server 50 to 56 s) is wrong, and so is my reading of the 14 s fixed cost as sync waits. The three syncs are not where the depth-2 block loses time. Bit 1024 stays out.
The larger finding: with a second card client present, one v24 client plays 16% faster than one v25 client (83.0 against 98.6 s), at twice the CPU. Under card contention the card time per game decides, and v25 spends more of it (sat2: two v25 clients fill the card at 35,500 games/h). Card memory per client also rose: v25 clients hold 680 to 874 MiB against about 422 MiB for v24. The likely cause is the per-part buffers (hash table and dmine/drew/dlp, up to 128 x 4 B x 3 per node), which grow with the larger requests.
17:46 Decisions (coordinator): v25 stays live; D2AUTO is not adopted; bit 1024 stays out. The depth-2 choice will be made per client at launch: 984 while cores are short, 0 when four or more cores are free and the card is the limit. Draft conf net/player.conf.v25b ('export G2048_LEV=${G2048_LEV:-984}', canon d17001c9) sent to scheduling for after the union, with a byte check at LEV 0 and 984 before any swap. cmem (card memory of one v25 client at G2048_GPUCHUNK 2^18, 65536 and 32768, declared 3 GB) waits behind the union's reserve.
17:46 Prediction for cmem, from the per-part buffers (leaf hash about 1.5 KB and dmine/drew/dlp/dlp2 about 2 KB per node of a part, plus a context of 150 to 250 MiB): peak card memory 700 to 870 MiB at the default part size, 350 to 450 MiB at 65536, 300 to 350 MiB at 32768. Play time 0 to 8% longer at the smaller parts, because leaves are shared only inside a part.

### 18:13 chain store reader (coordinator's order 17:52): design and predictions
The play-time reader of Lean's chain cut, in data's format, with data's read (src/bin/repr_store2ply.rs). Module src/chainstore.rs (scratch crate speed/cslab until it is checked), builder and check binary src/bin/chainstore.rs, lab copy of minitail speed/cslab/src/bin/minitail_cs.rs (MINI_CSOUT writes the lab cut as store inputs and checks the store's leaf against minitail's on every state; MINI_CSREAD plays the 2-ply search with every leaf read from the store, no exact solve).
Format per scale: BBHash (gamma 2) in 64-byte blocks, word 0 the rank of the block and 448 bits after it, so a probed hash level is one cache line; then one u32 a board, fingerprint 20 bits and value 12 bits (v = c / 4095, the same f32 arithmetic as repr_store2ply's u12 arm). An f32 code (u64 a board, fingerprint 32 bits) exists for exact tests. Bags: exact keys, open addressing, 24 bytes a slot. The read: dead 0; no gap: store, bag, 0; a gap near the chain (G - j <= d, Lean's d, data's S2P_D + 1) or at the last scale: store unshifted first (Lab: read like no gap); else shift at the lowest gap and read one scale lower; past the last scale 0. The bit functions (has_move, lowest gap, shift, canon of the 8 turns, bag key) agree with repr_store2ply's on 2,000,000 random boards.
Predictions: keys 3.7 to 3.8 bits a board, so 4.45 to 4.50 bytes a board with the u32; lab three-stage 99.99% cut (5.17M boards) about 23 MB, full base cut (3.40M) about 15 MB. One thread: leaf in cache 25 to 40 ns, random over the whole store 80 to 150 ns (it fits the 16 MB L3 but 8 busy cores share it), a non-member board 40 to 80 ns. Equality: the f32 store gives minitail's leaf bit for bit on all 195.3M lab states (fingerprint false reads under 1 expected) and so the same 2-ply value, 0.998636 at the 99.99% cut; u12 changes most leaves by about 6e-5 on average and the 2-ply value by under 1e-5. Full scale (values not solved yet, so hash values and bags of the kept boards' classes): the store differs from repr_store2ply's read only on fingerprint false reads, about 1e-6 a non-member probe.
18:28 chain store, first reads (fast lane; normal jobs wait behind the union's reserve). I cancelled cmem (speed_1124_174149) at 18:14 because it deadlocked the union: the union waited "GPU first" on it while it waited on the union's reserve, and the card sat idle for 10 minutes. It goes again after the union.
Full scale, the base cut of sq/keep9999_L* (values are not solved yet, so hash values with 1% NaN, and bags made from the kept boards' classes). Built by the new chainstore binary:
| store | boards | bytes a board | keys and values | check against repr_store2ply's read |
|---|---|---|---|---|
| base, u12 + fp20 | 3,367,813 | 4.472 (hash 3.77 to 3.80 bits) | 15.06 MB | 1,667,910 child reads equal, 0 of 125,547 moves differ |
| keepv5 cut, d = 3 (S2P_D 2), u12 | 6,628,611 | 4.471 | 29.64 MB | 1,156,196 equal, 0 of 66,575 moves differ |
| base, u16 + fp16 | 3,367,813 | 4.472 | 15.06 MB | 27 reads differ (false reads, up to 0.98), 4 of 125,547 moves differ |
One thread (fast lane, on a core shared with another job):
| read | base store (15 MB) | d = 3 store (30 MB) |
|---|---|---|
| store read alone, member, random order | 72 to 78 ns (15 ns in cache) | 85 ns (17 ns) |
| store read, a board one tile away | 73 to 80 ns | 96 ns |
| leaf (canon, gap chain, store, bag), random order | 153 to 180 ns (41 to 44 ns in cache) | 182 to 208 ns (56 ns) |
| leaf batched over the leaves of a search node (13 to 17 a node) | 76 to 82 ns | 117 to 125 ns |
| repr_store2ply's HashMap read | 195 to 214 ns | 211 ns |
False reads per non-member board: 3.5e-7 to 1.4e-6 at fp20 (2^-20 is 9.5e-7), 1.13e-5 at fp16. Batching is a factor 2. Prefetching deeper hash levels or the bag slot adds nothing measurable. Predictions held for bytes (4.45 to 4.50) and the store read (80 to 150 ns). The leaf one by one is slower than predicted because a board outside the store walks about three hash levels before its fingerprint fails.
G = 4 lab end to end (Lean's single shift with the lower stage cut: MINI_MASS = MINI_MASS4 = 0.99, 258,005 + 17,692 boards). minitail_cs MINI_CSOUT: the f32 store gives minitail's leaf bit for bit on all 16,777,216 states. The 2-ply player value read from the stores:
| leaf | 2-ply value |
|---|---|
| minitail (exact 0.998986427) | 0.998743659 |
| store, f32 | 0.998743659 (equal) |
| store, u12 + fp20 (data's choice) | 0.998672253 (-7.1e-5) |
| f32 store holding the u12 values (no false reads) | 0.998672253 |
| store, u14 + fp18 | 0.998718800 (-2.5e-5) |
| store, u16 + fp16 | 0.998735096 (-8.6e-6) |
All at 4.473 bytes a board. So the lab's loss is the 12-bit value step (2.4e-4), not the fingerprint: 8 false reads on 16.8M leaves change nothing. Lab values sit near 1 (start 0.999), where moves differ by 1e-5 to 1e-4. Data measured on real move values (median 0.0074) a u12 loss of 3e-5 a game, so the choice should be made on the real values when the union lands. The code is a build option (--code u12|u14|u16), same bytes. Installed: src/chainstore.rs, src/bin/chainstore.rs, and "pub mod chainstore;" in src/lib.rs (the repo crate type-checks with it). G = 5 lab (speed/cs/lab5.sh, three-stage cuts 0.9999 and 0.99) queued as speed_1124_182714, 1 core, 3 GB, behind the union's reserve.

19:35 Store advisor in real play (coordinator's order of 19:25). Data's plain 99.99% cut of the all-arrival 32512 closure: 8,738,303 canonical boards, every one advised by uni8q (opt3/cut32512_plain9999.u64); solve A's values for them come from data's job data_1124_192808 (repr_probeu, held behind the union). The store: one scale, no shift, no bag, u12 values with 20-bit fingerprints, so about 39 MB. Built into luck as G2048_CHAINSTORE=PATH:I (I = uni8q's place in --umask, 1 in the live conf). On a board where table I is the first to advise and the store holds the board, the move is the best 2-ply move over the store's values: per move the spawn expectation of the child values, 1 for a win, children the store does not hold read 0 (data's repr_store2ply semantics), played when that best value is above 0. Elsewhere table I gives no advice and the next tables and the search decide, as in G2048_MASKKEEP. G2048_CSCHECK=1 finds and scores the store's move but plays the table's move. Source: speed/crate_adv (patch speed/adv/patch_cs.py, also adds ChainStore::leaf_found and ::moves2).
Predictions. (1) Flag unset: the bytes of luck_v25 (the code path is the same). Check mode: the bytes of the run without the store. (2) Check mode from our32512 (about 124 advised boards a game): the store holds 97 to 99.9% of them (live play is 3-ply among the allowed moves, the closure's player is f94, so live play leaves the closure's boards a little). Full boards (every legal move's children held) are few, 5 to 25%, because the children of moves the closure's player did not take are mostly outside the cut. On full boards the store's move is allowed on 99.9% or more (the values are exact up to the u12 step). On answered boards that are not full, the move is allowed on 97 to 99.5%. The store's move equals the played move on 85 to 95% (the search breaks ties among allowed moves its own way). (3) Paired play from our32512, store against the live mask: -0.3 +- 0.5 points on the win, because A's values count list exits as 0 and the search sees past them where the store cannot.

20:19 v25 client panic at start-up (coordinator's order). Two base chunks died the same way: c_a81d905e0877_empty_4000_2 chunk 3 at 17:58:46 and c_a81d905e0877_empty_4000_1 chunk 13 at 19:41:45, both within a second of the previous chunk's exit and within 5 s of their own start, right after "G2048_NETDROP". The panic is fastgpu.rs:976, the worker waiting for a reply of the client's own card thread (serve()). RecvError means serve() returned an error (a CUDA call failed). Its wrapper prints "gpu server stopped: <error>" after serve() returns, but the pending requests drop first as serve() returns, so the worker wakes, panics, and panic = "abort" ends the process before the print. The cause was lost. The shared f94 server was up (the client had just read its weights; the planner stopped it 67 s later for "no client for 61 s"). Card memory from runs/q/util.jsonl: 7139 MiB used at 17:57 (server and two clients), 6448 at 19:41 (server and one client) of 8188, so no plain lack of room at 19:41.
Rerun of chunk 13 alone on luck_v25: ran (exit 0, 256 games). Then at once on the diagnostic client luck_cs2 (md5 0159283749b1): ran, the same bytes (out and trace), no wait for room. So the failure does not repeat on the same games. The batch a client's card thread serves depends on timing (requests that arrive together are served together), so a size-dependent card error at the first, largest batches fits both facts. That is a guess, not shown.
Fix in the repo (speed/adv/patch_gone.py, error paths only; backups speed/adv/fastgpu.rs.before_gone and cuda.rs.before_gone): when the card thread of a client ends, a waiting reply or a new request now prints "--gpuflight: the card server thread of this process stopped, ...: <the CUDA error>" and exits with code 3 (the error is recorded before the print and the worker waits up to 10 s for it). An allocation that finds no room waits and tries again every 0.5 s for up to G2048_ALLOCWAIT seconds (default 120). Same bytes as luck_v25 on chunk 13 (256 games, out and trace). Running: 40 back-to-back client starts on the diagnostic client (256 games from empty, FLIGHT 512, LEV 984, each stopped after 20 s), to catch the error text.
20:59 Start test: 40 client starts in a row on the diagnostic client (256 games from empty, FLIGHT 512, LEV 984, each stopped after 20 s, the next one a second later): no failure. So the start-up failure is rarer than 1 in 40 starts in this setting. Two in about 60 chunk starts today fits that. The cause stays unknown until the fixed client meets it and prints the CUDA error.
luck_v26 candidate built from the repo tree (target_live_tape, md5 f01a0ef07b56c92a56badb78e85adabc): G2048_CHAINSTORE advisor (off unless set), the clean exit with the error text when a client's card thread ends, allocations that wait for room. Byte check against luck_v25, 64 games from empty seed 81: the live conf, same out; runs/sched/player_f512.conf with a trace, same out and same trace; player_f512l0.conf (LEV 0), same out. Times were measured on idle second threads beside the union, so they say nothing about speed, and the changes do not touch the search. Installed as /mnt/steamlibrary/g2048math/bin/luck_v26 (new file). The swap of BIN in runs/player.conf waits for the coordinator and for scheduling's map of the md5.
21:10 luck_v26 LIVE: runs/player.conf BIN=luck_v26 (md5 deb064f5, old conf in speed/net/player.conf.before_v26) after scheduling's 16-game trace check (same out and trace as v25, speed_1124_210518) and its maps (SAME_BYTES f01a0ef0, SAME_CANON 938f02c5). bases.py key a81d905e0877 after the swap. A third start-up failure of a v25 chunk came at 21:07 beside scheduling's check client (log overwritten), so all three had a second client starting or leaving on the card.

## 2026-11-25 02:11: the plain u12 store against uni8q in play (architecture agent), prediction before the run
The store is solve A's values on data's plain 99.99% cut: 8,738,303 boards, 39.07 MB (4.47 bytes a board), against uni8q's 21 GB.
Fidelity (1,000 games from our32512, seed 73, check mode, same bytes as flag off): it answered 58,067 boards (58 a game); uni8q
allows its move on 58,012 (99.91%), on all 2,210 full boards; f32 store 58,017, so u12 costs 5 boards. Its move equals the played move on 95.9%.
Prediction for the paired play (8,192 games: seed 75 on all 5,839 boards of our32512, seed 76 on the first 2,353; luck_cs3, store
arm G2048_CHAINSTORE=a_u12.cs:1 against flag off): difference 0 within 2 SE, SE about 0.3 to 0.5 points. Reason: the store's move is
one uni8q allows on 99.9% of its boards, and Lean found that no advisor on the union gains over uni8q in 32512 to 32848.
02:15 Result: store arm 84.64% against flag off 84.94% on the same 8,192 games: difference -0.29 +- 0.14 points luck-adjusted, plain -0.38 +- 0.21.
The prediction (0 within 2 SE) failed by a little: the store plays about 0.3 points worse. It answered 477,197 boards (58 a game, 81% of the
boards asked). Cause: uni8q is a mask and the search picks among the moves it allows; the store picks one move itself (its argmax), and that
move differs from the search's pick on 4.1% of answered boards (about 2.4 a game, 95.9% equal at seed 73). Those boards carry the loss.
So the u12 store is faithful to uni8q's mask (99.91% allowed) but not to the player. Next: a mask mode (store gives the allowed set, moves with
value within a tolerance of the best, and the search picks), the real analogue of uni8q. Files: speed/adv/pr_off.txt, pr_u12.txt, pair.sh.
G=5 lab at cut 0.9999 (minitail 0.998636): u14 0.998639320 (+3.3e-6), q12x 0.998539390 (equal to u12); the 0.99 cut is still queued in --low.
02:20 Finding of the run above, stated plainly: a 2-ply argmax over the store's values plays worse (-0.29 +- 0.14) than the search choosing inside
uni8q's mask. The store's values are fine for the mask (99.91% allowed); the loss is in letting a 2-ply argmax pick among the allowed moves.
Mask mode (coordinator 02:20, luck_cs4 md5 51bf6adc, speed/adv/patch_mask.py; G2048_CSMASK=1): the store gives back an allowed set by
uni8q's own rule (blku::pass_v): best = largest legal 2-ply value, advice only if best > vmin (0, no --vmin in uni8q's build), allowed = legal
moves with value >= best - eps (eps 0.0002 from uni8q's meta.txt, f32), no advice when that is every legal move; held boards take the store's
answer in uni8q's place (no advice: the tables after uni8q), boards not held ask uni8q. Prediction: the u12 step (2.4e-4) is above eps, and
solve A is another solve than uni8q's (lower bounds at the list edge), so the sets are equal on about 90 to 97% of the boards where both
advise, f32 and u16 higher than u12; paired play (seeds 75 + 76 against the flag-off outs of luck_cs3, valid if flag off has the same bytes)
within 2 SE of 0, SE about 0.14.
02:25 Mask mode results. Flag off on luck_cs4: the same bytes as luck_cs3; check mode (u12, u16, f32): the same bytes as flag off (1,000 games, seed 73).
Set equality on the 58,067 boards where both advise: u12 56,064 (96.55%), u16 56,950 (98.08%), f32 56,950 (98.08%). Held boards where uni8q
advises and the store gives no advice: 12. Boards not held where uni8q advises: 246 (14,201 not held). Where the sets differ (dumps), f32:
store narrower 1,055, wider 4, crossed 58; u12: narrower 1,516, wider 429, crossed 58. So solve A's values (lower bounds near the list edge)
drop moves uni8q allows, and u12's step (2.4e-4 against eps 2e-4) adds splits both ways. The played move is in the store's set on 98.9% (u12)
and 99.18% (f32) of held boards.
Paired play, the same 8,192 games against the flag-off outs (84.94%): u12 mask -0.26 +- 0.10 luck-adjusted (plain -0.38 +- 0.15); f32 mask
-0.13 +- 0.08 (plain -0.28 +- 0.12). Prediction (within 2 SE of 0) failed for u12, held for f32 on the luck-adjusted column only. About half
of u12's loss is rounding and half is the values. u16 (the same 39 MB as u12: 16-bit value, 16-bit fingerprint) runs now.
02:27 u16 mask (39.07 MB, the same size as u12): -0.13 +- 0.08 luck-adjusted (plain -0.28 +- 0.12), the same as f32. So the play store should be
u16, not u12: rounding costs nothing at u16, and the remaining -0.13 comes from solve A's values. Where its set differs from uni8q's, the store
drops a move uni8q allows (1,055 of 1,117 boards, about 1 a game). Next for the values: exits from the list valued above 0 (uni8q's own value or
an estimate) in the solve, or no exclusion of a move whose children the store does not all hold. Files: speed/adv/pm_u12.txt, pm_f32.txt, pm_u16.txt, mask.sh.
02:30 G2048_CSMASK=2 (coordinator 02:30; luck_cs5 md5 78b63e93, speed/adv/patch_mask2.py): as mask 1, and a legal move whose children the store
does not all hold (its 2-ply value is a lower bound) stays allowed. Prediction: most of the 1,055 narrower sets of u16 close, set equality
above 99%, some new wider sets; paired u16 (same games, same flag-off outs) -0.05 +- 0.08, so within 1 SE of 0.
02:32 DEAD: G2048_CSMASK=2 (keep a move whose children are not all held), u16 store, the same 8,192 games: -6.58 +- 0.30 luck-adjusted (plain
-6.80 +- 0.35); prediction was -0.05. Check (1,000 games, same bytes as flag off): a move was kept on 55,841 of 58,080 held boards, the sets
equal uni8q's on 2,231 only, and the store gave no advice on 21,619 boards where uni8q advises. Reason: data's cut holds the children of the
closure player's move (the first allowed of L, R, U, D), so almost every held board has a legal move with children outside the cut, and most
of those are moves uni8q forbids. A missing child is no sign of an allowed move. The 1,055 narrower boards of mask 1 need real values for the
other allowed moves: the closure solve would expand every move inside the eps set, not only the first one (data's cut grows). Mask 1 with
u16 (-0.13 +- 0.08) stays the best store result. Mode 2 stays in the code, marked dead. Files: speed/adv/mask2.txt, pm2_u16.txt.
02:47 Merged into the repo (not committed): patch_union.py, patch_union2.py, patch_mask.py, patch_mask2.py (mode 2 marked dead) on
src/bin/luck.rs (c2d894d1 -> 93e56b0d), src/chainstore.rs (f5997d61 -> a8b1de8b), src/bin/chainstore.rs (72024379 -> 40be75a4); backups
speed/adv/*.before_merge. Repo build luck_v27c (md5 c5da50ec, target_live_tape) against luck_v26 (f01a0ef0), 64 games from empty: live conf
same out, player_f512.conf same out and trace, player_f512l0.conf same out. Flags on: argmax store play (u12, seed 76, 2,353 games) the same
bytes as luck_cs3; mask 1 play (u16) the same bytes as luck_cs4; the repo chainstore builds the same a_u16.cs file. runs/player.conf unchanged
(BIN stays luck_v26: the flags are off there, and no store mode gains).
05:31 Data's eps-set cut (opt3/cut32512_eps9999_A.bin, 11,605,209 boards: the closure plays every move of uni8q's eps set, free boards held,
ranked by need weight; list exits still count 0). Test: u16 store, mask 1 on luck_v27c, the same 1,000 fidelity games and the same 8,192 pairs.
Prediction: the 1,055 narrower sets mostly close (under 300 left), set equality above 99.3%; paired -0.03 +- 0.08, within 1 SE of 0.
05:32 Eps-set store result. u16 store e_u16.cs: 11,605,209 boards, 51.89 MB (4.47 bytes a board), against uni8q's 21 GB. Check mode on the 1,000
games: same bytes as flag off. Where both advise, the same set on 58,221 of 58,322 (99.83%, was 98.08%); another set 101 (store narrower 92,
wider 4, crossed 5); uni8q advises and the store not 1, the store advises and uni8q not 8; boards not held where uni8q advises 2 (was 246); the
played move in the store's set on 60,819 of 60,863 held boards (99.93%). Paired play, the same 8,192 games against flag off (84.94%):
-0.05 +- 0.03 luck-adjusted (1.7 SE), plain -0.10 +- 0.04 (2.5 SE). Prediction (-0.03, within 1 SE) failed: the store is close but not yet
exact. The paired SE fell from 0.08 to 0.03 because almost every game is now the same. What is left is about 0.1 differing sets a game, mostly
narrower, the place where list exits still count 0 in solve A. Next for data: give list exits a value above 0 (uni8q's own value) in the solve,
then the same test. Files: speed/adv/epsm.sh, epsm.txt, pe_u16.txt, e_u16.cs.
05:38 Data's reading of the 101 differing sets: solve A and uni8q share one frame (same list, smin 32512, dup 10, scap 32848, hcap 160), so list
exits are not the cause. The cause is moves2, where a child the store does not hold counts 0. The cut's light end has children below the cut.
Data builds the fringe now (repr_fringe: the eps-set children of every cut board that are not in the cut, valued by solve A, about 1 h).
G2048_CSFRINGE=PATH (luck_cs6 md5 b1ff45df, speed/adv/patch_fringe.py, crate only): a second store read for values only, on a child the main
store has no value for. held() reads the main store only, so fringe boards never answer. Smoke: without the flag, the same bytes as luck_v27c
(mask 1, e_u16, seed 76); with a stand-in fringe (a_u16.cs), check mode gives the same bytes as flag off.
08:48 Data's fringe (opt3/cut32512_epsfringe_A.bin, 6,779,269 boards: every listed child of an eps-set move at a cut board that is not in the cut,
valued by solve A). Test: e_u16.cs answers, a u16 fringe store gives values only (G2048_CSFRINGE), mask 1 on luck_cs6, the same 1,000 fidelity
games and 8,192 pairs. Prediction: under 20 differing sets in the 1,000 games; paired 0.00 +- 0.02 luck-adjusted, within 1 SE of 0.
08:52 Fringe result: e_u16.cs (51.89 MB) answers and f_u16.cs (30.31 MB, 6,779,269 boards) gives values only, 82.20 MB together. Check mode gives the
same bytes as flag off. Same set on 58,227 of 58,323 (99.84%); another set 96 (narrower 92, wider 4); the store advises and uni8q not 1 (was 8),
uni8q advises and the store not 0 (was 1). Paired, the same 8,192 games: -0.01 +- 0.02 luck-adjusted, plain -0.04 +- 0.03. Prediction (under
20 differing sets, 0 within 1 SE): the play part held, the set part failed. The fringe closed the k3 boards but not the 92 narrower sets.
Margins (luck_cs7 md5 eecd84c3, csmdump with values): all 92 dropped moves have every child found, and best - v is 0.000200 to 0.000212
against eps 0.0002. So they are ties at the eps edge, where solve A's value grid and uni8q's differ by under one u16 step (1.53e-5).
Test: G2048_CSEPS=0.000216 (eps + one u16 step; luck_cs8 md5 c267daf2, patch_cseps.py). Prediction: the 92 close, under 15 new wider sets,
paired 0.00 +- 0.02.
08:54 G2048_CSEPS=0.000216 (fringe store): narrower sets 0, wider 176; the played move is in the store's set on all 60,863 held boards. Paired,
the same 8,192 games: -0.03 +- 0.03 luck-adjusted, plain -0.07 +- 0.05. Prediction (under 15 wider sets) failed. The margins lie on both
sides of eps, so a wider tolerance trades narrower sets for wider ones, and the search then plays moves uni8q forbids. Kept off. Best store:
uni8q's own eps with the fringe, -0.01 +- 0.02 luck-adjusted, -0.04 +- 0.03 plain, 99.84% equal sets, 82.20 MB, against uni8q's 21 GB.
What is left is ties at the eps edge between two value grids (solve A and uni8q's). Exact equality needs uni8q's own stored values for the
cut and fringe boards in place of solve A's.
09:09 Merged into the repo (not committed): patch_fringe.py (G2048_CSFRINGE, ChainStore::moves2x), patch_dumpv.py (csmdump values),
patch_cseps.py (G2048_CSEPS, off by default) on src/bin/luck.rs (93e56b0d -> 4ae79f69) and src/chainstore.rs (a8b1de8b -> 48966865); backups
speed/adv/*.before_merge2. Repo build luck_v28c (md5 7fbad064) against luck_v26, 64 games from empty: live conf same out, player_f512.conf same
out and trace, player_f512l0.conf same out. Flags on (seed 76, 2,353 games): argmax u12 the same bytes as luck_cs3, mask 1 u16 as luck_cs4,
mask 1 with the fringe as luck_cs6; the repo chainstore builds the same a_u16.cs. runs/player.conf unchanged (BIN luck_v26).
09:15 uni8q holds no values (masks only; repr_probeu keeps its values in memory). Data's finding: blku's mask rule tests afterstate means rounded to
the u16 grid (pass_a_s stores T::of, pass_v compares decoded codes), and the store compared the unrounded mean; on data's 10 dumped boards the
rounded margin is 0.000198 (13 steps) against eps 0.0002 (13.1 steps). G2048_CSMASK=3 (luck_cs9 md5 3723efd2, patch_mask3.py): mask 1 on that
grid. Prediction: equal sets on every held board, or a handful flipped by the f32 summation order; play mode gives the flag-off bytes or nearly.
09:17 G2048_CSMASK=3 result (e_u16 + fringe, 82.20 MB). Check mode on the 1,000 games: same bytes as flag off. Sets equal on 58,315 of 58,323 boards
where both advise (99.986%); the 8 others are one-step edges: the store's margin is 14 u16 steps where uni8q's is 13 (6 boards) or 13 where
uni8q's is 14 (2), about 3 positions under symmetry. No other kind of difference (uni8q advises and the store not 0, the reverse 0). Play mode
on the 1,000 games: 1 game differs from flag off. Paired, the same 8,192 games: 8,190 out lines identical; -0.00 +- 0.00 luck-adjusted, plain
+0.00 +- 0.00. The prediction held. The one-step edges are the f32 summation order or a one-step code difference between solve A and uni8q's
own solve. So an 82 MB store plays as uni8q's 21 GB table on these games.
09:33 Store in the live player (coordinator 09:25). G2048_CSALONE=1 (patch_alone.py, repo luck.rs 0d48cbbf, luck_v30c md5 298b11e8): the store
stands in for uni8q when uni8q is not loaded (PLAYER_DROP=uni8q). It sits before st11k, takes eps from G2048_CSEPS (0.0002) and vmin 0, and a
board it does not hold or does not advise on asks st11k onward. uni8q's layers all lie in 32512 to 32848 (smin 32512, at most 161 layers of 2,
scap 32848), the store's window. Memory fact first: the live player with uni8q peaks at 1.51 GB (RssAnon 1.39 GB, RssFile 105 MB; k_live_v26.log),
because uni8q's 27 GB on disk is read on demand. Dropping it frees almost no resident memory, and the store adds about 82 MB.
Predictions: from-empty identity (live conf, 2,000 games, seed 20261125, two arms side by side, same declaration): at least 1,994 out lines
identical; store arm RssAnon about +80 MB; time per game within 3% of the uni8q arm.
10:11 Identity from empty, first result: the standalone arm (uni8q dropped) differs from the uni8q arm in 64 of the first 250 games (moves or
score). Cause: uni8q is the last stage from 31744 (runs/player.conf; its lowest families start at chain sum 31744), but the store covers only
32512 to 32848 (data's cut, Lean's level-0 window). The pool tests start at 32512 and never saw 31744 to 32511. Standalone arm stopped. A
standalone store needs a cut from 31744. Now: hybrid arm h (the store answers in 32512..32848, uni8q stays loaded and advises below), the same
chunks against the uni8q arm. Prediction: at least 1,996 of 2,000 out lines identical.
10:54 uni6x mask store (coordinator via data). G2048_MSTORE=PATH:I (luck_cs11/12, patch_mstore.py): a mask store (chainstore --code m4: 4-bit
mask, 28-bit fingerprint, 4.48 bytes a board) in the place of the I-th table's advice; k = least fsym(b, s); a move on b is allowed when its
afterstate turned by s equals an allowed move's afterstate on k (UMask::advise's matching); not held: no advice. chainstore maskbuild OUT FILE
reads data's 9-byte records (patch_maskbuild.py). Self test (64 games from empty, live conf, uni6x = table 3): a store built from uni6x's own
dumped masks (22,515 advised boards, 19,999 canonical) gives 22,515 equal sets and 0 of every other kind in check mode; play mode gives uni6x's
bytes. Data's cut A (57 arrivals at 30720): 164,826,588 boards at 99.99% (738 MB), 102,572,878 at 99.9% (460 MB). Test from data's holdout
arrivals (5,634 boards, live conf, 8,192 games as seeds 75 + 76 in 250-game chunks): check 9999 (= the flag-off out, and its coverage), play
9999, play 999, check 999 on 1,000 games. Predictions: 9999 equal sets 100% where both advise, store-only 0 or 1, not held about 0.04 a game;
play 9999 at least 99% of out lines identical, paired 0.00 +- 0.02; 999 not held about 0.4 a game, play 999 paired -0.05 +- 0.05.
11:20 Identity from empty, hybrid (luck_v30c, live conf, 2,000 games of seed 20261125 in 250-game chunks with --first): the store (e_u16 + f_u16,
G2048_CSMASK=3) answers in 32512..32848, uni8q advises below. 1,999 of 2,000 out lines identical to the uni8q arm; both 75.97 +- 0.72%
luck-adjusted, 76.55 +- 0.95% plain (the one other game kept its result). The store gave its own set on 104,313 boards (52 a game), held
108,886 of 129,447 asked. Prediction (at least 1,996) held. Memory per process (chunk peaks): uni8q arm VmHWM 1.74 to 1.78 GB, RssAnon 1.64
to 1.66 GB; hybrid 1.83 to 1.87 GB, RssAnon 1.71 to 1.74 GB (+80 MB, the two store files). Speed: 250-game chunks 300 to 530 s in both arms,
set by the machine's load, not by the arm (side by side: 500 s against 484 s, 493 s against 488 s).
uni6x mask store, check mode from data's holdout arrivals (5,634 boards, live conf): 99.99% cut (737 MB) on 8,192 games: the same set on all
3,372,228 held advised boards, 0 other sets, 0 store-only advice, 6,479 advised boards not held (0.79 a game, real-play coverage 99.81%).
99.9% cut (459 MB) on 1,000 games: the same set on all 408,163 held, 0 other, 0 store-only, 1,538 not held (1.54 a game, 99.62%).
Data predicted 0.04 and 0.4 a game. The coverage is the only gap.
11:34 uni6x mask store, play from data's holdout arrivals, the same 8,192 games against uni6x (the check run's out, 80.93%): 99.99% cut (737 MB)
8,052 out lines identical (98.29%), +0.01 +- 0.06 luck-adjusted, plain +0.05 +- 0.06; 99.9% cut (459 MB) 7,968 identical (97.27%), +0.05 +-
0.06, plain +0.09 +- 0.07. Both within 1 SE of 0. Every line that differs comes from a board the cut does not hold (0.79 and 1.54 a game):
there the search picks among all legal moves. Predictions: play 9999 at least 99% identical failed (98.3%), the paired parts held. More
arrivals in the cut would close the coverage gap. Files: speed/adv/u6m_9999.cs, u6m_999.cs, u6_c9999.out, u6_p9999.out, u6_p999.out.
11:53 Merged into the repo (not committed): patch_mstore.py and patch_maskbuild.py on src/bin/luck.rs (0d48cbbf -> 7ebff56c), src/chainstore.rs
(48966865 -> a4c0aaa2), src/bin/chainstore.rs (40be75a4 -> f0e26ee6); earlier merges today: patch_mask3.py (5c342d4c) and patch_alone.py
(0d48cbbf). Repo build luck_v31c (md5 ae60e19f) against luck_v26, 64 games from empty: live conf same out, player_f512.conf same out and trace,
player_f512l0.conf same out; G2048_MSTORE play with the dumped uni6x store gives uni6x's bytes. runs/player.conf unchanged (BIN luck_v26).
14:38 Both mask stores from empty (coordinator via data). Data's uni8q cut C (557 arrivals at 31744, the whole stage from 31744, uni8q's own masks):
u8m_C9999.cs 81,311,178 boards, 363.6 MB; u8m_Call.cs 151,865,885 boards, 679.0 MB (maskbuild). G2048_MSTORE now takes a list (luck_cs13 md5
353ee64f, patch_mstore2.py): u8m_Call at table 1 (uni8q) and u6m_9999 at table 3 (uni6x), 1.42 GB of stores. Test: live conf, seed 20261125,
the same 250-game chunks as the identity arms (flag off = id_u_cK.out): check mode on 500 games (coverage of both in real play), play on 2,000.
Predictions: uni8q not held about 0.6 a game, uni6x about 0.8; play at least 96% of out lines identical, paired 0.0 +- 0.2.
15:04 Two stores from empty, first counts. Check mode (500 games, the table's advice played): flag-off bytes on both chunks. uni8q store:
184,086 asks with the same set, 0 another set, 283 boards the table advises and the store does not hold (0.57 a game, 0.15%). uni6x store:
201,967 same set, 0 another set, 391 not held (0.78 a game, 0.19%). Predictions held (0.6 and 0.8). Play, chunks 0 to 500: 37 of 750 out
lines differ, but only 7 games are played differently (win, moves or score); the other 30 lines differ only in the late luck columns
(fields 35, 36 and 68, 69). The changed games: one loss to a win, five wins to losses, one loss with other moves. Next: luck_cs14 with
G2048_MSMISS=1 (patch_msmiss.py, crate only) prints each real-play miss (table, game, move, board, key, the table's set) on the 500 check
games, for data's cut. Prediction: flag-off bytes again, about 674 miss lines, and each changed game has at least one.
15:33 Two stores from empty, play, 2,000 games (luck_cs13, u8m_Call at table 1, u6m_9999 at table 3, uni8q and uni6x not asked): 87 of 2,000
out lines differ (95.65% identical, prediction 96% failed by a little); 64 of them differ only in the late luck columns, so 23 games are
played differently (98.85% identical play): 11 wins to losses, 4 losses to wins, 8 the same result. Paired against the uni8q + uni6x arm
(id_u_all.out): -0.26 +- 0.17 luck-adjusted, -0.35 +- 0.19 plain (prediction 0.0 +- 0.2: inside 1.6 SE, but the sign count 11 to 4 and the
mechanism point the same way: a miss only removes exact advice). Memory per client: VmHWM 3.19 GB, RssAnon 2.97 to 2.99 GB (the uni8q arm
1.64 GB, so the two stores add 1.33 GB resident); chunk times 311 to 505 s for 250 games, the same range as the flag-off arm.
The repo build of patch_mstore2 (luck_v32c, md5 d15f0220): same out on the live conf, player_f512.conf (and trace), player_f512l0.conf;
the dumped uni6x store gives uni6x's bytes. Its two-store part was killed at the job's 3 GB cap (my declaration, the run peaks at 3.19 GB);
resubmitted at 5 GB (chk32b.sh), the miss run too.
15:55 Luck columns: the 64 lines with the same moves, score and result differ only in late luck columns because the luck reads
s.state_vp with pruning, whose values depend on the search path that first filled the cache; a miss that keeps the move can still
change that path. Study of the 23 changed games (coordinator): luck_cs14 = crate + patch_msmiss.py + patch_msplay.py. In play mode
G2048_MSMISS=1 records each store miss where the table would advise, and after the move prints "msplay TABLE GAME MOVE SUM BOARD MASK INSET".
Held boards gave the table's own set on all 386,053 check asks, so the first INSET 0 of a game is its first differing move. Run on all
2,000 games (msplay.sh, two card clients). Predictions: out bytes equal to the play arm on every chunk; about 2,700 msplay lines; every
one of the 23 games has an INSET 0 line; the 64 luck-only lines keep their moves, so their misses are all INSET 1; the 1,913 identical
lines may have INSET 1 misses too. Card: every base of runs/sched/basegen.list was in the
catalog (the filler's exit 0 at 14:36); eight seeds from empty appended (30018 to 30025, 500 each), filler resubmitted (value 20).
speed_1125_150218 = chk32.sh killed at my 3 GB declaration in its two-store part; rerun at 5 GB (chk32b): same bytes as luck_cs13.
17:25 Where the -7 comes from (coordinator's study). Traces of both arms on all 2,000 games (trarm.sh: luck_cs14, the reference arm gives
id_u's bytes and the store arm fe_play's bytes on all 8 chunks; trcmp.py, mscount.py). 1,913 games have the same trace. The other 87 (the 87
differing lines: the 64 "luck only" lines are real move changes too, their games just end with the same move count and score) each first
differ on a board the store does not hold, and in all 87 the reference move is in the table's set. No game first differs on a held board,
and no eps-edge case exists (held boards gave the table's own set on all 386,053 check asks). By store: uni8q (u8m_Call) 52 games, 4 wins to
losses and 1 loss to a win (-3); uni6x (u6m_9999) 35 games, 7 to losses and 3 to wins (-4). Stage of the first differing move: uni8q 15 on
the 31744 arrival board itself, 32 more within 16 of tile sum above it, 2 more under 32512, 3 at 32512 or above; uni6x 4 within 16 of
30720, 28 more within 256, 3 further up. The store arm's move there: uni8q 31 outside the set and 21 inside it but another member (sets of
2 or more, where the next sources choose); uni6x 35 outside. So the -7 is arrivals the cuts did not sample: uni8q's cut C used 557 of
5,567 arrivals at 31744, uni6x's 57 of 569 at 30720; data's cuts D (all of them) are the fix.
Free and costly misses (coordinator's Syzygy note, exact on each game's shared prefix): uni8q store 849 misses, 797 free (the same move as
the reference), 52 costly (6.1%); one allowed move 803 (31 costly, 3.9%), two or more 45 (21 costly, 47%). uni6x store 268 misses, 233 free,
35 costly (13.1%); one allowed move 130 (33 costly, 25%), two or more 138 (2 costly). 996 more uni6x misses fall on moves where uni8q's
store also missed (the reference played uni8q's set there). After a game's first difference (the store player's own path, INSET reading):
uni8q 169 misses, 29 outside; uni6x 1,552, 250 outside. Reference logs, all 2,000 games, searched moves with advice where the search's best
is outside the set: uni8q 26,670 of 724,997 (3.68%), uni6x 5,767 of 787,176 (0.73%); 2,160,085 forced moves (one allowed move, no search)
over all tables. Reading for a residual store: the costly share is 4 to 13% of misses in real play, but on forced boards the search often
disagrees (25% for uni6x), and "free" needs the same move, not only a move in the set (21 of uni8q's 52 were inside it). The share over the
closure itself is not measured; it needs the free pipeline run on the closure boards (or a sample), with a margin, because the pruned search
can flip near ties. Prediction check: "every changed game has an out-of-set miss" held for 66 of 87 (21 in-set changes). Dead: msplay.sh's
"out of the set" count read the MASK column (always 0), fixed in the readers; the msplay runs were stopped for the trace runs.
18:52 u8m_CD (data: Call + D, 151,958,295 boards, 92,410 more than Call: the 31744 arrivals and their first neighbours) at table 1 alone,
the real uni6x at 3 (cdrun.sh, luck_cs14): maskbuild, then check mode on 500 games and play on 2,000 from empty, seed 20261125, against
the uni8q + uni6x arm. Predictions: check mode gives the flag-off bytes, uni8q not held about 0.2 a game (from 0.57); play: about 20 of
2,000 games differ (CD holds 32 of the 52 uni8q first differences), paired 0.0 +- 0.15.
20:15 u8m_CD from empty (coordinator's read): 12 of 2,000 lines differ, 1,533 wins against 1,531, paired +0.06 +- 0.05 luck-adjusted,
+0.10 +- 0.07 plain; check mode on 500 games: flag-off bytes, uni8q store not held 92 times (0.18 a game; prediction 0.2 held), the same
set on all 184,277 held asks. Prediction of about 20 differing games: 12. Live-conf arm (coordinator's order): runs/player_u8cd.conf =
runs/player.conf with BIN luck_v32 (M/bin, the repo build d15f0220) and G2048_MSTORE=M/mstore/u8m_CD.cs:1 (a guard that table 1 is
uni8q); runs/player.conf unchanged. Test: u8arm.sh, 2,000 games from empty, seed 20261125, chunks of 250, against the live conf (id_u).
Prediction: the same bytes as the cdrun play arm on every chunk (luck_cs14 = luck_v32 + the msmiss prints, off), so 12 of 2,000 differ
and the same paired read.
21:23 Board-list mode (coordinator's D1 order, data's uni6x residual store): G2048_BLIST=I with --pool (patch_blist.py, crate, luck_cs15):
each pool board is one game of one move, table I gives no advice, the live pipeline chooses, and a line "blist GAME BOARD MOVE MASK INSET SRC
TABLE" is printed (MASK table I's own set, SRC the --srclog code); the game ends there. Exactness test bl600.sh: the first 600 unshadowed
table-3 msplay lines (502 INSET 1, 98 INSET 0) under the msplay arm's setup (u8m_Call at table 1). Prediction: INSET equal on at least 590
of 600 (a board decided with a cold search cache can flip near a tie; in game the cache held the earlier moves' entries).
21:28 bl600 (luck_cs15): 597 of 600 boards answered, INSET equal on all 597 (499 INSET 1; sources: search 446, frames 151); 4 s for the run.
The 3 boards without a line (games 134, 146, 171 of the list, all from msplay game 7 at tile sums 31096 to 31362) end the game before the
print: the search returned no move (choose_v None, the loss exit). Alone (a pool of 3) all 3 get their move, INSET 1 as expected, live
and with G2048_LEV=0. So 600 deep searches in flight at once leave a few roots without a move; not the mode. patch_blist2.py: such a
board gets a line with MOVE 9 and SRC 10, and the driver plays it again in a small pool. Merged into the repo (not committed):
patch_msmiss, patch_msplay, patch_blist, patch_blist2 on src/bin/luck.rs (8f90b958 -> 4a9b272d, equal to the crate). Checks of luck_v33c
(chk33.sh): luck_v26's bytes on the live, f512 (and trace) and f512l0 confs; uni6x's bytes with the dumped store; luck_cs13's bytes with
both stores; bl600 lines equal to luck_cs15. Side check (lossck.sh): do lost games of the live player end on a board with a legal move?
One chunk of 250 games from empty with traces. Prediction: 0 such games (250 games in flight did not show it in the paired runs).

21:50 (architecture agent) loss check (lossck.sh, luck_v26 live conf, 250 games of seed 20261125 chunk 0 with traces): same bytes as
id_u_c0.out, 65 lost games, 0 of them end on a board with a legal move. The loss exit of choose_v (no move on a live board under
about 600 deep searches in flight, seen in blist) does not reach normal play at this load.
21:50 G2048_U6LOG=DIR[:I] in the repo luck (patch_u6log.py, luck.rs 3c5cc3df): every played board that --umask table I (default 3,
uni6x) can locate is a 16-byte record (u64 board, u8 the table's mask, u8 the move played, u8 the srclog source, u8 the table that
gave the move, u32 the game), appended at game end to DIR/u6_SEED_FIRST_PID.bin. Empty value: off. Not with --arms.
Prediction for chk34.sh (64 games seed 81): out and trace equal luck_v26 with the flag off and on, live and f512; every record
matches the traced board and afterstate; time within 3% (one advise and one locate a move).
22:04 (architecture agent) chk34 passed 6 of 6 as predicted: luck_v34c (luck.rs 3c5cc3df, md5 29534ccb) gives luck_v26's out with
G2048_U6LOG off and on (live 86 s and 83 s for 64 games), the same trace, the same out under player_f512.conf, and the live and f512
logs hold the same records. 49,507 records from 58 of the 64 games (854 a game, 13.7 KB a game): 2,058 located without an entry,
the move in the uni6x set on 98.27% of the rest; tile sums 30668 to 32826. Installed as bin/luck_v34.
22:04 u6fill.sh (u6log/u6fill.sh), a card filler at value 20 that yields: the live conf from empty on seeds 41001 to 41040 (unused by
any base or headline), chunks of 250 games, out in u6log/out/e<SEED>_c<K>.out, records in u6log/rec/e<SEED>_c<K>/ (a chunk's dir
is named only when the chunk is complete). It waits for a core at 22:04 (all 8 given out).
22:04 free12 advisor (patch_f12.py, luck.rs f0338185, luck_v35c md5 12380d88): G2048_F12=STORE[:HI] plays the free12 store's move on a
board with the walls 16384 8192 4096 2048 (one 2048), before tablebases, envelope, frames, tables and search. The key is the masked
key of repr_freesolve3 (cells of 2048 and up to 15, least of 8 turns); stored bits in that turn's frame, or ranks with G2048_F12RANK=1.
22:12 (architecture agent) free12 rank rule fixed to data's (ranks over the distinct afterstate keys, ascending), floor 30742,
G2048_F12DUMP; luck.rs d55db908, luck_v35c md5 f151bb45. Store: chainstore maskbuild of f12pol_r0.bin's best byte into
M/mstore/f12_r0_best.cs (46,855,905 keys). Prediction for f12ref.sh: 994 of 994 rows held with the same key, the dumped mask equal
to best_dirs on 994, the played move inside best_dirs on 994. Prediction for f12pair.sh (562 roots x 4 = 2,248 games, seed 61125,
luck_v35c flag off equal to luck_v26 first): base about 81% (data's real 0.810). F2 (free12 under 31744, over uni6x and st11k there)
+0.5 to +1.5 points paired, luck-adjusted. F1 smaller than F2, because from 31744 the round-0 moves near the floor (V_L 0 on every
move, best = the kept f94 move) replace uni8q's exact last stage. Store hits: about 68% of free12-band decisions (data's closure test).
22:14 (architecture agent) store f12_r0_best.cs: 46,855,905 keys, 209,493,444 bytes (4.471 a key), built in 14.3 s at 1.5 GB peak
(md5 b3808218). f12ref.sh as predicted: of data's 994 reference rows (8 turns in rotation), 994 held with the same key, the dumped
mask equal to best_dirs on 994, the played move inside best_dirs (src 1, table 7) on 994. f12pair.sh is running (job speed_1125_221327_1615015).
22:26 (architecture agent) f12pair base arm: 81.35 +- 0.63% luck-adjusted (81.41% plain) on the 2,248 games, 217 s. F1 was killed twice
at the job cap (6 GB, then 8 GB within 26 s): loading the store costs a transient 2.1 GB (VmHWM 3.65 GB against 1.54 GB for the base
on 256 roots, RSS after the load 1.6 GB). FLIGHT 512 does not change it. Rerun at a 10 GB cap. Early signal on 256 roots: F1 73.21%
luck-adjusted against the base's 80.80% (plain 75.78 against 82.42). Store hits 227,695 of 229,148 free12-wall boards (99.4%).
Data's two 2^-25 round-0 stores (34,627,086 keys each, 154.8 MB): f12_b25L_best.cs (cut states 0) and f12_b25B_best.cs (cut states
at our real stage win rate). f12run2.sh: their reference rows, then arms F1 F2 L1 B1 L2 B2 (1: everywhere, 2: under 31744).
Prediction: F1 below the base by 4 to 8 points (the 256-root signal; from 31744 the round-0 moves replace uni8q). F2 between the base
and F1. B above L in both modes, because the cut states keep their real value, so the moves next to the floor stop aiming at 0.
22:27 (architecture agent) the F arms run at FLIGHT 256 (/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/speed/adv/player_f256.conf, a sed copy of runs/player.conf): a forced store move skips the root search, so a game's T1 table is not emptied for hundreds of moves and memory grows with the games in flight. FLIGHT never changes a byte (ct6a).
22:37 (architecture agent) free12 in play, paired reads (luckpair.py against the base arm, 2,248 games from data's 562 roots x 4, seed
61125, luck_v35c, live conf; the store arms at FLIGHT 256, same bytes): base 81.35 +- 0.63% luck-adjusted.
  F1 r0 (2^-26) everywhere      -9.39 +- 0.89 (plain -9.39 +- 1.16)   store held 99.6% of 1,996,467 free12-wall boards
  F2 r0 under 31744             -1.81 +- 0.55 (plain -1.60 +- 0.65)   held 99.5% of 1,006,091
  L1 b25 L everywhere           -8.23 +- 0.88 (plain -7.61 +- 1.14)
  B1 b25 B everywhere          -38.63 +- 1.07 (plain -38.66 +- 1.27)   held 97.8%
  L2 b25 L under 31744          -2.38 +- 0.56 (plain -2.27 +- 0.66)
  B2 b25 B under 31744          -5.36 +- 0.64 (plain -5.29 +- 0.73)
  B against L: everywhere -29.82 +- 0.80, under 31744 -3.00 +- 0.67.
The prediction was wrong on F2 (predicted +0.5 to +1.5, measured -1.81) and on B (predicted above L, measured below in both modes).
F1 met the direction (predicted -4 to -8, measured -9.39). DEAD (as policies in play): round-0 free12 stores, 2^-26 and 2^-25, in both
bands. They are one improvement step over f94 1-ply greedy, and in play they replace a 4- to 6-ply search with tables (data's read).
From 31744 they also replace uni8q, and their win (a second 2048) ignores the cascade. B's cut-state value (the stage's mean win rate)
pulls the policy toward states the reach cut as improbable, which are not average states. The next store is data's policy iteration
from the live player's own moves (G2048_BLIST=I:live, luck.rs 52839a24 with another agent's tie-break code, off by default).
22:45 (architecture agent) chk36 (luck_v36c, md5 d4bfb9d2, repo luck.rs 52839a24): live 64 games seed 81 equal to luck_v26; bl600
with G2048_BLIST=3 equal to luck_v33c on 600 of 600 lines; G2048_BLIST=3:live against BLIST=0 (sq8y idle under 32640) the same move,
source and table on 565 of 565 boards. A blist line can sit inside a progress line of stderr (5 of 600 at first look): read them with
grep -o. Live board-list mode: 100,000 boards of data's pool0_000 in 8 s (0.08 ms a board), 0 without a move, VmHWM 1.45 GB; sources
search 43.3%, uni6x forced 27.2%, uni6x agreed 25.6%, envelope 3.7%, uni6x changed 0.3%. Prediction for blpi.sh (48.0M boards in
24 files): about 3 to 4 card-minutes a file, 1.5 card-hours in all, MOVE 9 only on dead boards.
00:08 (architecture agent) blpi batch 0 done: data's 24 pools (47,970,995 free12-reach boards, 30742 to 31743) under the live conf with
uni6x active (G2048_BLIST=3:live, luck_v36c, FLIGHT 256) into opt3/f12pi/blist0_NNN.txt, 23:16 to 00:06 on the card (72 to 163 s a
2M file, VmHWM 2.5 GB, 642 MiB of the card). 464,203 MOVE 9 lines, all dead boards; no live board was left without a move. The
prediction (3 to 4 min a file, 1.5 card-hours) was high: 50 minutes in all. Disk: 9.8 GB of my closed data freed on / (old stores of
the two-store study, CUT/OFF srclogs and traces, profiles, old builds) and 0.52 GB on the data disk (the dead free12 stores).

01:28 (architecture agent) the st12i_c0.99 play arm (the coordinator 2026-11-26: Lean re-solved st12i with list exits worth 0.99,
/mnt/steamlibrary/g2048math/lean_exits/st12i_c0.99, 7.0 GB, the layout of blk/st12i; it widens the allowed set on 184.4 visits a
game near the list edge and admits an exit on 0.05). Arm: runs/player_st12c99.conf = player.conf with the UMASK st12i entry swapped
to lean_exits/st12i_c0.99 (its base name has no M/blkz copy, so the blkz loop leaves it) and BIN luck_v34 (luck_v26 bytes, chk34)
for G2048_U6LOG=DIR:5 records. Pool own26880 (st12i plays from 26880), seed 1, the cached control a81d905e0877.
Prediction for the byte check (speed/adv/st12chk.sh, 250 games): every game equals the control or leaves it first on a board st12i
locates, where the two masks differ and the live move gives the control's next board; out lines equal on the equal games; most
games (over 80%) leave the control, because 184 widened visits a game give the search other choices. Moves changed a game (the live
player plays another move on the arm's own st12i boards): 10 to 40. Prediction for the paired test (2,000 pairs, 4 looks): +0.1
points luck-adjusted, inside 2 se (se about 0.3 to 0.4), so no run from empty. Exits are worth 0.99 but the arm admits one on 0.05
visits a game; the widened sets only let the search pick among moves Lean proved near-equal.

01:32 (architecture agent) blpi batch 1 done: data's 13 pools (24,241,675 boards) into opt3/f12pi/blist1_NNN.txt, 00:58 to
01:31 on the card (121 to 234 s a 2M file, VmHWM 2.5 GB). 385,619 MOVE 9 lines, all dead boards.

01:53 (architecture agent) st12i_c0.99 byte check passed (speed/adv/st12chk.sh, then st12chk4.py and st12moves.py; 250 games from
own26880 seed 1 against the cached control's --tracex trace, luck_v34 with G2048_U6LOG records of table 5, the live masks from the
board-list mode). 0 games equal the control. 249 leave it first on an st12i board where the two masks differ: the control plays a
move of the live set and the arm a move of the c0.99 set outside the live set. 1 leaves it on an st12i board where the live table has
no entry and c0.99 has one. None leaves it anywhere else. The first reading (3 games "elsewhere", no move fitting the control) was my
parse: the control trace is a --tracex trace, boards on the even entries. On the arm's own games: 805 st12i visits a game, the c0.99
set differs on 186.8 (the coordinator: 184.4), c0.99 has an entry where live has none on 0.68, and the arm plays a move outside the
live set on 23.89 a game (23.71 of them chosen by st12i), in all 250 games. Prediction 10 to 40 moves: inside. Over 80% of games
leaving the control: right (all). Memory VmHWM 1.6 GB. 250 games: 73.30 +- 2.37% luck-adjusted (no pairing read from a byte check).

02:01 (architecture agent) st12i_c0.99 paired test, stopped after look 2 (the read is clear): 1,000 pairs from own26880 seed 1,
-5.40 +- 0.61 points luck-adjusted (treatment 74.53%, control 79.93%), -6.40 +- 0.86 plain, 78 games with another outcome, z -8.88.
Look 1 (500): -5.17 +- 0.86. The prediction (+0.1, flat) was wrong by 5.5 points. DEAD as a whole table. No run from empty.
Where it loses (first 500 pairs): 35 games flip to a loss, 4 to a win; the extra losses end at tile sums 27648 to 29695 (arm 43 losses
there, control 5), inside st12i's own stage. On the byte check's 250 arm games the c0.99 set is wider than the live set on 183.8
visits a game, narrower on 0.04, disjoint on 0.54 (sums 27358 to 28698, median 28622, mirrored pairs such as live {right} c0.99
{left}), and one of the two is empty on 2.46. Games with a disjoint visit won 42 of 74 (57%), games without won 135 of 176 (77%).
In the lost games the last move outside the live set is most often the last st12i visit, with disjoint sets, a few moves before the
end: an exit valued 0.99 by the solve that loses at once. Next (my call): luck_v37c, G2048_UMALT=5:c0.99:wide|rest, splits the
table into the widened sets (c0.99 where it holds all of the live set) and the rest (exits, new entries, removed entries), each
paired from own26880, to find which part loses and keep the part that does not.
Prediction for the split (2,000 pairs each from own26880 seed 1, runs/player_st12alt.conf with luck_v37c): the rest arm (0.54
disjoint, 2.46 one-empty and 0.04 narrower visits a game) carries most of the loss, -4 +- 1 points; the wide arm (183.8 widened
visits a game, the arm leaves the live set on about 23 of them) -1 to +0.5. If the wide arm is not negative it is a keep candidate.
02:06 (architecture agent) chk37 passed 3 of 3: luck_v37c (repo luck.rs d9018da1 = 5e59d790 plus patch_umalt.py, md5
0087ac3a) gives luck_v26's out with G2048_UMALT off and with UMALT=5:blkz/st12i:rest (the live table against itself), and with
UMALT=5:lean_exits/st12i_c0.99:all the same out as the st12i_c0.99 arm conf on 250 games of own26880. The split arms go to the card.

02:09 (architecture agent) st12i_c0.99 split, wide arm (G2048_UMALT=5:c0.99:wide: c0.99's set only where it holds all of
the live set), stopped after look 2: 1,000 pairs from own26880 seed 1, -1.47 +- 0.32 luck-adjusted (78.46% against 79.93%), -1.70 +-
0.59 plain, 35 games with another outcome, z -4.62. Look 1 (500): -1.35 +- 0.46. Prediction -1 to +0.5: at the low end and below it.
DEAD: the widened sets lose too, so the c0.99 solve is off on the moves it calls near-equal, not only on the exits.

02:14 (architecture agent) st12i_c0.99 split, rest arm (G2048_UMALT=5:c0.99:rest: c0.99's set where it does not hold all of
the live set, that is the disjoint, narrower and one-empty visits, about 3 a game), stopped after look 2: 1,000 pairs from own26880
seed 1, -2.52 +- 0.47 luck-adjusted (77.41% against 79.93%), -2.70 +- 0.60 plain, 37 games with another outcome, z -5.42. Look 1:
-2.51 +- 0.67. Prediction -4 +- 1: the rest loses less than predicted and the wide part more. The two parts add to -3.99 against
-5.40 for the whole table (the parts interact: a widened move leads into more exit boards). DEAD, both parts. The wide arm played
24.28 moves a game outside the live set (all chosen by st12i, 17,446 of 24,280 at sums 27648 to 28671); its 26 loss flips (9 to a
win) end at 27648 to 29695, a few to 50 st12i visits after its last such move. Reading: the solve values a list exit at 0.99 while
the real game wins about 0.80 from this stage, so every move that reaches an exit sooner looks optimal; c0.99 is wrong both where
it adds exits and where it widens sets. A re-solve with the exit worth the measured win rate (or the next table's value) is the
fix to test, not a part of c0.99.

03:14 (architecture agent, for the Lean agent's per-board exit re-solve of uni6x) x19x calibration on uni6x's window. Tool:
src/bin/archcal.rs (new, not committed; trace mode: every legal afterstate of the boards uni6x advises, with the exitvis census
classes; value mode: V of a board list). Records of the traced live games from empty (bases of seeds 1, 2, 3, 12,000 games, 11,278
reach the window 30720 to 31743): 17,959,205 afterstates, 29.6 s on 4 cores with the 5.9 GB load. P = V / (1,032,768 + S_w(y)),
S_w(y) = 425,984 - sum over tiles of v (log2 v - 1) (the WINK rule of kernels/td.cu; S_w median 46,100).
Played afterstates (all inside the list): mean P 0.615 against a real win of 0.816 (P - win -0.201); by band of P: under 0.5 -0.36,
0.5 to 0.6 -0.24 +- 0.004, 0.6 to 0.7 -0.19 +- 0.004 (games as clusters). The first played afterstate of each game: 0.595 against
0.802. P never reaches 0.70. x19x values its own 1-ply play, not the live player's. List-exit afterstates (4,539,362, played 2):
mean P 0.031, 0.58 under the played move on the same board. Real value of the exits: the live player from 4,000 exit afterstates
drawn over their occurrences, one new tile each (u6log/cal/exitpool.bin, cal2.sh): 26.52 +- 0.70% plain (26.65 adjusted). By tile
sum: 30720 0.387 +- 0.015, 30976 0.234, 31232 0.206, 31488 0.220. By x19x's P: under 0 0.210, 0 to 0.02 0.241, 0.02 to 0.05 0.286,
0.05 to 0.1 0.320, 0.1 to 0.2 0.306, over 0.2 (144 games) 0.569. So x19x is 0.20 low inside the list and 0.24 low on exits, and
ranks exits only weakly. An exit of uni6x is worth about 0.27 to the live player against 0.82 for the list's own move: the live
mask is right to keep exits out, and any re-solve must value exits near 0.2 to 0.4 by sum, not by x19x and not at 0.99.

03:25 (architecture agent) x19x plain values on the CPU (archcal value, 4 cores = 8 threads, cal3.sh), Lean's 17,942,116
canonical exit afterstates of uni6x at tile sum 30720: sorted by the full key 1.18 s (65.6 ns a board, wall); re-sorted by the centre
cells 5, 6, 9, 10: 0.47 s (26.2 ns a board), the same values permuted. Load: the 5.9 GB file is mapped, the run touches 0.8 GB
(RSS 811 MB), wall with the load 1.45 and 0.70 s with the pages warm. So the whole uni6x exit set (4.5e10) is about 20 minutes on 4
cores in centre order; the card (which cannot hold x19x beside the f94 server) is not needed. V quantiles of these exits: 1% -88,101,
10% -41,980, median 8,490, 90% 66,917, 99% 127,427 (P about 0.01 at the median).
03:29 (architecture agent) blpi batch 2 done: data's 6 pools (11,435,076 boards) into opt3/f12pi/blist2_NNN.txt, 03:13 to 03:29
(101 to 181 s a 2M file). 336,287 MOVE 9 lines, all dead boards.

03:32 (architecture agent) uni6x exit values by 64-wide band, for Lean's sums: re-solve: u6log/cal/bands64.txt ("LO HI V N SE").
Second pool (exitpool2, cal4a.sh and cal4b.sh): 13,215 exit afterstates, 400 a band from 30720 to 32848 drawn over the occurrences in
the 12,000 traced games (uni6x locates many boards above 31744, where uni8q advises first in play; 14.4M afterstates from 31744 to
32848), one new tile each, the live player one game each: 23.44 +- 0.37% plain. Merged with the first pool inside each band (17,215
games). The value falls from 0.468 at 30720 to about 0.22 from 31040 to 31679, 0.10 at 31680, 0.005 to 0.018 from 31808 to 31999,
0.04 to 0.30 from 32000 to 32639, 0.37 and 0.45 at 32640 and 32704, 0.915 at 32768. SE 0.004 to 0.025 a band (the last band, 32832,
15 games, se 0.064).

04:14 (architecture agent) the coordinator's stack of tonight's two small positives: runs/player_stack1.conf = player_u8cd.conf
(u8m_CD in uni8q's place, +0.06 +- 0.05 from empty) + G2048_ENVUM=1 (tech A's envelope veto, +0.09 +- 0.08 on 12,000 replays from
30720), BIN luck_v38 (md5 c41e4f4b, M/bin/luck_v38): the repo luck.rs with tech A's ENVUM (4a1c958f) plus patch_envms.py (de49b62f):
tech A's veto asked um.advise and refused G2048_MSTORE; it now asks uadv, the advice of the masked-table step (the store for table 1,
G2048_UMALT), and msadv and uadv move above the envelope step. Without a store and UMALT, uadv is um.advise: same bytes.
Prediction for chk38 (64 games from empty seed 81): ENVUM off gives luck_v26's out; ENVUM=1 on the live conf gives luck_ev2's out;
player_u8cd.conf with luck_v38 gives luck_v32's out. Prediction for the paired test (4,000 pairs from empty, seed 1, cached control,
4 looks): +0.15 +- 0.25 luck-adjusted (the two parts add if they act on different boards: u8cd on uni8q's boards from 31744, the
veto on envelope boards from 32512), so it most likely runs to the end without crossing the gain bound.
04:32 (architecture agent) chk38 passed 3 of 3 as predicted: luck_v38 with ENVUM off gives luck_v26's out; with ENVUM=1 on the live
conf luck_ev2's out (3,610 envelope moves asked, 135 vetoed, 2.11 a game, in both); player_u8cd.conf with luck_v38 gives luck_v32's out.
The stack conf on the same 64 games: 135 vetoes, the same out as live + ENVUM=1, not the same as u8cd alone. The paired test of the stack goes to the card.

05:00 (architecture agent) stack layer 3: data's free12 certified overrides (it3_certs.bin, 5,024 states, sums 30772 to 31742,
0.047 win points proven from the 30720 root against the 789-arrangement list) as M/mstore/f12_it3c.cs (22,704 bytes, md5 18611156);
runs/player_stack2.conf = player_stack1.conf + G2048_F12. Prediction for chk39 (64 games from empty seed 81, 250 from own26880 seed 1,
traces against player_stack1.conf): every game equals stack1 or leaves it first on a board the store forced; few forced boards (the
5,024 states are a sliver of the free12 reach). Data's batch 3 (5,707,136 boards) queued at value 40.
05:14 (architecture agent) chk39 passed as predicted: player_stack2.conf against player_stack1.conf, 64 games from empty seed 81:
62 equal, 2 leave stack1 first on a board the store forced, 0 elsewhere (3 forced moves of 51,476 free12-wall boards); 250 games from
own26880 seed 1: 243 equal, 7 leave it on a forced board, 0 elsewhere (7 forced moves of 223,689). About 0.03 to 0.05 forced moves a
game. Stack2's paired test from empty follows stack1's read.
05:33 (architecture agent) blpi batch 3 done: data's 3 pools (5,707,136 boards) into opt3/f12pi/blist3_NNN.txt by 05:33 (189 to 221 s
a 2M file). 310,526 MOVE 9 lines, all dead boards. The stack1 paired test lost chunk 1500 to a CUDA alloc error (card full: a tech job
held 1,312 MiB against 1,100 declared) and resumed from that chunk.
06:08 (architecture agent) stack1 paired test: look 2 read +0.22 +- 0.17 luck-adjusted (z +1.31 against 2.86), +0.05 +- 0.19 plain, 2,000
pairs. Chunk 2750 then lost its card server to a second "CUDA error 2 in alloc" (card at 7.1 of 8.2 GB; net_1126_050646 holds 1,312 MiB
against 1,150 declared). Resumed from chunk 2750 with runs/player_stack1_f256.conf: the same conf with FLIGHT=256 in place of 1024.
FLIGHT changes no byte (ct6a, 1,500 games of split28672 seed 51), and a client at 256 uses less card (about 584 MiB per client at 1024),
so --gpu 900 in place of 1132. The arm key is the same; chunks 0 to 2500 stay. Prediction for looks 3 and 4: the gain stays in
+0.0 to +0.3, no early stop (bound 2.34 at look 3, 2.02 at look 4), read at 4,000 pairs.
06:16 (architecture agent) data's late free11 window (coordinator 06:30): opt3/f11pi/pool0_000 to 015.bin, 31,344,722 boards (about 40%
free11 boards where st11k and the lower part of uni6x decide, the rest free12 boards without a live move). blpi.sh now takes PIDIR=f11pi.
G2048_BLIST=3:live keeps table 3 active (its mask is only shown) and switches no other table off, so every move is the live player's own
(luck_v36c, equal to luck_v26 on live play, chk36). Driver blpi_chain.sh: batch 0, touch blist0.done, then wait for data's pass A i
(opt3/f11pi_A$i.txt) and run pool i while pass A leaves 3M boards or more. Card order: the stack tests, tech A's s3veto arms, then
these batches (value 64, --gpu 700 = about 500 MiB held at FLIGHT 256 plus 200). Prediction: 35 to 60 card-minutes for batch 0
at 0.5 to 1M boards a card-minute, every board one line, MOVE 9 only on dead boards after the FLIGHT 32 retries.
06:19 (architecture agent) stack1 look 3 (3,000 pairs): +0.08 +- 0.15 luck-adjusted, +0.03 +- 0.15 plain, z +0.58 against 2.34, 21 games
with another outcome. Runs on to 4,000. The client holds 682 MiB at FLIGHT 256 (declared 900). Card: tech A's s3 arm
tech_1126_053641 holds 1,292 MiB against 1,100 declared (q.py set has no --gpu field, so I could not raise it); the card is at 7.75 of 8.19 GB.
The f11pi batch 0 started at value 64 ahead of tech A's waiting arms (the planner let the smaller job fit); I cancelled it after 54 s to keep
the coordinator's order (stack tests, tech A's s3veto arms, f11pi). Nothing was written. The chain restarts when tech A's second arm leaves
the queue. data's correction: the chain waits for "written as N pool files" and reads the count line "N boards without a live move".
Prediction for stack2 (player_stack2_f256.conf = stack1 + G2048_F12 free12 store, same key as player_stack2.conf, seed 2 from empty):
stack1's read plus 0.0 to +0.1 (chk39: 7 of 250 games leave stack1, all at boards the store forced), no early stop.
06:51 (architecture agent) stack1 READ (u8m_CD in place of uni8q + tech A's envelope veto G2048_ENVUM=1, luck_v38), from empty seed 1,
4,000 pairs against the live conf (cached control c_a81d905e0877_empty_4000_1): +0.10 +- 0.14 luck-adjusted (76.45% against 76.35%),
+0.03 +- 0.16 plain, z +0.74 against 2.02, full run, 41 games with another outcome. Inside my prediction (+0.0 to +0.3) and level with
the parts (u8cd +0.06 +- 0.05, the veto +0.09 +- 0.08 from 30720): a small positive, not a clear gain at 4,000 pairs. Kept under the
keep-positive rule. Looks: +0.32, +0.22, +0.08, +0.10. Stack2 (stack1 + free12 store) starts from empty seed 2.
07:45 (architecture agent) Lean's per-sum re-solve of uni6x landed (sq/lean_exits/uni6x_sb64, 22 GB, the bands64.txt exit values, 5,332 s).
Arm runs/player_u6sb64.conf: table 3 uni6x -> uni6x_sb64, BIN luck_v34, FLIGHT 256 (key c17fe3e9b2be). Lean's gates: the set changes on
5.16 visits a game (wider 4.996, narrower 0.146, disjoint 0.021), an exit opens on 0.003 visits a game (29 boards, games there win 0.148 live).
Job u6sb.sh: uchk (250 games from own26880 seed 1), then 1,000 games of the live player from the 29 admitted exit boards (cal6.py pool).
Predictions: uchk 250 games equal the control or leave it first at a uni6x board of differing masks, at most 1 or 2 cache cases; the
pool wins about 0.1 to 0.2 (Lean's 0.148 on those games) against a band value near 0.2 to 0.47 (sums 30720 to 31679), so the bands may
overvalue these exits, but at 0.003 visits a game it cannot move the win. Paired test from own26880 seed 1 after uchk: +0.0 to +0.2.
07:48 (architecture agent) stack2 look 1 (1,000 pairs from empty seed 2): -0.45 +- 0.38 luck-adjusted, -0.30 +- 0.39 plain, z -1.18, 15 games
with another outcome. Runs on.
07:48 Lean's request (the coordinator, after tech A's 6 st13c death boards): the band table of st13c list exits, the bands64.txt recipe.
st13cal.sh: archcal trace on blkz/st13c, 23552 to 25088, over the 12,000 traced live games from empty; up to 400 exit afterstates a
64-wide band (25 bands, the last one is the sum 25088 only), one new tile each; one live game each at FLIGHT 256 with a board trace.
V = st13c's stage success (a later board holds an 8192), W = the 32768 win. Out: u6log/cal/bands64_st13c.txt by rename. Card job at
value 62 after u6sb (63). Prediction: V 0.3 to 0.6 in the low bands, falling to 0.1 to 0.3 near 25088, W about 0.6 to 0.8 of V
(the 32768 win from a made 8192 at this stage is near the live 0.76).
08:20 (architecture agent) stack2 look 2 (2,000 pairs from empty seed 2): -0.05 +- 0.24 luck-adjusted, -0.15 +- 0.25 plain, z -0.21, 25 games with another outcome. Runs on to 4,000.
08:55 (architecture agent) stack2 look 3 (3,000 pairs from empty seed 2): +0.08 +- 0.19 luck-adjusted, +0.03 +- 0.20 plain, z +0.41, 37 games with another outcome. Runs on to 4,000.
08:59 (architecture agent) coordinator: tech A's s3veto read +0.17 +- 0.06 luck-adjusted, +0.21 +- 0.08 plain on 8,000 live-conf games from
16384 (G2048_S3VETO=0.15 G2048_DEATHVETOHI=31744, luck_s3 md5 d519eb6f7df4). Build stack3 = stack1 + s3veto, plus stack2's store if its
read stays at or above 0; run it from empty after stack2. The repo luck.rs (2a0328b7) holds my ENVUM-through-uadv patch and tech A's
S3VETO code, so luck_v40c is built from it (build_v40.sh, md5 of luck.rs checked after the build). Confs: runs/player_stack3.conf
(stack2_f256 + s3veto, key fed311c37b17) and runs/player_stack3n.conf (stack1_f256 + s3veto, key 3923d709ad40), BIN luck_v40.
chk40 predictions: luck_v40c gives luck_v26's out on the live conf, luck_v38's out on the stack1 and stack2 confs (64 games seed 81),
tech A's luck_s3 out on games 0 to 99 of its s3veto run (7 fires in 6 games), and both stack3 confs run with a few fires in 64 games.
09:01 (architecture agent) coordinator 09:25: st13cal (speed_1126_074811, every game to the end) cancelled while queued. st13cal2.sh in its place:
the same trace and pool, but V games stop at the first 8192 or at death (--goal 13:K, K = tiles of 8192 or more on the start board, 1
for the 16384), and only the first 50 of each band play to the end for W. Card value 71. Estimate: about 4M moves for the V games
(300 to 500 moves from the exit to an 8192) and 4.4M for 1,250 full games, at about 10k moves a second for one client: 20 to 35 card-minutes.
09:02 (architecture agent) luck_v40c built (md5 58771f74, repo luck.rs 2a0328b7 unchanged through the build, 52 s). chk40 queued at value 70.9, after st13cal2 (71).
09:06 (architecture agent) stack2 chunk 3250 lost its card server at 09:05:57 to a third "CUDA error 2 in alloc", this time at FLIGHT 256
(client 682 MiB of 900 declared, tech A's client 682, f94 server 5,726: 7.1 of 8.19 GB). No planner job took the card then (q jobs.json),
so a process outside the planner took about 1.1 GB. Resumed from chunk 3250 through speed/adv/pairretry.sh (pairtest again on a lost
chunk, 60 s pause, up to 6 tries). Chunks 0 to 3000 stay.
09:14 (architecture agent) st13cal2: trace 19,314,000 records over 11,664 games (classes: 13.94M inside, 5.34M list exits, 28,764 target);
list exits only up to the band 24640 (12 there, none above: st13c advises nothing at 24704 and higher), so the pool is 6,812 exits in 18 bands,
all with exactly one tile of 8192 or more. W (862 games to the end, 50 a band): 0.436, against 0.777 for the traced games that hold those
exits. The V step died: luck's --goal asserts G <= 10 (relax.rs Geo::new). Fix: --stopmore E in luck.rs (17c516cb, mine): the game ends as
a success when the board holds more tiles of 2^E or more than its first board; the moves are untouched. luck_v41c, then st13cal3.sh (V only,
6,812 games, value 71). Prediction: V 0.55 to 0.75 (above W, because the 8192 comes before the hard part).
09:23 (architecture agent) luck_v41c built (md5 711cd6f4, luck.rs 17c516cb). st13cal3 (speed_1126_091507) raised to value 71.5 so it takes the next card slot before chk40 (71), as the coordinator asked.
09:27 (architecture agent) bands64_st13c.txt written (u6log/cal, by rename): st13c list exits, 6,812 V games stopped at the 8192 or at death
(st13cal3, about 3 card-minutes). V = 0.561 overall: 0.71 at 23552, 0.52 to 0.60 from 23616 to 24255, 0.44 to 0.49 from 24320 to 24511,
0.58 at 24512 and 0.74 at 24576 (SE about 0.025 each), 0.50 on 12 at 24640. W (50 a band to the end) 0.436. My prediction (0.55 to 0.75)
held for the mean; the dip at 24320 to 24511 was not predicted. Lean's waiter starts the st13c re-solve on this file.
09:35 (architecture agent) stack2 READ (stack1 + the free12 certified store G2048_F12=f12_it3c.cs), from empty seed 2, 4,000 pairs against the
cached control: +0.14 +- 0.16 luck-adjusted (75.97% against 75.84%), +0.03 +- 0.18 plain, z +0.84 against 2.02, full run, 51 games with another
outcome. Looks: -0.45, -0.05, +0.08, +0.14. Inside my prediction (stack1's read plus 0.0 to +0.1; stack1 read +0.10 +- 0.14 on seed 1).
At or above 0, so stack3 keeps the store: runs/player_stack3.conf (stack2_f256 + s3veto). Its paired test from empty seed 3 follows chk40.
09:35 (architecture agent) prediction for stack3 (runs/player_stack3.conf = stack2 + s3veto, luck_v40, key fed311c37b17), from empty seed 3, 4,000
pairs against the cached control: s3veto's +0.17 on games from 16384 counts on the games that reach 16384, so about +0.15 from empty, on top
of stack2's +0.14: +0.15 to +0.45, z near 2, perhaps an early stop at look 4 only. Started by speed/adv/stack3go.sh when chk40 passes.
09:45 (architecture agent) chk40 passed 5 of 5 as predicted: luck_v40c gives luck_v26's out on the live conf, luck_v38's out on the stack1 and
stack2 confs (64 games seed 81), tech A's luck_s3 out on games 0 to 99 of its s3veto run (seed 1 from the base trace to 16384) with the same
7 s3veto fires. stack3 and stack3n: 2 fires in 64 games, the same out (the store did not fire there). luck_v40 installed in M/bin.
09:46 (architecture agent) stack3's pairtest job speed_1126_094501 (shares f94 already) waited on the heavy guard 0.5 GB short. Declared 6 -> 5.4 GB on measured cgroup peaks of the same job kind: 4.43 (stack1), 4.65 and 5.12 GB (stack2), anon 2.2 to 3.4.
10:16 (architecture agent) f11pi batch 0 done (blpi_chain.sh): 31,344,722 boards into opt3/f11pi/blist0_000 to 015.txt, 09:27 to 10:12 on one
card client (115 to 172 s a 2M file, about 0.7M boards a card-minute; prediction 35 to 60 card-minutes held at 45). 669,391 MOVE 9 lines,
all dead boards (no retry round found a live board without a move). blist0.done touched at 10:12; the chain waits for data's pass A 1.
Stack3 started at 10:12 (speed_1126_094501, 5.4 GB declared).
10:45 (architecture agent) stack3 look 1 (1,000 pairs from empty seed 3): +0.08 +- 0.33 luck-adjusted, +0.40 +- 0.42 plain, z +0.25, 18 games with another outcome. Runs on.
11:18 (architecture agent) stack3 look 2 (2,000 pairs from empty seed 3): +0.03 +- 0.26 luck-adjusted, +0.30 +- 0.30 plain, z +0.11, 36 games with another outcome. Runs on.
11:34 (architecture agent) Lean's st12i band table: bandcal.sh st12i 26880 29184 12 (the st13c recipe as one script: trace on blkz/st12i, up to
400 list exits a 64-band, V games stopped at the first 4096 or death with --stopmore 12, 50 a band to the end for W; per-exit .v and .w files
next to the pool). Card value 71 (Lean's solve waits on it, as the coordinator set for st13c). Prediction: V 0.5 to 0.8, falling with the
sum; about 15 to 25 card-minutes. st13pool.v and st13pool.w written for Lean the same way (6,812 exits, V 0.561).
11:35 (architecture agent) u6sb (speed_1126_074510, uni6x_sb64 check, queued since 07:45) cancelled before it started: Lean found the sb64 mask admits a dying exit on 11 of its 29 admitted boards; its sums1 version (uni6x_ss1b64, math_1126_113135) replaces it when it lands. st13c_ss1b64 arm: runs/player_st13ss1.conf (key 8446c71c142e), st13ss1.sh = uchk2 on 250 games from own23552 seed 2, then the paired test from own23552 seed 2 (5,857 pairs), value 63. Prediction: uchk clean; pairtest +0.0 to +0.3 (tech A's 6 st13c death boards are rare).
11:37 (architecture agent) uni6x_ss1b64 (Lean's math_1126_113135, about 90 min): a waiter queues u6ss1.sh (uchk on 250 games from own26880 seed 1, then 1,000 live games from its admitted exits) at value 63 when the mask and admit_uni6x_ss1b64.bin land, then the paired test from own26880 seed 1 (5,790 pairs) if uchk is clean. Arm runs/player_u6ss1.conf. Prediction: uchk clean, pool win near the band values (the survivor bands drop the dying exits), paired +0.0 to +0.2.
11:50 (architecture agent) stack3 look 3 (3,000 pairs from empty seed 3): -0.01 +- 0.20 luck-adjusted, +0.17 +- 0.23 plain, z -0.05, 47 games with another outcome. Runs on to 4,000.
12:23 (architecture agent) stack3 READ (stack2 + tech A's s3veto, luck_v40), from empty seed 3, 4,000 pairs against the cached control:
-0.10 +- 0.17 luck-adjusted (75.54% against 75.64%), +0.07 +- 0.20 plain, z -0.59 against 2.02, full run, 61 games with another outcome.
Looks: +0.08, +0.03, -0.01, -0.10. 79 s3veto fires in 4,000 games (0.020 a game; tech A 0.022 from 16384). My prediction (+0.15 to
+0.45) failed: the read is 1.5 to 3 SE under it. The three stack reads, each on its own seed: stack1 +0.10 +- 0.14 (seed 1), stack2
+0.14 +- 0.16 (seed 2), stack3 -0.10 +- 0.17 (seed 3). At 4,000 pairs one SE is 0.15, so none of them resolves a 0.1 to 0.2 gain.
12:24 (architecture agent) coordinator policy: each component is judged by its own tight replay test with a byte check (as s3veto from the 16384
bases); the stack conf is the union of the parts that read at or above 0; one from-empty stack test at 16,000 pairs (SE about 0.075) when the
parts' summed gains reach about 0.4; no more 4,000-pair stack runs. Card order: stack3 attribution (attr3.sh, value 71), then the st13c
sums1 arm (66), the uni6x sums1 arm (65), the networks head arm. Prediction for attr3: most of the 61 changed outcomes start at u8m_CD
boards (it changes the most moves) or at search moves after an earlier change; s3veto and the ENVUM veto each a handful, the store 0 to 2.
12:36 (architecture agent) bands64_st12i.txt written (bandcal.sh st12i 26880 29184 12, 12:20 to 12:35, about 12 card-minutes): 33.1M trace
records over 11,510 games (9.31M list exits), list exits only up to the band 28736 (1 there), so 11,601 exits in 29 bands. V (4096 made
before death, --stopmore 12) = 0.602 overall: 0.86 at 26880 falling to 0.56 to 0.66 at 27456 to 28223, 0.39 to 0.46 at 28224 to 28607,
0.51 at 28608, 0.72 at 28672 (SE about 0.024 each). W (1,451 games to the end) 0.423. Per-exit .v and .w next to st12ipool.bin.y.
My prediction (0.5 to 0.8, falling with the sum) held except the rise at 28672.
13:13 (architecture agent) st13c_ss1b64 uchk2 passed (250 games from own23552 seed 2): 1 equal, 249 leave the control first on an st13c board of
differing masks (the arm's move in its set, the control's in the live set), 0 otherwise. The sums1 set differs from the live set on 24.7
visits a game (wider in 243 games), and the arm plays a move outside the live set 6.48 times a game. The paired test was refused by the
planner: --ram 5.4 is under --shared f94:6 (q.py: the shared GB are part of the declared memory). Rerun at --ram 6, value 66, from own23552
seed 2 (5,857 pairs). Prediction: 6.5 changed moves a game is a large change; 0.0 to +0.3 if the bands are right, negative if they overvalue.
13:26 (architecture agent) attr3 READ (stack3's 61 changed outcomes from empty seed 3, each replayed with --srclog, 61 of 61 replays equal to
the pairtest's line, 2,986 s; the first move where the arm's afterstate leaves the control's, always on a board equal to the control's):
  ENVUM veto (code 12): 14 gained, 14 lost; sums 30724 to 31810.
  s3veto (code 15): 14 gained, 7 lost; sums 12246 to 30796 (tech A's +0.17 from 16384 is +7 games of 4,000 here, +0.18 points).
  free12 store (code 1, table 7): 4 gained, 7 lost; every one at sums 31718 to 31742, just under uni8q's 31744.
  u8m_CD (table 1): 0. A search or table move after an earlier change: 1 lost.
Prediction failed: I expected u8m_CD to lead; it never is the first change on a flipped game (the veto and the store act earlier on the same
games, at 30720 to 31743). Net: s3veto pays, the ENVUM veto is even, the store leans negative (4 against 7, not resolved: a sign test of 11
gives p 0.55). The store's flips all sit at 31718 to 31742: the store's forced move there hands uni8q a board two to 26 sum under its start.
13:28 (architecture agent) coordinator 13:30: s3veto and the ENVUM veto stay; the free12 store gets its own tight replay test, split at 31718.
f12rep.sh: runs/player_f12only.conf (live conf + G2048_F12, luck_v40, key d81e46192993) on the 12,000 base games from empty, replayed from
their traces to 30720 (--follow) and live after, with --srclog; byte check: games without a store move (code 1, table 7) equal the base bytes;
read: luck-adjusted (luckpair weights on the 12,000 base games) and plain, all games and split by the sum of the first store move (under
31718, 31718 and up). Card value 64.5, after the st13c (66) and uni6x (65) arms. Prediction: about 90 to 130 games with a store move
(chk39: 7 of 250 games from 26880), the part at 31718 and up negative (-0.05 to -0.15), the part under it 0 to +0.05.
13:28 (architecture agent) correction to the f12rep prediction: chk39 had store moves in 2 of 64 games from empty and 7 of 250 from 26880 (about 3%), so 300 to 400 of the 12,000 games, not 90 to 130.
13:46 (architecture agent) coordinator 13:45: data cut the free12 store (it3_certs_far: no certificates at 31714 and up, 2,316; it3_certs_both:
the ones that also hold under the layout leaf fitted on real rung-4 outcomes at 31744, 2,717). Their intersection, 1,924 records (0.0365
proven points), is M/mstore/f12_fb.cs (md5 0c4bcf00, 8,824 bytes) and runs/player_f12fb.conf (key 5de929d136f5). f12rep.sh was cancelled
while queued; f12rep2.sh runs both arms on the same replay (fb, the main arm, then full), each with the byte check and the read split at
31714 and 31718. Value 64.5. Prediction: fb fires in about 40% of full's games and reads 0 to +0.05; full's part at 31714 and up negative.
13:49 (architecture agent) st12i sums1 arm prepared for Lean's mask (lean_exits/st12i_ss1b64, solve math_1126_123750 still writing, 9.2 GB):
runs/player_st12ss1.conf (key 360129075d9c, luck_v34, FLIGHT 256, table 5 swapped). A waiter runs st12ss1.sh when the solve job ends and
the folder stops growing: uchk2 on table 5 (250 games from own26880 seed 1 against the cached control), then the paired test from own26880
seed 1 at 5,790 pairs (value 64, --ram 6) only if no game leaves the control at a board where the masks agree. Prediction: 150 to 250 of the
250 check games leave at differing-mask boards and 0 elsewhere; paired read 0 to +0.15 plain.
14:00 (architecture agent) st11k exit pool for Lean (coordinator's order via Lean 14:00): bandcal2.sh st11k 28928 31232 11 0xbcde, the st12i recipe
plus a home code. The V games (--stopmore 11 on luck_v41c, live bytes, FLIGHT 256) also write --trace --tracex; the last word of a game is the
stop board, and st11kpool.v is a code: 0 death, 1 the new 2048 made at home (stop board fits 16384 8192 4096 2048 on an edge from a corner,
the 8 turns of pattern 0xbcde as blku::pattern8), 2 away. st11kpool.end keeps the stop board. Checked on four synthetic games (codes 1 2 0 1)
and with asserts that each trace starts at its pool board and that the stop boards hold one more tile of 2048 and up exactly when V = 1.
Value 65.5 (unblocks Lean's 100-minute solve). Prediction: V 0.80 to 0.90 at the low bands, 0.6 to 0.7 near 31232; home share 85 to 95% of V.
14:33 (architecture agent) st13c sums1 arm (runs/player_st13ss1.conf, Lean's lean_exits/st13c_ss1b64) paired from own23552 seed 2, 5,857 pairs:
-0.01 +- 0.19 luck-adjusted, +0.00 +- 0.25 plain, 212 games with another outcome (looks +0.45, +0.07, +0.25, -0.01). Flat, under my
prediction. It reads below 0, so by the union rule it does not enter the stack; the live blk/st13c stays. Mask free to delete (Lean's).
14:37 (architecture agent) st13c sums1 read split: 106 gained, 106 lost (pairtest/st13ss1_own23552_2/flips.txt; tech A classifies the first
divergences by replay, no per-move record was kept). Lean builds lean_exits/st13c_nd1 (the sums1 codes only where the set narrows or is
disjoint, 0.5 visits a game). Coordinator 14:50: measure it on top of s3veto. st13nd1.sh (waits for the mask): uchk2 byte check of the swap
on the live conf (runs/player_st13nd1.conf, key 29720ca4452d), then two full arms from own23552 seed 2 at 5,857 games: base
runs/player_stack3n.conf (u8m_CD + ENVUM + s3veto, key 3923d709ad40) and arm runs/player_stack3nd1.conf (the same plus nd1, key e7246f12eb6c),
read arm against base game by game. Value 64. Prediction: nd1 over the stack +0.00 to +0.10, about 40 games with another outcome.
14:42 (architecture agent) coordinator 15:00: dvwin (+0.18 +- 0.04 on 11,860 fresh games) replaces s3veto in the stack. luck_v40's source
(2a0328b7) differs from tech A's luck_dvh source (win16/luck.rs.before_s3veto) only by s3veto and the networks head, both off under dvwin,
so luck_v40 is the port; dvchk.sh checks it: 500 games of own16384 seed 1 (tech A's fired games 8 163 228 288 321 470 among them) on the
live conf at FLIGHT 256 with dvwin, against luck_dvh's chunk dvw_own/s1_0.out. Prediction: 0 lines differ. New base runs/player_stack4n.conf
(u8m_CD + ENVUM + dvwin, key 553c9fe9d792); the nd1 test (not started yet) now runs stack4n against runs/player_stack4nd1.conf (key
d3c6e31087cb) after dvchk passes; stack3nd1 deleted unused. Lean: nd1 written (6.2 GB; narrower 1.26e10 states, almost all where live
st13c gives no advice; disjoint 3.2e8; wider kept live 3.6e8).
14:43 (architecture agent) st11k exit pool done (14:42, bandcal2.sh): 11,117 list exits (of 7,321,103 list-exit occurrences in 11,364 traced
games), 28928 to 30847 (no exits drawn from 30848 to 31232). V (any new 2048 before death) 0.300: home 0.128, away 0.172, deaths 0.700; W
0.173 on 1,487. By band V falls from 0.595 at 28928 to 0.09 to 0.17 at 30016 to 30463, rises to 0.32 to 0.47 at 30464 to 30655 (all away),
0.76 and 1.00 at 30720 and 30784. My prediction (V 0.80 to 0.90, home 85 to 95%) was wrong: these exits leave the home arrangement, so most
die and over half of the 2048s are made away. Sample stop boards checked by eye for both codes. Files in M/u6log/cal: bands64_st11k.txt
(LO HI V N SE W NW VH VA), st11kpool.bin, .bin.y, .v (code 0/1/2), .end (stop board), .w.
14:52 (architecture agent) dvchk passed: 500 games of own16384 seed 1, 0 lines differ from luck_dvh, fired games 8 163 228 288 321 470 equal, 380 wins each (dvall 1 change, one-move table boards 6). As predicted. runs/player_stack4n.conf on luck_v40 is the stack base.
14:57 (architecture agent) uni6x sums1 byte check (uchk2, table 3, 250 games from own26880 seed 1): 55 equal the control, 187 leave it on a
board where the masks differ with both moves inside their masks, 8 "otherwise". All 8 also leave at a board where the masks differ (live
0 against 13, 2, 8, 2 and 1; live 8, 1 and 2 against 0): one table has no advice there, so the move without advice is the search's and
st12chk4's both-moves-in-mask rule flags it. No divergence at a board where the masks agree, so the swap is clean and the paired test runs
(own26880 seed 1, 5,790 pairs, value 65). The set differs on 29.7 visits a game (live has no entry and sums1 has one on 12.36); the arm plays
outside the live set 15.56 times a game. Prediction: -0.10 to +0.15. Admitted-exit pool (Lean): 1,000 games from 18 exits, 32768 13.8%.
15:00 (architecture agent) coordinator 15:10: every table arm runs on the dvwin stack (base runs/player_stack4n.conf), not against live. The
uni6x sums1 test against live was cancelled while queued, and so was the st12i check job. tab26880.sh (own26880 seed 1, 5,790 games each):
base stack4n, arm runs/player_stack4u6.conf (uni6x_ss1b64, key a18ce3881989), arm runs/player_stack4st12.conf (st12i_ss1b64, key
3d01d1db16ab, after its swap byte check); reads arm against base. st12chk4.py now accepts a divergence where one of the two masks is empty
(the search plays there): the uni6x check reads 55 equal, 195 at differing masks (8 with an empty mask), 0 otherwise. Differing-set visits:
29.72 a game on the arm's whole path (12.36 live empty), 8.76 on the path shared with the control before the first divergence (2.51 live
empty); Lean's 4.95 counts live visits in games from empty. Predictions on the stack: u6 -0.10 to +0.10, st12 0.00 to +0.15.
15:46 (architecture agent) free12 store replay test (f12rep2.sh, 12,000 base games from empty followed to 30720, both arms on the same replay,
byte check 0 on every game without a store move in both arms):
- fb (far and both, 1,924 certificates, runs/player_f12fb.conf): 29 games with a store move, all under 31714; -0.000 +- 0.010 luck-adjusted,
  +0.000 plain, 1 gained (seed 1 game 3689, store move at 31630), 1 lost (seed 2 game 3667, at 31478).
- full (5,024): 374 games with a store move; -0.038 +- 0.042 luck-adjusted, -0.067 plain, 14 gained, 22 lost. Under 31714: 35 games, 0
  gained, 1 lost; 31714 and up: 339 games, 14 gained, 21 lost (-0.029 +- 0.042).
Prediction (fb about 40% of full's fires, 0 to +0.05; full's part at 31714 and up negative): fires 8% of full's, not 40%; signs as
predicted. Decision (coordinator's rule, keep what reads at or above 0): fb stays, the full store is dropped. fb joins the stack at the next
stack conf; stack4n is not edited while the nd1 and own26880 arms read it. Flip list: M/pairtest/f12rep/flips.txt.
17:09 (architecture agent) own26880 seed 1, 5,790 games, on the dvwin stack:
- base runs/player_stack4n.conf (u8m_CD + ENVUM + dvwin) against live: +0.27 +- 0.13 luck-adjusted, +0.28 +- 0.15 plain, 72 games with
  another outcome (z +2.06).
- uni6x sums1 (runs/player_stack4u6.conf) against that base: -0.67 +- 0.18 luck-adjusted, -0.69 +- 0.20 plain, 138 games with another
  outcome, 49 gained and 89 lost (z -3.71); against live -0.40 +- 0.22. Dead: uni6x_ss1b64 does not enter the stack. My prediction (-0.10 to
  +0.10) was wrong. Its set differs from live on 8.76 shared-path visits a game, 2.51 of them where live gives no advice.
17:31 (architecture agent) nd1 swap byte check clean (250 games from own23552 seed 2: 191 equal, 59 leave at boards of differing masks, 2 of
them with one mask empty, 0 otherwise; sets differ on 0.8 visits a game); its two stack arms are queued. Lean's st11k_nd2 (live st11k, sums1
code only where live advises and the set narrows or is disjoint; 1.25e9 of 1.53e11 states take the new code): st11nd2.sh, swap byte check
(runs/player_st11nd2.conf, table 2) then one arm runs/player_stack4st11nd2.conf (key 5e96bc9f3f10) from own26880 seed 1 at 5,790 games, read
against the finished stack4n_own26880_1 base. Value 65. Prediction: 0.00 to +0.10.
18:02 (architecture agent) swap byte checks, 250 games from own26880 seed 1, both clean (0 otherwise): st12i sums1: 0 games equal the control,
250 leave at boards of differing masks (249 widen the live set), sets differ on 43.8 visits a game and the arm plays outside the live set
10.0 times a game (9.98 of them from the table); st11k_nd2: 164 equal, 86 leave at differing masks, sets differ on 1.0 visit a game, the arm
plays outside the live set 0.41 times a game. Running: nd1's stack base on own23552 and st11k_nd2's stack arm; queued: nd1's arm and the
st12i arm.
18:03 (architecture agent) stack4n (u8m_CD + ENVUM + dvwin) against live from own23552 seed 2, 5,857 games: +0.27 +- 0.13 luck-adjusted, +0.20 +- 0.14 plain, 64 games with another outcome (z +2.10). With own26880 seed 1 (+0.27 +- 0.13, +0.28 plain): two pools, the same +0.27.
18:06 (architecture agent) coordinator 18:15: the from-empty headline test of the stack tonight. runs/player_stack5.conf (key 5ba50e4da816) =
stack4n (u8m_CD + ENVUM + dvwin, luck_v40, FLIGHT 256) + the free12 far-and-both store; st11k_nd2, st12i sums1 and nd1 are added as UMASK
swaps if they read at or above 0 luck-adjusted on their own arms against stack4n (launch by 23:00 with what has read). stack5go.sh: first-
chunk byte check (250 games of empty seed 1 with --srclog; stk5chk.py: every game equals the cached control or leaves it at a stack part),
then 16,000 pairs: empty seeds 1, 2, 3 (cached controls) and 4 (control made first), 4,000 each, pooled read. Value 63. Prediction: stack5
over live from empty +0.15 to +0.35 luck-adjusted (the mid-game reads +0.27 +- 0.09 pooled; from empty the stack acts in fewer games).
18:07 (architecture agent) coordinator 18:40: empty seeds that fed keep decisions: 1 (stack1, u8m_CD + ENVUM kept), 2 (stack2, the store), 3 (stack3 and its attribution, the store split); seeds 1 to 3 also hold the 12,000 base games of the ENVUM replays and the free12 store replay test. u8m_CD's own test: empty seed 20261125; dvwin: own16384 seeds 1 and 3, empty 30010 to 30025; table arms: own23552 and own26880 (rung-4 games of 11-20 and 11-21). Seed 4 (new control) is the only clean seed. stack5go.sh reports each seed, the pool of 16,000 (headline), seeds 1 to 3, and seed 4 alone.
18:08 (architecture agent) coordinator 18:50: stack5go.sh adds empty seed 5 with its own new control. Order and values: byte check (63), seed 4 control and arm (63.05), seed 5 (63.04), seeds 1, 2, 3 (63.03 to 63.01). The headline claim rests on the clean pool of seeds 4 and 5 (8,000 pairs, SE about 0.21); seeds 1 to 3 are the selected pool. Reads: each seed, clean, selected, all five.
18:09 (architecture agent) data's it4 stores (opt3/f11pi: fb11 68 records 0.0002 points, fb12 1,604 records 0.0166, fbnew 597 records new over f12_fb.cs, 0.0007): fbnew stays out of stack5 (no part joins the headline stack without its own read). luck_v40 consults the free12 store only at tile sums 30742 and up with the four largest tiles 16384 8192 4096 2048 (luck.rs line 934), so the 68 free11 records would never be read without a new lookup. The 529 new free12 records can go to a second stack after an f12rep-style replay test, queued when the card frees.
18:11 (architecture agent) data's 529 new free12 certificates (opt3/f11pi/it4_certs_fbnew12.bin, sums 30780 to 31712, no key shared with f12_fb.cs): union with f12_fb.cs built as M/mstore/f12_fbn.cs (2,453 records, md5 c1eaf72a). f12rep3.sh: two arms on the stack, stack5 and stack5 with f12_fbn.cs, on the 12,000 base games followed to 30720, byte check (games that differ first differ at a store move), read arm against stack5. Value 62, after the headline. Prediction: under 20 games with another store move, read 0.00 +- 0.02.
18:17 (architecture agent) st11k_nd2 (runs/player_stack4st11nd2.conf) against the stack4n base, own26880 seed 1, 5,790 games: -0.33 +- 0.15 luck-adjusted, -0.28 +- 0.18 plain, 110 games with another outcome, 47 gained, 63 lost (z -2.29); against live -0.06 +- 0.19. Out of stack5. My prediction (0.00 to +0.10) was wrong. Its swap changed the set on 1.0 visit a game and moves outside the live set 0.41 times a game.
20:49 (architecture agent) resume after the 18:30 stop (user's order through the coordinator, 20:46). The coordinator launched stack5go.sh at 20:47 (TABLES empty, values 67.x). I watch it and do not touch it. My arms resume at value 64 under it: the nd1 arm (runs/player_stack4nd1.conf, own23552 seed 2) at chunk 16 of 24 (no .part.out was left, the chunk at 4000 replays), and the st12i sums1 arm (runs/player_stack4st12.conf, own26880 seed 1) from chunk 0, each read against its stack4n base. Predictions: nd1 against stack4n -0.05 +- 0.15 (its swap on live read -0.01 +- 0.19); st12i sums1 against stack4n -0.10 +- 0.15 (its set differs on 43.8 visits a game, the two other sums1 swaps on the stack read -0.67 and -0.33). A read at or above 0 goes to a later stack test, not to stack5. u6fill filler resumes at value 20.
20:55 (architecture agent) stack5 byte check (stk5chk, 250 games from empty seed 1): 217 equal the control, 31 leave at a stack part (ENVUM veto 25, dvwin 5, free12 store 1), 2 otherwise: game 88 move 14448 and game 196 move 14453, both a uni6x forced move (code 1 table 3) on a board of tile sum 31744 exactly, where the control played another move. stack5go stopped itself with no headline test. Hypothesis: u8m_CD misses these 31744 arrival boards (its known gap), the arm falls through from table 1 to uni6x, and the check sees only the arm's source. Check: games 88 to 196 replayed on runs/player_stack5.conf with G2048_MSMISS=1 (prints each store miss where uni8q advises). Prediction: an msmiss line for table 1 at (88, 14448) and (196, 14453), and the same bytes as the check run on all 109 games.
20:58 (architecture agent) u6fill filler: cancelled by the coordinator at 20:58 (a planner wait cycle with data's pilot and the nd1 job); it stays off until scheduling deploys the fix.
21:01 (architecture agent) u6fill requeued at value 20 after scheduling's wait-cycle fix (q.py cand66, coordinator 21:01).
21:09 (architecture agent) st13c_nd1 (runs/player_stack4nd1.conf) against the stack4n base, own23552 seed 2, 5,857 games: -0.09 +- 0.13 luck-adjusted, -0.03 +- 0.16 plain, 90 games with another outcome, 44 gained, 46 lost (z -0.66); against live +0.18 +- 0.18 (stack4n's own gain). Below 0, so it does not go to a later stack test. My prediction (-0.05 +- 0.15) holds.
21:13 (architecture agent) stack5 byte check explained: the G2048_MSMISS=1 replay of games 88 to 196 on runs/player_stack5.conf gives the same 109 out lines as the check run, and prints "msplay 1 88 14448 31744 269e248d027c115b 4 0" and "msplay 1 196 14453 31744 120144634987edcb 2 0": at both first divergences u8m_CD does not hold the board (tile sum 31744, an arrival board), uni8q would advise one move, and the arm played uni6x's forced move outside that set; the control played uni8q's move. This is the u8m_CD part of the stack (its known 31744 arrival gap), not a fault. My prediction holds. The replay has 17 store misses in 109 games (0.16 a game), 15 of them at tile sums 31744 to 31844. stk5chk.py (backup stk5chk.py.bak2056) now classes a first divergence at an msplay line of table 1 on the same board as "u8m_CD miss", reading DIR/run.txt, DIR/arm.log and STK5MISS files. Rerun on the existing 250 games: 217 equal, 33 leave at a stack part (ENVUM veto 25, dvwin 5, u8m_CD miss 2, free12 store 1), 0 otherwise; changed outcomes ENVUM gained 2, dvwin gained 1, u8m_CD miss gained 1. stack5go.sh (backup stack5go.sh.bak2115) gets G2048_MSMISS=1 on its byte check line only (prints, play unchanged, shown by the replay), values unchanged (67.1, then 67.05 to 67.01). Relaunched by me on the coordinator's 20:55 order. Prediction: the check reads the same 0 otherwise, then the clean pool (seeds 4 and 5, 8,000 pairs) reads +0.35 +- 0.15 luck-adjusted against live (stack4n +0.27 on two own pools, dvwin +0.18, free12 fb 0.00).
21:22 (architecture agent) stack5go relaunch byte check (with MSMISS prints): 250 games, the same out bytes as the 20:47 run, 217 equal, 33 at a stack part (ENVUM veto 25, dvwin 5, u8m_CD miss 2, free12 store 1), 0 otherwise. The headline pairs start (seed 4 first).
21:31 (architecture agent) st12i_ss1b64 sums1 (runs/player_stack4st12.conf) against the stack4n base, own26880 seed 1, 5,790 games: -0.33 +- 0.11 luck-adjusted, -0.69 +- 0.18 plain, 112 games with another outcome, 36 gained, 76 lost (z -3.13); against live -0.05 +- 0.17. Out. My prediction (-0.10 +- 0.15) was too high. All three sums1 swaps lose on the stack (uni6x -0.67, st11k_nd2 -0.33, st12i -0.33); nd1 (not sums1) reads -0.09.
21:34 (architecture agent) PAUSE (user order 21:33, relayed by the coordinator): nothing launched or requeued. State: stack5go relaunched 21:13 (pid 368073, byte check clean, headline clients frozen); the luck_v42 build job (build_v42.sh, bl42/ crate copy, ENVUM allowed with BLIST=I:live) was submitted before the pause and has not landed; runs/player_stack5bl.conf (md5 04355f71) and runs/player_stack5bl_f32.conf written; not yet started: the BLIST byte check on stack5's own moves after 31744 and data's w32pi batch 0 (20,654,262 boards, value 62, BLIST=1:live). After 31744 the stack5 check run has 218 ENVUM vetoes and 1,175 envelope moves in 250 games, so a BLIST conf without ENVUM would not be the stack5 player there; hence luck_v42.
21:35 (architecture agent) prepared during the pause, nothing launched: bl5chk/pool.bin (2,092 distinct boards of tile sum >= 31744 from the stack5 check games: all 1,166 envelope moves, all 216 ENVUM vetoes, up to 80 of each other source; 100,354 distinct boards in the window, none played twice with another move) and bl5chk.sh (BLIST=1:live under runs/player_stack5bl.conf against stack5's own move, code and table); blpi5.sh (blpi.sh under player_stack5bl.conf, BLIST=${BL:-1}:live, PIDIR w32pi, retries at player_stack5bl_f32.conf); runs/player_stack4u6nd2.conf (stack4n with table 3 -> Lean's uni6x_nd2). Lean: all 220 st11k_nd2 flip replays byte-equal; every divergence is an inside move at an nd2-changed board (sums 30592 to 30847); in lost games the arm leaves st11k into search or frames 37 of 63 times where the base hands off to uni6x 48 of 63 (sq/drop/flip11_div.txt). Prediction for bl5chk: 2,092 of 2,092 equal (move, code, table).
00:53 (architecture agent) RESUME: luck_v42 build resubmitted (value 66, 1 core). Filler stays off.
00:54 (architecture agent) luck_v42 built (md5 6552bed9, bl42/ copy of the crate, luck.rs 45c908bc = repo 79129eb3 plus the ENVUM-with-BLIST=I:live assert change, 57 s). bl5chk queued at value 66 (card job, 2,092 boards). Prediction: 2,092 of 2,092 equal in move, code and table.
01:12 (architecture agent) chk41 (Lean's question, which build plays stack4n with --stopmore): chunk 0 of stack4n_own26880_1 (250 games) again with luck_v41c (luck_v40 code + --stopmore, built 09:23 with the library of that time) and with luck_v42 (blku.rs changed at 10:17, after luck_v40's build), each against luck_v40's t_c0.out. Value 65, after bl5chk. Prediction: v41c equal on 250 of 250; v42 equal unless the 10:17 blku.rs change touches play.
01:24 (architecture agent) the card is full (stack5 headline clients at 67, three running, two queued), so bl5chk (66) and chk41 (65) wait. w32after.sh waits for bl5chk and starts w32b0.sh (data's batch 0 at value 62, blpi5.sh with .miss side files, then blist0.done) only on a clean read (no differ, no missing line). Prediction for batch 0: about 30 to 35 card-minutes once it holds a slot, 20,654,262 lines, MOVE 9 only on dead boards.
01:25 (architecture agent) coordinator: run bl5chk and chk41 on the CPU path now (PLAYER_FLIGHT=0: --fold, no --gpuflight), only valid if the bytes equal the card's. Both checks compare with luck_v40 card play, so equality certifies the CPU path and the build at once (the only library file changed since luck_v40's build is src/blku.rs, the table code, used the same way on both paths; no kernel changed). A difference is ambiguous: then the card copies (still queued) decide. bl5chk_cpu.sh (1 core, value 66) and chk41_cpu.sh (2 cores, value 65), --gpu 0. Prediction: both equal.
01:27 (architecture agent) bl5chk on the CPU path (PLAYER_FLIGHT=0, --fold, luck_v42, runs/player_stack5bl.conf, BLIST=1:live): 2,092 of 2,092 boards equal to stack5's own card play (luck_v40) in move, srclog code and table, including all 1,166 envelope moves and 216 ENVUM vetoes; 27 store misses printed; 8 s wall. The card copy is cancelled. Data's batch 0 goes to the CPU path too, because the card stays full with the headline for hours (coordinator 01:40): w32b0.sh, 3 cores, --gpu 0, value 62. Prediction: 2 to 4 hours for 20,654,262 boards (no CPU rate measured on this mix yet; file 000 gives it).
01:48 (architecture agent) chk41 on the CPU path (PLAYER_FLIGHT=0): luck_v41c and luck_v42 each give luck_v40's card out bytes on chunk 0 of stack4n_own26880_1 (250 of 250 games, cmp equal), about 11 min each on 2 cores. So the CPU path plays stack4n like the card, and both builds play stack4n like luck_v40 (the 10:17 blku.rs change does not touch this play). My prediction holds. The card copy is cancelled. Lean uses luck_v41c with --stopmore.
01:49 (architecture agent) uni6x_nd2 arm (runs/player_stack4u6nd2.conf = stack4n with table 3 -> Lean's uni6x_nd2, set changes 0.19 visits a game) queued on the card at value 61 (coordinator: below 62), own26880 seed 1, 5,790 games, read against stack4n_own26880_1/treat.out game by game. It starts when the headline and the 62 jobs leave the card. Prediction: 0.00 +- 0.10 luck-adjusted against stack4n, under 60 games with another outcome.
01:49 (architecture agent) clean45.sh waits for seeds 4 and 5 of stack5go, pools them (8,000 pairs, the clean pool, same method as stack5go's end), prints the read, then queues f12rep3.sh at value 62 on the card.
01:50 (architecture agent) batch 0 on the CPU path (started 01:27): pool0_000 2,000,000 boards in 352 s, pool0_001 in 606 s (3 cores), 0 MOVE 9, VmHWM 4.9 GB; at this rate the 11 files end about 02:30 to 03:15. File 000 sources: u8m_CD forced 42%, search 17%, envelope 14%, u8m_CD agreed 12%, uni6x forced 6%, ENVUM veto 1.4%.
02:49 (architecture agent) data's w32pi batch 0 done on the CPU path (01:27 to 02:48, 81 min, 3 cores): 20,654,262 lines in 11 files, blist0.done touched; 463,265 MOVE 9, all dead boards (2,000 sampled from file 005: 0 with a legal move, all printed by the no-move path), so no retry ran; 2,321,145 store misses in the .miss files (11.2%). Sources over the batch: u8m_CD forced 33%, search 30%, uni8q-table agreed 9%, envelope 8.5%, uni6x forced 6.6%. My prediction (2 to 4 hours) was too slow; MOVE 9 only on dead boards holds.
02:56 (architecture agent) data's w32pi batch 1 (pool1_000..008, 17,830,440 boards) started: w32b.sh 1 (w32b0.sh generalized), CPU path, 3 cores, value 62, then blist1.done. Prediction: about 70 min, MOVE 9 only on dead boards.
03:00 (architecture agent) stack5 seed 4: control done (16 chunks); arm chunk 0 failed at 02:59 on a full card (CUDA error 2 in alloc: shared f94 server 5,726 MiB + two clients 682 and 566 MiB of 8,188); pairretry (pid 398632) retries after 60 s, up to 6 tries.
03:27 (architecture agent) card thrash of the stack5 arm chunks (coordinator 03:22, corrected 03:27). Done: (1) --gpu 2000 set on the queued stack5 jobs and seed 4's running job at 03:24, then set back to 900 at 03:26 on the coordinator's correction (it would halve the headline). (2) No env knob caps the flight's card buffers: fastgpu.rs sizes db, dv and dfz to a whole request (cap = the request's node count rounded up to a power of two) and never shrinks them, G2048_GPUCHUNK only splits the kernel launches, and FLIGHT (the one byte-neutral lever, ct6a) is set in the conf, which cannot change while its tests run. A code fix (free the buffers after a request when cap > 4x the request) is a new binary and a conf or binary change under a running headline, so not done; proposed for after the headline. (3) speed/adv/pairretry.sh replaced by mv (backup pairretry.sh.bak0335): a try lost to CUDA error 2 does not count toward the 6 tries, card failures get 60 tries, G2048_ALLOCWAIT defaults to 900 s for the jobs it submits. Running pairretry processes keep the old code, so stk5sup.sh (setsid, pid 1696153) restarts any seed whose pairretry ends without a read with the new pairretry.sh and reads the five pools at the end; clean45b.sh (no early exit) replaces clean45.sh for the clean pool and f12rep3. ETA at two arm clients, about 12 min a chunk each, 66 arm chunks left: seed 2 about 04:15, seed 4 about 06:45, seed 5 about 07:05 (clean pool then), seed 1 about 09:55, seed 3 about 10:15, plus about 10% for chunks lost to card peaks.
03:55 (architecture agent) stack5 seed 2 (selected pool: stack2 read on it) read: 4,000 pairs from empty, +0.30 +- 0.16 luck-adjusted, +0.22 +- 0.17 plain, 47 games with another outcome (28 gained, 19 lost).
04:04 (architecture agent) data's w32pi batch 1 done on the CPU path: 17,830,440 lines in 9 files, blist1.done touched at 04:04; 550,579 MOVE 9 (no retry ran: all dead boards), 2,276,305 store misses.
04:06 (architecture agent) Lean edits src/blku.rs (Uni.exit_lin, lin_feats, off unless set; coordinator's instruction). luck_v42 came from the bl42 copy taken before it. Rule for my next luck build that takes this blku.rs: a 250-game CPU-path byte check against luck_v41c first (as chk41).
04:43 (architecture agent) data's frontier loop: w32loop.sh (setsid) runs w32b.sh F1 now (poolF1_000, 457,026 boards) and then F{I} on each w32pi/poolF{I}.ready, until w32pi/STOP, 6 h without a .ready, a batch without its done marker, or 80 passes.
04:47 (architecture agent) frontier F1 done: 457,026 boards in 182 s on the CPU path (3 cores), 0 MOVE 9, 701 store misses; blistF1.done at 04:46. The loop waits for poolF2.ready.
05:13 (architecture agent) stack5 status 05:15: seed 2 read; seed 4 arm 11 of 16 chunks, seed 1 7 of 16 (both on the card), seed 5 2 of 16 and seed 3 0 of 16 queued. Seed 5 lost its slot to seed 1 when seed 2 ended at 03:55: its pairretry was in the 60 s pause after a card failure. Each try of the old pairretry truncates its stack5_N.txt (tee /dev/stderr reopens the file), so try counts are not in the files; wait5r.sh greps whole files. New ETA at two arm clients, about 12 min a chunk: seed 4 about 06:15, seed 1 about 07:05, seed 5 (after seed 4) about 09:00, so the clean pool about 09:00; seed 3 (after seed 1) about 10:20. Frontier loop for data: F1 to F5 done (05:05), each 0.4 to 0.5M boards in 2 to 3 min.
05:27 (architecture agent) card idle share since 03:30 (coordinator's order of 05:13; runs/q/util.jsonl, one nvidia-smi sample a minute): 21 of 100 samples at 0% use (21%), mean use 71%. Two stretches. (1) 03:58 to 04:13: seed 5 chunk 500 grew (1 GiB after 246 s) and then needed 64 MiB more; seed 4's next chunk opened its context at 03:58:46 into that room, so seed 5 waited 900 s and failed at 04:13:46 (56 min of chunk lost). (2) since 05:09: seed 4 chunk 2750 holds 1952 MiB and needs 64 MiB more; from 05:14:14 it was alone with the f94 server (5726 MiB) and 85 MiB free, and the alloc still failed, so this chunk does not fit the card even alone. At 05:24:08 seed 5 chunk 500 started again and reached the same state at once (1952 MiB, 64 MiB more, alone). The peak looks fixed per chunk (db 512 + dv 256 + dfz 512 MiB at cap 2^26), so every card try of these two chunks fails.
05:27 (architecture agent) choice. (a) Newcomer gate, written and tested, NOT installed: runs/cardgate.sh.new and runs/player.sh.new (player.sh: a --gpuflight client takes the flock runs/q/cardnew.lock, waits for 1000 MiB free, at most 3600 s, and keeps the lock until it shows on the card; holders never take it; no byte change). A test with a fake luck serialized two newcomers and passed the wait cap and PLAYER_CARDGATE=0. The permission system refused the mv over runs/player.sh, so it waits for the coordinator. It would have saved stretch (1), not stretch (2). (b) For stretch (2): rescue.sh SEED F plays the stuck chunk on the CPU path (PLAYER_FLIGHT=0, the same bytes: chk41 250 of 250, bl5chk 2,092 of 2,092) and moves it into the pairtest directory as t_cF.out, so the next card try skips it. Seed 4 chunk 2750 started 05:23 (2 cores, value 67.06); seed 5 chunk 500 queued 05:26 behind the heavy guard. rescuewatch.sh queues the same for any later chunk stuck alone on the card for 120 s. Prediction: each chunk about 12 to 15 min on 2 cores; seed 4 retries skip 2750 from about 05:40, seed 5 skips 500 from about 05:55.
05:33 (architecture agent) correction: the CPU rescue of a chunk from an empty board takes about 51 min on 2 cores (seed 4 chunk 2750: 32 games in 394 s), not 12 to 15 min (chk41's 11 min were games from tile sum 26880). Seed 4 chunk 2750 lands about 06:15; seed 5 chunk 500 starts when the heavy guard frees (data's job, est. to about 06:12) and lands about 07:05. Coordinator's condition: chk5.sh replays seed 2 chunk 3750 (already played on the card) on the CPU path with the rescue's exact command and cmps it (value 64); rescue/LIST lists the rescued chunks.
05:33 (architecture agent) card order until the rescues land: every card try of seed 4 chunk 2750 or seed 5 chunk 500 fails and blocks the card, so I stopped those two retry chains (seed 5's stuck try, seed 4's queued retry) and the queued chains of seed 3 and the uni6x_nd2 arm, and stopped stack5go.sh (its pooling is in stk5sup2). stk5sup2.sh replaces stk5sup.sh: it starts a seed again only when its first missing chunk has no pending rescue, starts seed 3 only when seed 5 runs (or seeds 1 and 4 have read), and starts the nd2 arm only when seeds 5 and 3 run. Seed 1 now has the card (674 MiB). Expected: seed 1 reads about 06:50, seed 4 runs again from about 06:16 and reads about 06:50, seed 5 runs from about 07:06 and reads about 08:50 (clean pool then), seed 3 about 09:15.
06:16 (architecture agent) stack5 seed 1 (selected pool) read at 06:15: +0.34 +- 0.16 adjusted, +0.30 +- 0.18 plain, 52 changed, 32 gained, 20 lost (arm 2543 s: 9 chunks alone on the card at about 4.7 min each). The card was then empty, so I started seed 3 by hand at 06:16 (one slot stays for seed 4, whose chunk 2750 lands about 06:22, then for seed 5 about 07:05). Seed 5's rescue of chunk 500 started 06:14.
06:19 (architecture agent) card rate, one client against two (coordinator 06:17; scratchpad speed/adv/rates.py over the part logs since 00:52, chunk wall = end of the chunk less end of the one before). Two clients both playing (03:01 to 05:04, 22 chunks): 8.25 min a chunk each, so 14.5 chunks an hour, card 92%. One client (seed 1, 05:32 to 06:15, 9 chunks): 4.7 min a chunk, 12.8 an hour, card 75%. Cores: every card job is pinned to 1 core (2 threads) either way, and the machine had 9.8 against 9.6 of 16 threads busy, so the lone client got no extra cores; its speed comes from the unshared card. Whole windows with their jams: 03:00 to 05:09 with two clients 27 chunks (12.6 an hour); 05:32 to 06:15 with one, 12.6 an hour at its edges. Both jams were chunks that do not fit even alone (seed 5 c500, seed 4 c2750); they now go to the CPU. The seed 2 chunks of 00:52 to 02:52 (9 to 17 min) ran beside the failing tries of seeds 1, 4 and 5 and are left out. Choice: two clients are faster in total, so they stay (coordinator's case 3). Seed 5 takes the slot seed 4 frees (about 06:57) ahead of seed 3; the uni6x_nd2 arm now waits until seed 5 has read, so seed 5 plays alone after seed 3 ends. Expected: seed 4 reads about 06:57, seed 3 about 08:16, seed 5 and the clean pool about 08:37. A seed 5 alone from 07:06 (seed 3 yielding) would read about 08:07, at about 2 chunks of seed 3 lost to the lower total rate.
06:23 (architecture agent) rescue: seed 4 chunk 2750 done on the CPU path in 3,559 s (250 games), placed as t_c2750.out at 06:23; stk5sup2 started seed 4 again at 06:23, and it plays chunk 3000 on the card beside seed 3 (678 and 670 MiB).
06:57 (architecture agent) stack5 seed 4 (clean pool) read at 06:57: +0.37 +- 0.16 adjusted, +0.38 +- 0.18 plain, 53 changed, 34 gained, 19 lost; chunk 2750 of it came from the CPU path (chk5 on seed 2 chunk 3750 runs, 88 of 250 at 1,488 s, ends about 07:35). Seed 5's rescue of chunk 500 is slower than seed 4's (152 of 250 at 2,549 s) and lands about 07:25; the card runs seed 3 alone until then. Clean pool now about 08:42.
07:24 (architecture agent) rescue: seed 5 chunk 500 done on the CPU path in 4,141 s (250 games), placed as t_c500.out at 07:24; stk5sup2 starts seed 5 again within a minute.
07:40 (architecture agent) chk5 (coordinator's condition): seed 2 chunk 3750 of stack5, replayed on the CPU path with rescue.sh's exact command, EQUALS the card's t_c3750.out (cmp, 250 of 250 games, 4,078 s on 2 cores). So the CPU path plays a whole stack5 chunk like the card, and the rescued chunks (seed 4 c2750, seed 5 c500; rescue/LIST) stand.
07:44 (architecture agent) a third chunk too big for the card: seed 5 chunk 1000 (1 GiB after 255 s, then 64 MiB more, alone). rescuewatch queued its CPU rescue at 07:39 (running, about 70 min, lands about 08:50), and I stopped seed 5's stuck card try at 07:41 so seed 3's chunk 3250 could open its context. Seed 5 has three such chunks in five (c500, c1000 and none of c0, c250, c750); seeds 1, 2 and 4 had 1 in 48. So the rescue no longer sits on seed 5's path: runahead.sh 5 (one card job at 67.04) plays seed 5's later missing chunks on the card with pairtest's own chunk command (same player.sh line and env, so the same bytes) into t_cF.out, skips a chunk with a rescue, and stops a chunk at once when rescuewatch queues a rescue for it. stk5sup2 counts it as live and starts seed 5's pairtest after it, which then finds the chunks and reads. Expected: seed 3 reads about 08:05, seed 5's 11 card chunks end about 08:45 (paired until 08:05, then alone), c1000 lands about 08:50, clean pool about 08:52 if no other chunk is too big.
08:04 (architecture agent) a fourth chunk too big for the card: seed 3 chunk 3750 (its last; 512 MiB after 95 s, then 8.5 MiB more, alone at 1984 MiB), and seed 5's run-ahead chunk 1750 could not open its context beside it. rescuewatch queued the CPU rescue at 08:02 (rescue/LIST); I stopped seed 3's stuck try at 08:03, and stk5sup2 starts seed 3's pairtest again when the rescue lands (about 70 min after it starts), which then reads. Seed 5's run-ahead now has the card alone (chunks 1250 and 1500 done in 525 and 481 s while paired; 1750 on the card since 08:04). Expected: seed 5's card chunks end about 08:46, c1000 lands about 08:50, clean pool about 08:52; seed 3 reads when its c3750 rescue lands.
08:23 (architecture agent) a fifth chunk too big for the card: seed 5 chunk 2500 (alone, 64 MiB more). runahead stopped it at 08:22 and went on to chunk 2750 (chunks 1750, 2000, 2250 done, about 300 s each alone). Its CPU rescue (queued 08:21 by rescuewatch) is set to 67.07, ahead of seed 3's c3750 rescue; both wait on the heavy guard (data's job and the c1000 rescue). Expected: c1000 lands about 08:50, the c2500 rescue starts then and lands about 10:00, so the clean pool reads about 10:00; seed 5's remaining card chunks end about 08:46. Chunks too big for the card so far: 5 of 75 (seed 5: 3 of 11).
08:50 (architecture agent) seed 5 c1000 rescue landed 08:47 (4,039 s); runahead played c2750 to c3500 (315 to 405 s each) and plays c3750, the last. The c2500 rescue started 08:24 (lands about 09:32) and seed 3's c3750 rescue 08:29 (about 09:38). The card is free after c3750, so the uni6x_nd2 arm is queued again at 61 (it waits for the run-ahead job's slot); seed 5's pairtest then only reads. Clean pool about 09:33.
08:57 (architecture agent) data stopped the frontier loop after F7 (w32pi/STOP 08:54, run-length rule); the queued F8 batch (poolF8.ready came 1 min before STOP) was cancelled before it ran, and w32loop.sh ended.
09:36 (architecture agent) stack5 seed 5 (clean pool) read at 09:35: +0.14 +- 0.17 adjusted, +0.07 +- 0.18 plain, 51 changed, 27 gained, 24 lost. Chunks 500, 1000 and 2500 came from the CPU path, chunks 1250 to 3750 (except 2500) from runahead on the card. The f94 server left the card at about 09:32 and a math job took 7248 MiB, so the read (nothing left to play) ran as a CPU job. clean45b pools seeds 4 and 5 at its next check (120 s) and then queues f12rep3 at 62.
09:37 (architecture agent) stack5 CLEAN POOL (seeds 4 and 5, 8,000 pairs, 09:36): +0.26 +- 0.12 adjusted (z +2.18, past the 1.96 bound), +0.22 +- 0.13 plain, 104 changed, 61 gained, 43 lost. clean45b queued f12rep3 at 62 at 09:36; it runs on the card (the math job ended, the f94 server is back, pid 2939853). Seed 3's c3750 rescue landed 09:37 (4,025 s); stk5sup2 starts its read, then pools all five.
09:42 (architecture agent) STACK5 HEADLINE DONE (09:41, stack5 against the live player.conf, from an empty board, 4,000 pairs a seed). Seed 3 (selected): +0.09 +- 0.15 adjusted, +0.20 +- 0.16 plain, 42 changed, 25 gained, 17 lost (its c3750 from the CPU path). Pools: CLEAN (seeds 4, 5; 8,000 pairs) +0.26 +- 0.12 adjusted (z +2.18), +0.22 +- 0.13 plain, 61 gained, 43 lost; SELECTED (seeds 1 to 3; 12,000) +0.24 +- 0.09 (z +2.74), +0.24 +- 0.10 plain, 85 gained, 56 lost; ALL FIVE (20,000) +0.25 +- 0.07 (z +3.49), +0.24 +- 0.08 plain, 146 gained, 99 lost. Pool files: /pairtest/stack5_ctl_NAME.out and stack5_treat_NAME.out. Five chunks of 80 came from the CPU path (seed 4 c2750; seed 5 c500, c1000, c2500; seed 3 c3750), all certified by chk5 (a whole stack5 chunk equal to the card's). stk5sup2 and rescuewatch ended; f12rep3 runs at 62; the uni6x_nd2 arm is queued at 61.
09:43 (architecture agent) uni6x_nd2 arm (runs/player_stack4u6nd2.conf: stack4n with table 3 pointed at Lean's uni6x_nd2), own26880 seed 1, 5,790 games, played 08:53 to 09:11 (1,098 s, alone on the card). Read against the stack4n base game by game (/pairtest/stack4n_own26880_1/treat.out): -0.12 +- 0.10 adjusted, -0.14 +- 0.12 plain, 46 changed (4,837 identical lines), 19 gained, 27 lost. Prediction was 0.00 +- 0.10; it read 1.2 sigma below. Under the coordinator's rule (a part joins only at a read of 0 or more) it stays out. Against the live conf it reads +0.16 +- 0.16 (the stack4n parts).
09:46 (architecture agent) stack5 is live (coordinator 09:43, key 5ba50e4da816). The five stack5 treatment outputs (empty, seeds 1 to 5, 4,000 games each) are copied to $M/traces/base/c_5ba50e4da816_empty_4000_S.out and registered with the existing 'bases.py adopt OUT - - SEED --started T0' (out-only, T0 = the seed's first chunk start; adopt's file-time check passed: player_stack5.conf is from 11-26 18:05). No code change. 'bases.py find - 3 4000 --out-only' under runs/player.conf finds them, so pairtest arms from empty pair against them without replaying. Own-pool controls for the new key are not made; they get made when an arm needs one (--make-control).
09:48 (architecture agent) fastgpu buffer fix (coordinator: next on the card after f12rep3). luck_v43 = luck_v42's crate copy (bl42) with src/fastgpu.rs flight_cap: db, dv and dfz sized to the request plus 1/8 in steps of 2^20 nodes, not to the next power of two (three sites; G2048_CAPPOW2=1 restores the old sizing; every use needs only cap >= the list, as before). Build queued (bl43/, value 66). v43proof.sh then plays seed 4 chunk 2750 (the chunk luck_v40 could not fit alone) and seed 1 chunk 3750 on the card with PLAYER_BIN=luck_v43 and pairtest's chunk command, cmp with their t_cF.out, and samples the client's card memory. Prediction: both EQUAL; chunk 2750 peaks near 1,400 MiB (luck_v40: over 2,016) with no alloc wait when alone.
10:04 (architecture agent) f12rep3 (data's 529 new free12 certificates, f12_fbn.cs 2,453 against stack5's f12_fb.cs 1,924, 12,000 base games from empty followed to 30720): 0 of 12,000 games differ between s5n and s5 (75.96% both), so the new certificates are never reached in these games; read +0.00 +- 0.00. luck_v43 built at 10:02 (md5 a8874a4a, 43 s).
10:18 (architecture agent) v43proof: luck_v43 on the card, seed 4 chunk 2750 EQUAL to its t_c2750.out (428 s, card peak 678 MiB, 0 alloc waits) and seed 1 chunk 3750 EQUAL to its luck_v40 card t_c3750.out (281 s, peak 682 MiB, 0 waits). So luck_v43 plays luck_v40's bytes on both. But the proof does not show the memory gain: chunk 2750 never made its big request this time (peak 678 MiB under luck_v43, where luck_v40 asked for 512 MiB at once at 05:04 and held 1952), so the size of a flight request depends on the run (how many games' nodes one request gathers), not on the chunk alone; the run-ahead job under luck_v40 peaked 1,950 MiB on chunk 2500 alone at 08:21. Prediction (about 1,400 MiB) wrong: the request it assumed did not come. Review finding: flight_cap's +1/8 headroom makes a list just under a power of two take 12.5% more than the old sizing (nt = 2^26: 1,510 MiB against 1,280). A plain round-up to 2^20 nodes is never larger than the old sizing (0 to 50% smaller); the extra reallocations are one per new maximum (about ln of 351,494 requests, 13 a chunk), a few ms each. Plan: luck_v43b with that rounding, built and proven after data's sq8y probe starts (coordinator: no new jobs before), with G2048_CAPPOW2=1 against 0 on the same chunk to read the peaks side by side. The newcomer gate install is ready for the user: $A/install_gate.sh checks that runs/player.sh is still md5 7931462c and that player.sh.new differs only by the gate, then moves the two files in; 'install_gate.sh undo' puts back the 05:30 copy.
10:19 (architecture agent) luck_v43b prepared, not built (coordinator: nothing before data's sq8y probe starts): bl43b = bl43 with flight_cap a plain round-up to 2^20 nodes, plus G2048_FLIGHTLOG=1 (off by default): each new largest flight list printed with its cap and buffers (db+dv 12 bytes a node, dfz 8 more). v43bproof.sh: seed 5 chunk 2500 and seed 4 chunk 2750, each with G2048_CAPPOW2=1 and 0, FLIGHTLOG on, ALLOCWAIT 120, cmp, card peak and the largest list side by side. Gate decision after this proof: if the new sizing keeps every chunk under about 1 GiB, the gate may not be needed.
10:32 (architecture agent) luck_v43b built at 10:32 (md5 3e3a878f, 35 s); v43bproof queued on the card at 64 (4 runs: seed 5 c2500 and seed 4 c2750, CAPPOW2 1 and 0). The drain is lifted (coordinator); data's probe will come back under 14 GB.
11:01 (architecture agent) v43bproof result (luck_v43b, md5 3e3a878f): all four runs EQUAL to the chunk's t_cF.out, 0 alloc waits. Seed 5 c2500: CAPPOW2=1 405 s, peak 684 MiB, largest list 450,624 nodes; CAPPOW2=0 291 s, peak 682 MiB, largest list 528,025. Seed 4 c2750: CAPPOW2=1 306 s, peak 874 MiB, largest list 527,921; CAPPOW2=0 293 s, peak 678 MiB, largest list 483,798. Every arm allocated the same flight cap, 1,048,576 nodes (db+dv 12 MiB, 20 MiB with dfz), so the 874 MiB came from buffers v43b does not touch (hash table and move lists, also power-of-two). The big request did not come in any run, so the gain is shown by arithmetic only: a list just over 2^25 nodes takes 1280 MiB with power-of-two sizing and 660 MiB with v43b (cap 34,603,008). The cliff arm that reached 1952 MiB would peak near 1330 MiB, about 1400 with the 64 MiB it was waiting for. Gate judgment: v43b does not keep a cliff chunk under 1 GiB, so the gate is still needed for two clients; one cliff client alone now fits beside the f94 server. Keeping every chunk under 1 GiB needs a cap on the flight list itself (v43c, code reading first).
11:08 (architecture agent) luck_v43c prepared (crate bl43c = bl43b plus G2048_HASHEXACT, default 1: a part that holds only some of the children made on the card sizes its hash table from the exact count of its empty cells, from the ch_ecnt scan moved before the sizing, instead of adding the empty cells of all the children of the request; G2048_HASHEXACT=0 is v43b; FLIGHTLOG also names every buffer growth). Building only (1 core); the card proof waits for the coordinator. Prediction for the build: compiles, about 40 s.
11:10 (architecture agent) luck_v43c built (md5 4dba470b, 39 s, as predicted). Proof prepared, not queued: v43cproof.sh, seed 5 c2500 and seed 4 c2750 with G2048_HASHEXACT 0 and 1, FLIGHTLOG on (hashlog: the largest table the v43b bound asks against the one used; buflog: every buffer growth by name). Prediction: four EQUAL; HASHEXACT=1 never sizes a part past 2^24 slots (192 MiB); a run where the v43b bound asks 2^25 or more (the 874 MiB kind) shows about 190 MiB less peak with HASHEXACT=1. Also prepared: rescue2.sh (cliff rescue on the card with luck_v43b first, ALLOCWAIT 300, then the CPU path; coordinator's order). Finding from the code and the stack5 logs: the cliff waits were for 1 GiB (seed 5 c1000), 512 MiB (seed 3 c3750), 64 MiB (4 times) and 8.5 MiB; 1 GiB and 512 MiB are the hash table key array at 2^27 and 2^26 slots as well as the flight buffers at 2^27 and 2^26, so my 05:xx reading (flight buffers) is not proven; the 8.5 MiB is the depth-2 lists (17,408 nodes).
12:12 (architecture agent) v43bseed queued (coordinator 12:10): runs/player_stack5.conf with PLAYER_BIN=luck_v43b on empty seed 1, 4,000 games as 16 chunks of 250 (pairtest's player.sh line), card, 1 core, value 55; each chunk cmp with its slice of c_5ba50e4da816_empty_4000_1.out, then all 4,000 in order; FLIGHTLOG on; card peak per chunk. luck_v43b has no hash or move-list log (that is v43c's buflog), so those sizes read only from the peak beside the flight cap. Prediction: 16 of 16 EQUAL and the whole base equal; about 300 s a chunk alone on the card, 80 to 95 min in all; peaks 680 to 880 MiB; flight lists under 2^20 nodes in most chunks; a cliff chunk, if one comes, shows a list over 2^25 or a peak over 1.3 GiB.
13:12 (architecture agent) v43bseed: chunks 0 to 2750 (3,000 games) EQUAL to their slices of c_5ba50e4da816_empty_4000_1.out, 273 to 295 s each, card peak 678 to 682 MiB, 0 waits, largest flight lists 429,575 to 537,128 nodes (cap 2^20). Chunk 3000 stuck at 13:0x alone on the card (coordinator 13:09): client 1986 MiB, flight list 1,084,326 nodes (cap 2^21, 40 MiB with dfz), then no room for 8 MiB (dv of the new cap); so about 1.7 GB sat in the other buffers and the gate cannot help. I cancelled the job at 13:11. Next: chunk 3000 on the CPU path (v43bcpu.sh, 2 cores, value 55), and on the card v43c3000.sh: luck_v43c on chunk 3000 with HASHEXACT=0 (ALLOCWAIT 120, buflog names the buffers), then HASHEXACT=1 (ALLOCWAIT 180), then luck_v43b chunks 3250 to 3750. Predictions: CPU chunk 3000 EQUAL in about 70 min. HASHEXACT=0 gets stuck again if the case repeats, and the buflog shows the hash table at 2^26 or 2^27 slots (768 MiB to 1.5 GiB) holding most of the 1.7 GB, with the move lists at 256 MiB. HASHEXACT=1: hash table at most 2^24 slots (192 MiB), peak under about 900 MiB, EQUAL. If the buflog names another buffer (depth-2 lists: 1 KiB a depth-2 node), that one gets the next cap.
13:19 (architecture agent) v43c3000 step 1: luck_v43c HASHEXACT=0 on seed 1 chunk 3000 EQUAL, 297 s, peak 678 MiB, 0 waits: the cliff did not repeat (largest flight list 486,702 nodes against 1,084,326 at 13:0x), so chunk 3000 is not a reproducible cliff case; the flight size depends on how the 250 games' requests happen to meet. Buffers (buflog, largest each): hash table 192 MiB (2^24 slots, the v43b bound equal to the exact one here), move lists 192 MiB (3 x 64; a 4th 64 MiB with the sort), child hash 56, depth-2 lists 32, child list 16, ecnt and elist 8, flight 20. Next: luck_v43d = v43c plus G2048_FLIGHTMAX (default 2^21): the requests merged into one flight stop before their weight (1 a node, 8 per empty cell of a depth-2 node, an upper bound on the list after expansion) passes the limit, the rest waits for the next flight. This caps every buffer sized by the flight, as v43b capped the flight buffers, and it does not need a cliff to recur. Building (1 core). Prediction: compiles, about 40 s.
13:21 (architecture agent) luck_v43d built (md5 89bc8cfd, 58 s). v43dproof queued on the card (1 core, value 55): seed 1 chunk 3000, four runs: defaults; FLIGHTMAX=65536; stress with GPUGATHER 5 ms and no limit and the v43b hash bound; the same stress with the defaults. Predictions: all four that finish are EQUAL to the control's slice. Defaults: about 290 s, peak about 680 MiB, few splits. FLIGHTMAX 65536: many splits, slower (1.2 to 2 times), peak at most 680. Stress without limit: larger flights than the 537k seen in 22 runs, peak above 900 MiB, possibly no room (ALLOCWAIT 120). Stress with the defaults: peak under about 1 GiB.
13:22 (architecture agent) decision: the CPU-path chunk 3000 job (6 GB, about 70 min) blocked data's 12 GB job and math's 14 GB job on the heavy guard, so I cancelled it at 13:22. Chunk 3000 of the luck_v43b seed proof is replayed on the card instead (v43bc3000.sh, 5 min; the cliff did not repeat under v43c), with the CPU path only if it again finds no room. That also makes the whole proof luck_v43b on the card. Prediction: EQUAL, about 290 s, peak about 680 MiB.
13:41 (architecture agent) v43dproof so far. Defaults on chunk 3000: EQUAL, 431 s beside a luck_v43b client (whose chunk 3250 took 454 s beside it), peak 584 MiB, no flight split, hash table 96 MiB (the exact count gave 2^23 slots where the v43b bound asked 2^24). FLIGHTMAX=65536: EQUAL, 727 s, peak 284 MiB, at least 156,000 flights split: the split path is byte-safe under heavy use. Stress without the limit and with the v43b hash bound (GPUGATHER 5 ms): THE CLIFF REPRODUCED. Flight weight 1,197,809 in 23 requests, list 1,121,848 nodes (flight buffers 40 MiB), then one part of 131,072 nodes (12,385 from the host) whose v43b bound is 112,909,448 leaves: 2^27 slots, 1536 MiB of hash table; then the move lists 192 MiB, then no room for 64 MiB at 1950 MiB, the same numbers as the 05:14 cliff (1952 MiB, 64 MiB more). So the cliffs were the hash bound (8 x ce of all the children on every part that holds some of them), not the flight buffers; my 05:xx reading was wrong and v43b's change is harmless but not the fix. The weight of that flight is under the default FLIGHTMAX (2^21), so HASHEXACT is the part of v43d that matters here.
13:49 (architecture agent) v43dproof done. Stress with the defaults (GPUGATHER 5 ms, FLIGHTMAX 2^21, HASHEXACT 1) on chunk 3000: EQUAL, 325 s, peak 708 MiB, 0 waits. It met the same cliff flight (weight 1,215,209 in 23 requests, list 1,139,870 nodes), and on the part where the v43b bound asks 2^27 slots (1536 MiB) the exact count used 13,281,632 leaves: 2^24 slots, 192 MiB. So luck_v43d is equal on all 3 runs that finished (defaults, FLIGHTMAX 65536, stress with the defaults), and it held the cliff flight at 708 MiB against 1950 MiB and no room without the fix. Coordinator's rule (13:2x): v43d replaces v43b for new arm confs and as the next live BIN at the next promotion; its own seed-1 proof (v43dseed.sh) is queued now on the card, 1 core, value 55. Prediction: 16 of 16 chunks EQUAL and the 4,000 in order equal to the base; about 280 to 300 s a chunk alone on the card, more beside another client; peaks 580 to 710 MiB; flights split rarely or never.
13:54 (architecture agent) v43bseed RESULT: luck_v43b on empty seed 1, all 16 chunks on the card (chunk 3000 from the 13:48 replay: EQUAL, 287 s, peak 678 MiB), each EQUAL to its slice, and the 4,000 games in order byte-equal to c_5ba50e4da816_empty_4000_1.out (md5 c7c3a7d8 both). Solo chunks 273 to 295 s, beside another client 326 to 454 s; peaks 678 to 682 MiB except the 13:0x cliff try (1986 MiB, cancelled). Prediction (16 of 16) held, with one cliff try on the way. v43dseed (luck_v43d, same proof) is running since 13:49.
13:56 (architecture agent) DESIGN NOTE: card memory of one luck_v43d client (src/fastgpu.rs serve(); bl43d crate; the defaults G2048_FLIGHTMAX=2^21, G2048_HASHEXACT=1, G2048_GPUCHUNK=2^17 from qrun). Every buffer grows only, so its bound is the largest request it can see.
- The flight. Requests are merged until their weight would pass FLIGHTMAX: a node weighs 1, a depth-2 node 8 per empty cell (its children before the dedup). A chance node after a legal move has at least one empty cell, so a depth-2 node weighs at least 8. The first request of a flight is always served, so one request alone can pass the limit; single requests seen are under 80,000 nodes. The list on the card nt (depth-1 nodes plus unique children) is at most the weight.
- Flight buffers db, dv, dfz: 20 bytes a slot, cap = nt rounded up to 2^20 (v43b). Bound 2^21 slots: 40 MiB.
- Hash table dk, dhv (dlist with GPUPACK): 12 bytes a slot (16), size = next power of two above 8 x the exact empty cells of the part (HASHEXACT: the ch_ecnt scan runs before the sizing). A part holds at most 2^17 nodes of at most 15 empty cells: 15,728,640 leaves, 2^24 slots, 192 MiB. The old bound added 8 x the empty cells of all the children of the flight to every part that holds some of them: 2^27 slots, 1536 MiB in the reproduced cliff (stress run, 13:43).
- Move lists dmine, drew, dlp, and dlp2 with the sort: 512 bytes a node each, next power of two of the part: 64 MiB each, 256 MiB.
- Empty-cell count and list dcnt, del: 68 bytes a node, next power of two of the part: 8.5 MiB.
- Depth-2 lists d2b, d2f, dcnt3, dcref, dcrew, dout2: 1048 bytes a depth-2 node, rounded to 1024 nodes. At most weight / 8 = 2^18 depth-2 nodes: 262 MiB (32 to 37 MiB seen).
- Child list dch, dchf: 16 bytes a slot, next power of two of the children; the card dedup path takes at most 2^20 children: 16 MiB. Child hash ddk and five arrays: 28 bytes a slot, next power of two of 2 x children: 2^21 slots, 56 MiB.
- Fixed: CUDA context and kernels, about 100 MiB (678 MiB measured minus the 580 MiB of buffers above at their usual sizes); the weights come from the f94 server (CUDA IPC), 0 MiB.
- Sum of the bounds: about 930 MiB, so one client stays under 1 GiB whatever its flights. Measured under v43d: 284 to 708 MiB, 708 on the reproduced cliff flight (list 1,139,870 nodes). Two clients at the bound fit beside the f94 server (5726 + 2 x 930 = 7,586 of 8,188 MiB).
CPU path: the changed code is the body of serve() (lines 91 to 408 of bl43d/src/fastgpu.rs) and five helpers called only from it (flight_cap, flight_note, buf_note, flightlog, buf_flight; grep finds no other caller in src/). serve() runs only in the thread GpuNodes::start_folded spawns, which only Flight::from_args_folded calls, and that returns None without --gpuflight. player.sh passes --gpuflight only when PLAYER_FLIGHT is not 0, and flight_pool() also acts only on --gpuflight. diff -rq bl42 bl43d: src/fastgpu.rs is the only changed file (kernels, Cargo.toml and Cargo.lock equal). So the CPU path (PLAYER_FLIGHT=0, --fold) of luck_v43d runs no changed line: it is luck_v42's CPU path. G2048_FAKEGPU=1 (the CPU stand-in for the card) is also outside serve() and unchanged.
13:58 (architecture agent) v43dseed stopped at the chunk boundary (coordinator: Lean's ring dry start, 14 GB, goes first; no card jobs from me until the ring has run and Lean reports). Done: chunk 0 EQUAL, 258 s alone on the card (luck_v43b 284 s on the same chunk at 12:17), peak 682 MiB, largest flight weight 1,004,188 in 19 requests, list 496,782, no split. v43dseed.sh is now resumable (a chunk whose output holds 250 games equal to its slice is kept); to resume: runs/qrun.sh speed 1 6 --gpu 900 --gshared f94:5800 --shared f94:6 --value 55 --est 5400 -- bash $A/v43dseed.sh >> $A/v43dseed.txt.
15:12 (architecture agent) Lean 15:12: the ring solve ended at 15:09 and its 12 GB is free; Lean's next jobs are the ring's arm play on the CPU path (4 cores, 5 GB) and later u8x (10 GB). v43dseed resumed on the card (1 core, 6 GB, value 55), keeping chunk 0. Prediction as at 13:49: the 15 other chunks EQUAL, the 4,000 in order equal to the base, about 260 to 300 s a chunk alone, peaks 580 to 710 MiB.
15:14 (architecture agent) v43dseed running again since 15:12 (speed_1127_151240_3550806). yieldseed.py watches it (coordinator's condition): when a job of 10 GB or more is queued and waits on memory or the heavy guard (Lean's u8x and option 3 solve), the seed job is stopped at its next chunk boundary and resumed once that job has ended.
16:20 (architecture agent) v43dseed RESULT: luck_v43d on empty seed 1, 16 of 16 chunks EQUAL to their slices and the 4,000 games in order byte-equal to c_5ba50e4da816_empty_4000_1.out (md5 c7c3a7d8 both), 66 min from 15:12 (chunk 0 from 13:53). Alone on the card: 258 to 274 s a chunk, mean 266.5 s (luck_v43b 273 to 295 s), peaks 582 to 682 MiB, 0 alloc waits, no flight split; largest flight weights 0.81 to 1.11 million in 17 to 23 requests, lists 0.48 to 0.50 million. Card use while it ran alone (planner util, 48 samples, 15:20 to 16:10): mean 68%, 8 to 80%; the client used about 1.0 thread. Prediction held. With luck_v43b's whole-seed proof (13:53) both builds now carry a 4,000-game proof.
16:21 (architecture agent) tput.sh queued (coordinator 16:08 point 3: what cuts the time of the stack6 arm, 5 seeds x 4,000 games against cached controls, with byte-equal play). One card job, 3 cores, --gpu 1900 so it runs alone on the card; luck_v43d, runs/player_stack5.conf, seed 1, every output cmp with its slice of the base. Sets: one client (250 games, 3 cores free: the threads question); two clients; one client at FLIGHT 512 on 500 games; two such; one client at G2048_GPUCHUNK 65536; three clients at 65536 (at 131072 a third client does not fit: about 2050 MiB beside the f94 server, about 680 a client). Predictions: all EQUAL. One client about 266 s (threads do not help: the client used about 1.0 thread with 2 to 4 free), 3,400 games/h at 68% card use. Two clients 1.3 to 1.4 times that, card about 90%. FLIGHT 512 one client 1.1 to 1.2 times. GPUCHUNK 65536 one client within 10% of 131072, three clients 1.4 to 1.5 times one client. The best set gives the stack6 arm (20,000 games) in about 4 to 4.5 h of card against about 5.9 h at one client.
16:23 (architecture agent) tput.sh cancelled before it started: the planner gives a shared-weight card job 1 core (CLIENT_CORES), so three clients inside one job would share one core and the multi-client sets would not read the arm's setup. Replaced by tdrive.sh: each client is its own card job (tclient.sh, 1 core, 6 GB, value 55, --gpu 930, or 600 at GPUCHUNK 65536), sets one after another, same sets and predictions as at 16:21. The threads question reads from the 2026-11-23 note in q.py (two clients on 2 cores each against 1 core each: no gain over 70 minutes) and from the client's own thread use (about 1.0).
16:35 (architecture agent) client-count read blocked: the planner gives each card client 2 cores while cores are free, and with math_1127_154720 on 4 cores the second client of two1 waited for cores and ran after the first (c0 309 s alone, c250 started 16:33). So the two- and three-client sets would read nothing now; I dropped them (tdrive2.sh keeps the single-client sets FLIGHT 512 and GPUCHUNK 65536) and they come back when the cores are free. Fork replay (coordinator 16:3x): luck already has the mode, --follow TRACE:OUT:LO (scheduling agent 2026-11-23): the moves under LO are replayed from the control's --trace --tracex file with the game's own spawn generator (each board checked against the trace), the luck bands under LO are copied from the control's out line, the search runs from the first board at or above LO. State a forked game needs: board, moves, score (replayed), the spawn generator's position (kept by replaying the spawns), the luck bands under LO (from the out line). Carried search state: the per-game tables of the card search (GS.tb t1, t2, cleared only past 2,048 entries) and the thread caches hold values keyed by board and depth, and the thread caches already mix games in a run-dependent order with equal bytes run to run; the other loop state (aftershock window, the 50-move cooldown rings, the env counters, MSMISS, U6LOG) feeds only logs or options neither stack5 nor stack6 sets. The cached stack5 controls are out-only, so one replay per seed that writes the trace is needed; it can stop each game at 31744 (--pstop 31744), so it costs only the play under 31744. forkA.sh (queued after tdrive2's two sets): seed 1 chunk 0: trace run, follow stack5 (against the control slice), full stack6 from empty, follow stack6 (against that). Predictions: both follows EQUAL; trace run 0.55 to 0.7 of a full chunk (266 s); a follow 0.3 to 0.45 of it plus about 15 s of start.
16:52 (architecture agent) tput reads (luck_v43d, stack5, seed 1, one client a time; every output EQUAL to its base slice): FLIGHT 256 on 250 games 259 s, 3,474 games/h, card use 69%, peak 678 MiB (alone again: 309 s and 301 s while math's job ran on 4 cores). FLIGHT 512 on 500 games 539 s, 3,339 games/h, card 70%, peak 732: larger flights do not help (the card waits about 30% of the time on the client's own serial host work, whatever the flight size). GPUCHUNK 65536 on 250 games 255 s, 3,529 games/h, card 61%, peak 450 MiB: same speed at two thirds of the memory, so three or four clients fit beside the f94 server (2,050 MiB) where two fit at 131072. Threads: the client uses about 1 thread of the 2 to 4 it gets (0.9 to 1.04 in the planner samples), so more threads per client cannot help; the 2026-11-23 trial (2 cores against 1 a client) found no gain over 70 min. Open: the two-, three- and four-client reads at GPUCHUNK 65536 need free cores (each card client takes 2 cores when it can, 1 at the least); predicted 1.3 to 1.45 times one client's 3,500 games/h, with the card near 95%.
17:06 (architecture agent) fork replay read, seed 1 chunk 0 (forkA.sh, luck_v43d, --follow at 31744): follow stack5 EQUAL to the control slice, 12 s against 266 to 276 s from empty (22 times faster); full stack6 from empty 299 s, 10 of 250 game lines differ from stack5; follow stack6 from the stack5 trace EQUAL to that full run, 13 s. The prediction (0.3 to 0.45 of a chunk) was far too high: 14,155 of about 14,700 moves a game are under 31744 and are replayed, not searched. So the carried search state (card per-game tables, thread caches) does not break equality, as the read of the code said. The trace run costs a full chunk (276 s with --pstop 31744; the late moves are cheap), so the trace is a one-time cost per seed; zstd -19 makes it 3.7 times smaller (15 MB a chunk). The data disk /mnt has 46 GB free, under its 50 GB floor (not my files); my 55 MB trace left it, traces go to / (scratchpad traces/). Next, fork1seed.sh (queued 17:06): the stack6 arm's seed 1 from empty with --trace --tracex (its result and the seed's trace at no extra cost), then forked 4,000-game seeds of stack5 (against the whole control) and stack6 (against the full run). Prediction: both EQUAL; a forked seed 3 to 5 min against about 75 min.
17:10 (architecture agent) RECIPE, forked late arm (for Lean, data and every late arm): runs/qrun.sh ROLE 1 7 --gpu 600 --gshared f94:5800 --shared f94:6 --value V --est 600 -- env G2048_GPUCHUNK=65536 bash runs/forkarm.sh CONF SEED LO OUT [GAMES FIRST]. The control trace is out/fork/sSEED/t_c0.zst .. t_c3750.zst: the whole-game --trace --tracex trace (zstd) of a from-empty run that plays as stack5 under LO, which is the traced stack6 arm (seed 1 after fork1seed.sh's whole-seed proof, about 18:30; seeds 2 to 5 as traceseed.sh finishes them, two at a time). The luck bands under LO come from the cached control c_5ba50e4da816_empty_4000_SEED.out, so OUT is compared with that control, and the luck-adjusted read is as usual. LO is the largest multiple of 1024 at or below the lowest tile sum where the arm can change a move or a value that luck reads: u8x, sqX and their stores 31744, the 16384-carry table 15360. luck does not check that the arm plays as stack5 under LO, so a new kind of change gets one from-empty chunk compared with its forked chunk first (FIRST 0, GAMES 250, about 5 min). A forked chunk at 31744 takes 12 s against 266 to 299 s from empty.
17:10 (architecture agent) fork at 15360, prediction (coordinator decision 4: the 16384-carry table changes play from 15360): the seed-1 chunk-0 trace (whole games, 14,594 moves a game) has 47.6% of the moves under 15360, 50.7% under 16384, 75.6% under 24576, 94.0% under 30720, 97.0% under 31744. At 31744 the fork took 4.5% of a chunk's time for 3.0% of the moves (start included). So at 15360 the fork searches 52.4% of the moves: predicted 0.5 to 0.6 of a full chunk (130 to 160 s a chunk, 35 to 43 min a seed), EQUAL for stack5 against the control and for stack6 against its full chunk. forkB.sh queued, waits on the heavy guard beside math_1127_154720 (10 GB).

## 2026-11-27 17:40: new architecture agent (the user replaced the agents; files in scratchpad arch2/)

17:40 (architecture agent 2) Read in: the head of this file, the newest sections, the board, today's journal, the predecessor's scripts. In flight and kept as they are: fork1seed.sh (stack6 seed 1 from empty with traces, chunk 750 of 3750 at 17:31), forkB.sh (fork at 15360: stack5 EQUAL in 252 s, stack6 running), seeds25.py (waits for the seed-1 proof, then traceseed.sh for seeds 2 to 5 at value 57, two at a time). 16 ideas are in IDEAS_1125.md (heading "Architecture, 2026-11-27 (new agent)").
Reading of the fork numbers: the fork at 15360 took 252 s against 266 s from empty, and the fork at 31744 took 12 s. So the moves under 15360 (47.6% of the moves) cost about 5% of a game and the moves from 31744 under 5%: about 90% of the card time of a game sits between 15360 and 31744. A mid-game arm gains almost nothing from the fork at its LO.
Bold line: the merge-back fork (ideas 1, 2, 4, 7). board.rs spawn takes the 2 or the 4 from the low 16 bits of one random number per move, whatever the board. So the two arms of a pair see the same 2 or 4 at the same move number, and their tile sums are equal at the same move number while both live. When the arm's board equals the control's board at the same move number, and the arm does not act from there on, the rest of the game is the control's game. A fork that tests this at band starts replays the rest from the trace and copies the luck bands of those whole bands from the control's line: same bytes as a full run, and no card time after the merge.
First measurement, mm1.sh (queued 17:42, value 58, one card client, about 10 min): the merge map of three window arms on seed 1 chunk 0 (250 games), each forked at its LO with its own trace, compared move by move with the control's trace (arch2/mergemap.py). p16: --plysum 15360:16384:1 (one ply more in the last 1024 before the 16384, a stand-in for the 16384-carry table). n13: stack5 without st13c (23552 to 25088). p29: --plysum 28672:29696:1.
Predictions, written before the run. p16: nearly every game leaves the control inside the window (over 90%). Merged again at the band start 17408: 25 to 50% of the games that left. Merged at some band start before 31744: 50 to 75%. n13: 40 to 70% of the games leave in the window, 20 to 40% of them are merged at 26624 and 40 to 60% before 31744. p29: over 80% leave, 30 to 50% merged before 31744 (less room to come back). Reason for the hope: after a large merge the board is small and the policy packs it, so the board is nearly a function of the tile sum, and the tile sums are equal. Reason for doubt: the new tile goes on the k-th empty cell, so boards that differ by one cell get their tiles on different cells (idea 4 is the cure if the map shows this).
17:48 (architecture agent 2) MERGE MAP READ (mm1.sh, seed 1 chunk 0, 250 games, luck_v43d forked at each LO with its own trace; readers arch2/mergemap.py, stretches.py, unmerged.py). The prediction was far too low for the 16384 window and about right late.
| arm | window | games that leave the control | merged at the first band start after the window | merged at 2 band starts after | merged before 31744 | arm's moves after LO on another board than the control's | pairs with another outcome |
| p16 (--plysum 15360:16384:1) | 15360 to 16384 | 246 of 250 | 210 of 241 (87%) at 16384 | 217 (90%) at 17408 | 223 of 246 (91%) | 11.9% | 7 (1 gained, 6 lost) |
| n13 (stack5 without st13c) | 23552 to 25088 | 243 | 50 of 235 (21%) at 25600 | 168 (72%) at 26624, 202 (86%) at 27648 | 205 of 243 (84%) | 39.6% | 16 (6 gained, 10 lost) |
| p29 (--plysum 28672:29696:1) | 28672 to 29696 | 238 | 61 of 238 (26%) at 29696 | 224 of 236 (95%) at 30720 | 225 of 238 (95%) | 42.9% | 2 |
Facts. (1) A game that has merged stays merged: 0 of 653 merged games leave again before 31744. (2) Inside its window an arm plays another move than the control on 1.65% (p16), 8.8% (n13), 5.5% (p29) of the control's boards, and each time it is away for a stretch: median 92 moves for p16 (the small tiles collapse about every 200 of tile sum, and then the two boards are one board again), 944 for n13 (it waits for the 8192 to be made), 236 for p29 (it waits for the 2048). So the time to merge back grows with the largest tile that differs: the difference dies when the cascade that eats that tile runs. (3) The games that never merge are mirror images. At 20480 the 19 unmerged pairs of p16 are 15 with the large tiles mirrored and 4 exact mirror images; at 30720 the 27 unmerged pairs of n13 are 24 and 3. p29 has none (no large tile is placed in its window). So after a deviation near a large merge about 8 to 12% of the pairs go on in another orientation of the board, and from there the two arms see independent luck although they are the same game up to symmetry.
What it gives. (a) Cost: with the merge-back fork an arm pays its window plus the unmerged tails: by move counts p16 about 20% of its fork at LO, n13 about 55%, p29 about 60%. (b) Noise: the mirrored pairs are noise only. A mirrored pair has two independent ends (about 0.3 of them differ), so of p16's 7 pairs with another outcome about 6 are expected from its 19 mirrored pairs alone, and of n13's 16 about 8 from its 27. A spawn rule that is the same in every orientation (G2048_SPAWN, idea 4: the tile is placed in the board's canonical orientation) makes a mirrored pair evolve as mirror images, so it merges up to symmetry and ends the same. Prediction, written now: with G2048_SPAWN=2 in both arms, p16's pairs with another outcome fall from 7 to 3 or fewer of 250, n13's from 16 to 10 or fewer, and the pairs unmerged up to symmetry at 30720 fall under 4%.
Build: luck_v43e = bl43d + arch2/patch_v43e.py (--follow TRACE:OUT:LO:HI and G2048_SPAWN=0|1|2; default 0 is board.rs spawn). Checks to run: v43e without options equals v43d bytes; each window arm with :HI equals its fork at LO byte for byte.

### The law under G2048_SPAWN (17:57, architecture agent 2; coordinator's condition of 17:55 before any control is played under it)

The rule (scratchpad arch2/spawnc.rs, to become src/spawnc.rs; luck_v43e reads G2048_SPAWN=0|1|2, 0 is board.rs spawn and the default).
Let x be an afterstate with n >= 1 empty cells. S = the 8 symmetries of the square in the fixed order of net::syms. q(x) = the largest of the 8 images of x as a u64, and s(x) = the first symmetry in that order whose image is q(x). Both are functions of x alone.
- Tile, every mode: a 4 when the low 16 bits of the move's first word w are under 6554, as in board.rs.
- Cell, mode 1: k = floor(hi32(w) n / 2^32), the k of board.rs. The tile goes on the k-th empty cell of q(x) and the board is turned back by the inverse of s(x).
- Cell, mode 2: the move reads 16 more words Z_0 .. Z_15 from the game's generator, one per cell of q(x), on every board. The tile goes on the empty cell of q(x) with the largest Z (the lowest cell among equal Z) and the board is turned back.
Assumption R, the one board.rs spawn already needs: the words of the game's generator are independent and uniform on 2^64.

Claim 1 (the 4). P(4) = 6554/65536 on every board in every mode. It is the same test on the same 16 bits. In modes 0 and 1 the cell reads only the high 32 bits of w, in mode 2 it reads other words. So the tile is independent of the cell.
Claim 2 (the cell, mode 1). s(x) maps the empty cells of x one to one onto the empty cells of q(x). So P(tile on cell c of x) = P(k = the rank of s(x)(c) among the empty cells of q(x)). k has the law of board.rs: each value has probability floor(2^32/n) / 2^32 or one count more. So each empty cell has probability 1/n to within 2^-32, exactly as under board.rs (exactly 1/n for n = 1, 2, 4, 8, 16). Only which cells get the extra count changes.
Claim 3 (the cell, mode 2). The Z of the n empty cells of q(x) are independent and uniform. Given that no two are equal, each of the n! orders has the same probability, so each empty cell holds the largest with probability 1/n. Two are equal with probability at most n(n-1)/2 / 2^64 < 7e-18. So each empty cell has probability 1/n to within 7e-18.
Claim 4 (boards with a symmetry of their own). When two or more symmetries give the same q(x), the first in the fixed order is taken. s(x) is still one fixed bijection that depends on x alone, and claims 2 and 3 use nothing else. So the cell is uniform on these boards too. What a tie can lose is only that the rule commutes with that symmetry of the board, which matters for the coupling of two arms and not for the law.
Claim 5 (the game). The move of the player depends on the board alone, and the new tile on the afterstate alone through claims 1 to 4. So the chain of boards of one arm has the same transition probabilities as under board.rs, to within 2^-32 per cell (mode 1, as board.rs itself) or 7e-18 (mode 2). Every statistic of one arm (win rate, stage losses, luck columns, which use 1/n and 6554/65536) has the same law. Old and new controls are samples of the same game. What changes is only the joint law of two arms that share a generator.
Claim 6 (what the rule is for). For a symmetry r and a board x without a symmetry of its own: q(r(x)) = q(x), the chosen cell of q is the same, so spawn(r(x)) = r(spawn(x)) with the same words. Two arms on mirror images get mirror images.
Number of words per move: 1 in modes 0 and 1, 17 in mode 2, on every board. So two arms that share a generator read the same words at the same move number in every mode, and their tile sums stay equal.

Checks asked from mathematics (a47cbdc4c1d8a053a): claims 1 to 5, in Lean if it is short. Empirical checks (arch2/spawnchk, built with luck_v43e): (a) on the afterstates of real games, many spawns per board from a generator of its own: the rank of the chosen cell among the empty cells against uniform (chi-square by number of empty cells and by orientation class, the boards with a symmetry of their own as their own class), the share of 4s by class, and whether the rule commutes with each of the 8 symmetries; (b) the same tally on the spawns that games played under the rule really got; (c) the win rate of seed 1 (4,000 games, stack6) under the new rule against the old rule's seed 1.
18:03 (architecture agent 2) The law under G2048_SPAWN: mathematics has checked claims 1 to 5 (its message of 18:02; Lean file M/SpawnCell.lean for the arithmetic of claim 2, n = 1 to 16). Amendments from it, adopted here:
- Claim 2 in numbers: the largest deviation of a cell from 1/n is 2.17e-10 (n = 15); the total variation to the uniform cell is at most 6.7e-10 a move.
- Claim 3: a tie has probability at most 105 / 2^64 = 5.7e-18 (an afterstate has at most 15 empty cells).
- Claim 5 reworded: one arm's game has the same law to within 1.0e-5 of total variation per game in mode 1 (6.7e-10 a move, about 15,000 moves), which is the distance board.rs itself has to the uniform rule. Mode 0 and mode 1 differ by at most 2e-5 on any event of one game, 0.002 points on a win rate. Mode 2 is within 1e-13. The premise needed is only that the player reads no word of the game's generator. Checked in luck.rs (bl43e): the game's generator is read by new_game at the start and by the spawn (four call sites: the two replays of --follow and the two branches of the move loop, one spawn per move). The --rollout branch has its own generator seeded from the seed, the game, the move number and the rollout number, and --walk has its own too. So mode 2 reads 17 words a move in every game.
- Claim 6 holds on every board in this form: two arms on mirror images get mirror images after the spawn; on a board with a symmetry of its own the symmetry that relates the two boards may change. So two arms are compared up to all 8 symmetries (the canonical form), which is what arch2/symcmp.py and rbread.py do. A mirrored pair can split only at the player, when its move on a mirrored board is not the mirrored move.
Empirical check (a), done (arch2/spawnchk sim, CPU, on the 3.65 million afterstates of seed 1 chunk 0 and the 3.69 million of chunk 250; a generator of its own; reads by arch2/spawnchk_read.py):
| rule | spawns | share of 4s (6554/65536 = 0.100006) | cell rank against uniform, chi-square / degrees of freedom, p | by cell of the board, p | rule commutes with the 8 symmetries |
| 0 (board.rs) | 29.2 M | 0.09995, p 0.35 | 864.0 / 877, p 0.62 | 0.91 | not tested (it does not) |
| 1 | 29.2 M | 0.09997, p 0.49 | 816.1 / 877, p 0.93 | 0.95 | 29,184,464 of 29,185,328; the 864 others all on boards with a symmetry of their own |
| 2 | 29.2 M | 0.09997, p 0.57 | 961.6 / 877, p 0.024 | 0.93 | 29,184,500 of 29,185,328; the 828 others all on such boards |
| 2, 40 spawns a board | 145.9 M | 0.10001, p 0.97 | 910.9 / 877, p 0.21 | 0.99 | same |
| 2, chunk 250, 24 spawns a board | 88.6 M | 0.09997, p 0.29 | 885.4 / 885, p 0.49 | 0.27 | same |
The p of 0.024 in the first run of rule 2 did not come back with five times the spawns nor on other games, so it was chance. By orientation class (the 8 symmetries and the boards with a symmetry of their own, 248 afterstates of 3.65 million) no class stands out (the lowest of 45 class p-values is 0.007, expected for 45). So the cell is uniform and the 4 keeps its share on real boards under both rules. Checks (b) and (c) need games played under the rule: (b) comes with the control chunk of mm2.sh, (c) is one seed of 4,000 games.
Mirror pairs under the old rule (arch2/rbread.py on the mm1 runs): a pair whose two boards are the same up to symmetry at a band start is the same game. Counting it as 0: p16 -2.00 +- 1.05 becomes -0.80 +- 0.80 (16 such pairs, 3 with another outcome; variance ratio 1.73); n13 -1.60 +- 1.60 becomes -1.20 +- 1.44 (9 pairs, ratio 1.23); p29 has none. Most pairs in another orientation are not exact mirror images under the old rule (n13: 21 pairs whose large tiles are mirrored and whose small tiles differ, 7 with another outcome), because their luck already differs. Those are the pairs the new rule should bring back together.

### The merge-back fork is proven: runs/forkwin.sh, luck_v43e (18:07, architecture agent 2)

luck_v43e = the bl43d crate (luck_v43d) + arch2/patch_v43e.py on src/bin/luck.rs + the new file src/spawnc.rs (and "pub mod spawnc;" in src/lib.rs) + src/bin/spawnchk.rs. Crate copy arch2/bl43e, binary M/bin/luck_v43e, md5 6251b1543518. Two additions, both off by default: --follow TRACE:OUT:LO:HI[:TOP] and G2048_SPAWN=1|2.
Proof (mm2.sh part A, seed 1 chunk 0, 250 games, luck_v43e against the forks at LO played by luck_v43d at 17:35 to 17:41). The work is counted in chance nodes sent to the card (requests times nodes per request, from the --gpuflight line), because the card was shared and wall times of different runs do not compare.
| arm | --follow | result | games merged back | chance nodes, fork at LO | chance nodes, merge-back | factor |
| p16, stack5 --plysum 15360:16384:1 | 15360:16384:31744 | EQUAL to the fork at LO | 223 of 250 | 787.5 M | 204.4 M | 3.85 |
| n13, stack5 without st13c | 23552:25600:31744 | EQUAL | 205 of 250 | 339.7 M | 194.1 M | 1.75 |
| p29, stack5 --plysum 28672:29696:1 | 28672:29696:31744 | EQUAL | 225 of 250 | 269.4 M | 219.8 M | 1.23 |
The three EQUAL also show that luck_v43e without the new options plays luck_v43d's bytes on these arms (search from LO, tables, luck columns).
(TOP = 31744 only because the trace of seed 1 is the stack6 arm's and these three arms were stack5's: the replay had to stop where stack6 and stack5 part. An arm built on stack6 needs no TOP.)

CORRECTION of my 17:40 reading of the cost of a game. I wrote that the moves under 15360 are about 5% of the card time, from the fork at 15360 taking 252 s against 266 s from empty. That was wrong: the 252 s were measured while fork1seed ran on the same card, and the 266 s alone. By chance nodes, which do not depend on the neighbours: a chunk from empty sends 1,289.9 M (full6_c0), the fork at 15360 sends 709.3 M, the fork at 31744 sends 26.2 M. So the moves under 15360 are 45% of the work (47.6% of the moves), 15360 to 31744 is 53%, and from 31744 on 2%. The work per move is about even up to 31744. The fork at 15360 saves 45%, as its move count says. The merge-back factors above are in chance nodes and stand.

RECIPE, an arm that acts in one carry window (or any band of tile sum), on top of stack6:
  runs/qrun.sh ROLE 1 7 --gpu 600 --gshared f94:5800 --shared f94:6 --value V --est 900 -- env G2048_GPUCHUNK=65536 bash runs/forkwin.sh CONF SEED LO HI OUT [GAMES FIRST [luck args]]
- CONF: the arm's conf, stack6 (runs/player_stack6.conf) plus the change. Extra luck arguments go after FIRST (for example 4000 0 --plysum 15360:16384:1).
- LO, HI: multiples of 1024 around the tile sums where the arm can change a move or a value. For the carry at c with a window that opens up to 256 under it: LO = c - 1024 (16384: 15360; 24576: 23552; 28672: 27648; 30720: 29696; 31744: 30720), HI = c + 1024. A wider HI is always safe and costs little; a HI that is too low gives wrong games, because a merged game no longer asks the arm.
- Control: the traced stack6 arm from empty, out/fork/sSEED/t_cF.zst and out/fork/stack6_empty_4000_SEED.out (seed 1 after fork1seed's proof, about 18:40; seeds 2 to 5 as traceseed.sh ends them). OUT is paired with that stack6 file line by line (luckfit --pair).
- First use of a new kind of arm: one chunk (GAMES 250, FIRST 0) through forkwin.sh and the same chunk through runs/forkarm.sh CONF SEED LO (with FORK_BIN=M/bin/luck_v43e and FORK_CONTROL... see the header of forkwin.sh), cmp the two files. Then the seeds.
- Cost in chance nodes against the fork at LO: 3.9 times less for the 16384 window, 1.75 for the st13c band, 1.2 for a window at 28672. Against a run from empty the 16384 window is 6.3 times less (204 M against 1,290 M a chunk). Memory: the whole traces of the games played stay in RAM, 0.24 MB a game.
- What the log says: "luck | --follow: N of G games merged back into A's game at a band start from tile sum HI on".
- Reading a pair: a game that merged back has difference exactly 0. The pairs that never merge are mostly the same game in another orientation (merge map, 17:52), so with the present spawn rule compare the two boards up to symmetry (arch2/rbread.py does it from the two traces) before reading their outcomes.

### To merge into the repo tree: the card build's sources (18:19, architecture agent 2; nothing merged yet, the coordinator commits)
The repo's src/ is behind the binaries in play. From the crate copy arch2/bl43f (= bl43d + my changes):
1. src/fastgpu.rs: the v43b to v43d card sizing (flight_cap, G2048_HASHEXACT, G2048_FLIGHTMAX; SPEED.md 09:48 to 13:56). Proven with luck_v43d on a whole seed (16:20). Copy the file over the repo's.
2. src/bin/luck.rs: one line of bl43d (the G2048_ENVUM assert that allows G2048_BLIST=I:live) plus arch2/patch_v43f.py (it applies to the repo's file as it is: checked 18:19). It adds --follow with windows, --fplain, G2048_SPAWN, G2048_ARR. patch_v43e.py is the proven subset (one window, G2048_SPAWN).
3. src/spawnc.rs (new) and "pub mod spawnc;" at the end of src/lib.rs; src/bin/spawnchk.rs (new).
The repo's src/blku.rs is newer than the crate copy's (Lean's lin_feats of today); keep the repo's. Techniques has its square rule as scratchpad tech2/patch_sq.py (insertions between marks, byte check with the rule off passed at 24576 on 250 games); it applies on top of either luck.rs. Order when all are in: bl43d line, patch_v43f.py, patch_sq.py, then one chunk from empty against the control with every new switch off.

### The spawn rule measured: mirrored pairs end the same (18:25, architecture agent 2; mm2.sh part B, G2048_SPAWN=2)
Setup: seed 1 chunk 0 (250 games), stack6. Old rule: the control is the traced stack6 arm (191 wins), the arms are forked from it with the merge-back fork. New rule: the control is stack6 from empty under G2048_SPAWN=2 (ctl2, 195 wins, 1,298.2 M chance nodes against 1,289.9 M), the three arms are forked from its trace under the same rule. The two rules give different games, so the two rows of each arm are two samples of 250 pairs.
| arm | rule | games merged on the control's exact board | pairs with another outcome | plain paired difference | pairs with the same outcome, moves, score and last tile sum |
| p16 (one ply deeper in 15360 to 16384) | old | 223 | 7 (1 up, 6 down) | -2.00 +- 1.05 | 227 |
| p16 | new | 216 | 1 (0 up, 1 down) | -0.40 +- 0.40 | 245 |
| n13 (stack6 without st13c) | old | 205 | 16 (6 up, 10 down) | -1.60 +- 1.60 | 212 |
| n13 | new | 213 | 8 (3 up, 5 down) | -0.80 +- 1.13 | 234 |
| p29 (one ply deeper in 28672 to 29696) | old | 235 | 2 | +0.00 +- 0.57 | 247 |
| p29 | new | 235 | 1 | +0.40 +- 0.40 | 249 |
The variance of the paired difference falls 6.9 times for the 16384 window and 2.0 times for the st13c band (ratio of the squared errors; small counts, so the mechanism below is the firmer evidence). Predictions of 17:52: p16 from 7 to 3 or fewer (1), n13 from 16 to 10 or fewer (8), pairs unmerged up to symmetry under 4% (p16: 1 pair of 250, n13: 0). All three held.
The mechanism, pair by pair (arch2/rbread.py, mirluck.py). Under the new rule the pairs that do not stand on the same board stand on mirror images: p16 216 same board, 30 mirror images, 1 neither, 3 where one arm ended before; n13 213, 24, 0 and 13. Of the 55 mirrored pairs 54 have the same outcome (under the old rule the mirrored and near-mirrored pairs gave 3 of 16 and 10 of 30 other outcomes). The pairs left with another outcome are the arm's real effect: games where one arm died in or near the window (p16 1 of 3, n13 7 of 13).
The player is not the same to the digit in a mirrored position: of 31 mirrored pairs of p16 only 9 stay mirror images move by move to the end; 22 split somewhere (the move on the mirrored board is not always the mirrored move, from the order of the f32 sums) and come back, and their luck bands differ from the control's in the last digits. So a mirrored pair cannot be replayed from the trace with the same bytes: the merge-back fork still plays those games out (about 1 game in 9), and its cost is the same under both rules (p16 204.9 M chance nodes against 180.6 M, n13 173.8 against 172.1, p29 194.9 against 193.8).
Check (b) of the law, on the 3.67 million spawns that the 250 games of ctl2 really got (arch2/spawnchk real): share of 4s 0.10022 (p 0.17), cell rank against uniform chi-square 836.9 / 888 (p 0.89), by cell p 0.82, no orientation class out of line. The same tally on the old rule's chunk: 0.10007 (p 0.70), 878.5 / 877 (p 0.48), by cell p 0.53.

### Canonical play, G2048_SPAWN=3: prediction before the run (18:31, architecture agent 2)
The coordinator (18:27): if the player were the same to the digit in all 8 orientations, the fork could replay mirrored games too. A cheaper way than reordering every f32 sum: keep the board of the game in its canonical orientation. G2048_SPAWN=3 = rule 2, and after every spawn (and at the start) the board is replaced by the largest of its 8 images (arch2/patch_v43f.py: canon3 at the loop top, in the two replays and on the start board; the luck of a move still reads the board as the spawn gave it, in the afterstate's frame, then the board is turned). It is the same game up to a turn of the board: the tile sum, the empty cells, the legal moves and the end of the game do not depend on the orientation, and the spawn is rule 2's (uniform cell, 4 at 6554/65536). The player is always asked on the canonical image, so two arms whose boards are mirror images stand on the same board, get the same moves and luck terms to the digit, and merge exactly.
What changes for one arm alone: the player's answer on board b is now its answer on the canonical image of b, turned back. Where the player's own answer on b differs from that (a rounding flip between near-tied moves), the game goes another way. So rule 3 is the same player only if its strength does not depend on the orientation it is asked in. Evidence so far: under rule 2 mirrored pairs stay mirror images on 96.8% of moves and 54 of 55 end the same. The audit (arch2/sym.sh, four orientations of one pool) and the seed's win rate are the checks.
Prediction (mm3.sh, seed 1 chunk 0, stack6): the control from empty costs within 3% of rule 2's chance nodes (1,298 M); the demo file turned back by demo2trace equals the trace; for the 16384 window arm 244 to 248 of 250 games merge exactly (216 under rule 2), the arm sends about 110 M chance nodes (205 M under rule 2), and 0 to 3 pairs have another outcome; for stack6 without st13c 235 to 240 merge exactly (213) and 6 to 10 pairs have another outcome (8).

### Client count on the card: a first read from this evening's load (18:35, architecture agent 2; not a designed run)
fork1seed.sh played 16 chunks of 250 stack6 games from empty with luck_v43d at G2048_GPUCHUNK=65536, one after the other, while other clients came and went. Its chunk times against what else held the card (planner status and the scripts' own time stamps):
| clients on the card | chunk times of fork1seed, s | games per hour of this client | all clients, if each did the same |
| 1 (alone, chunks 0, 1000) | 246, 260 | 3,560 | 3,560 |
| 2 (with forkB, mm1 or one other agent's client; chunks 500, 750, 1500, 1750 to 2250) | 301 to 379, mean 338 | 2,660 | 5,300 (1.5 times) |
| 3 (with mm2 and a techniques client; chunks 2500, 2750) | 411, 427 | 2,150 | 6,400 (1.8 times) |
| 3, clients on second threads only (chunk 3000; every core given out, the CPU at its thermal limit) | 620 | 1,450 | 4,350 |
The partners were lighter than a from-empty run part of the time (forks, short arms), so the 1.5 and 1.8 are upper readings. The card showed 72% use with three clients: the clients are held by their own server thread and by the cores, as on 2026-11-22. When every core is given out a card client lands on second threads and loses a third of its speed (chunk 3000). So the rule for the evening plan: a card client needs a core of its own, and three clients on three cores are worth about 1.8 clients. The designed read (same chunk, 1, 2 and 3 clients, three free cores) is still to do when cores are free.

## 2026-11-28 00:44 (architecture agent 2): results of the evening jobs, read after the pause (18:45 to 00:40, account limit)

### Carried pipeline: stack6 seed 1 from empty, and the whole-seed fork proofs (fork1seed.sh, ended 18:56)
Stack6 from empty on seed 1 (luck_v43d, 16 traced chunks): 3,063 wins of 4,000 against 3,061 for the cached stack5 control; 2 games turned to wins, 0 to losses. Fork of stack5 at 31744, the whole seed in one process: EQUAL to the whole stack5 control, 193 s. Fork of stack6 at 31744: EQUAL to the full stack6 seed, 197 s. So the fork is exact on 4,000 games, and a late arm costs about 3 minutes a seed against about 75. Seed 1's traces are in out/fork/s1 (238 MiB) and its lines in out/fork/stack6_empty_4000_1.out.

### luck_v43f is proven (p3.sh, 18:39 to 18:49; binary arch2/bin/luck_v43f, md5 98515af3dbda, now also M/bin/luck_v43f)
Seed 1 chunk 0, stack6 control. (1) One window: equal to luck_v43e's file byte for byte. (2) Two windows (15360:16384 and 23552:25600, the arm is stack6 without st13c plus one ply in the first window): equal to its fork at LO byte for byte, 340.7 M chance nodes against 816.2 M. (3) The plain fork with the same windows: the game columns equal the fork at LO, the luck columns are 0, 326.9 M. (4) The plain fork with the windows at the arm's own tile sums (15360:16384:23552:25090): game columns equal, 323.6 M. G2048_ARR and G2048_DEMO were used in mm3.sh: the demo file of 250 games is 922,389 bytes (3.7 KB a game) and arch2/bin/demo2trace turns it back into the 58.7 MB trace, equal byte for byte.

### Rule 3, canonical play: the predictions held (mm3.sh, 18:55 to 18:58; seed 1 chunk 0, stack6)
| | rule 2 (mm2) | rule 3 | predicted for rule 3 at 18:35 |
| control from empty, chance nodes | 1,298.2 M (195 wins) | 1,300.0 M (194 wins) | within 3% |
| 16384 window: games merged exactly | 216 | 246 | 244 to 248 |
| 16384 window: chance nodes | 204.9 M | 138.1 M | about 110 M |
| 16384 window: pairs with another outcome | 1 | 1 (-0.40 +- 0.40) | 0 to 3 |
| without st13c: games merged exactly | 213 | 237 | 235 to 240 |
| without st13c: pairs with another outcome | 8 | 7 (-0.40 +- 1.06) | 6 to 10 |
No mirrored pair is left: every pair is on the same board (246 and 237) or one arm has ended (3 and 13). The plain fork of the 16384 window gives the same game columns as the band fork (133.0 M).
A carry window at its own tile sums, plain fork, one ply deeper in the last 256 before the carry and 16 after: 16384 (16128:16400) 17.1 M chance nodes, 13 s, 247 games merged; 24576 (24320:24592) 12.3 M, 8 s, 243 merged. A chunk from empty is 1,300 M. So one carry window of a 250-game chunk costs 76 to 106 times less card work than the chunk from empty, and a 4,000-game seed of one carry window is about 3 minutes with the load.
Rule 1 on the same arms (mm2, 18:35 to 18:40): 220, 201 and 236 games merged exactly, pairs with another outcome 2, 5 and 4. As rule 2 within the counts; no reason to prefer it.

### The audit of the four orientations: every layer is the same in all orientations except the envelope table (sym.sh, 18:56 to 19:01)
243 boards where the games of seed 1 chunk 0 first pass 23552, as a pool in four orientations (as is, columns mirrored, transposed, turned by 180 degrees), stack6, same seed, rule 1 (which commutes with the symmetries), with --srclog.
| orientation | wins of 243 | pairs with another outcome against "as is" | moves on mirror-image boards | of them, the move is not the mirrored move | of those, another layer answered |
| as is | 186 | | | | |
| columns mirrored | 187 | 5 (3 up, 2 down) | 93.4% | 376 of 931,600 (1 in 2,477) | 226 |
| transposed | 185 | 5 (2 up, 3 down) | 93.7% | 348 of 934,677 (1 in 2,685) | 233 |
| turned 180 | 182 | 4 (0 up, 4 down) | 94.2% | 343 of 940,009 (1 in 2,740) | 177 |
So the results are equal within error in every orientation (186, 187, 185, 182; 4 to 5 pairs of 243 differ, both ways), and about 1 move in 2,600 on a mirrored board is not the mirrored move. Of these, about 150 are the same layer giving another move (the search's own rounding: 40 to 65 by the search alone, 75 to 101 by a masked table whose allowed moves the search ranks). The other 177 to 233 are one cause: the envelope table (--envpol) answers in one run and a masked table or the search in the other.
THE ENVELOPE TABLE ANSWERS IN ONE ORIENTATION OF THE BOARD ONLY. Its lookup takes the board as it is (luck.rs envmove(b, sum); repr_env.rs get), and its boards are stored in one orientation: 98.5% of the 33,556 boards it answered have the large tiles along the row of cell 0 (16384 on cell 0, then 8192, 4096 ...), the image that the turn by 180 degrees of the largest image gives. Per game: of the 243 games, the envelope answers in exactly one of the four orientations for 118 games, in none of the four for 117, in two or three for 8. In one run it answers in 24 to 43 games of 243 (10 to 18%), about 245 moves in each. So in normal play the envelope layer works in about 1 game in 8, the one whose board happens to lie in the table's orientation, and its measured gain (+0.17 +- 0.09 as --envlast on 2026-11-13, +0.26 +- 0.17 with --tbx on 2026-11-16) came from those games alone.
What follows. (1) Rule 3 as built (the largest image) never meets the table's orientation: in the control of mm3 the envelope gave 6 moves in 250 games against 5,741 to 9,516 under the other rules. So rule 3 as built is stack6 without the envelope. Its canonical image can be chosen as the table's orientation (the largest image turned by 180 degrees), and then the envelope answers in every game. (2) Either way the player changes, so the question is first whether the envelope helps when it answers everywhere. The arm: G2048_ENVSYM=1, the envelope asked on all 8 images of the board and its move turned back (luck_v43g). Prediction, written before the run: if the old +0.17 was real and came from 1 game in 8, the arm reads +0.5 to +1.5 points on stack6 from empty; if it reads within +-0.3, the old gain was noise and the envelope can go. The arm acts from 30656, so it is a fork at 29696 of seed 1: 4,000 pairs in minutes.
00:51 (architecture agent 2) Which envelope pieces have the one-orientation lookup (coordinator 00:52). Read of bl43d/src/bin/luck.rs and src/tb.rs, with the counts of the controls under rules 2 and 3:
- the envelope table (--envpol): affected. envmove(b, sum) looks up the board as it is (5,741 moves under rule 2, 6 under rule 3).
- --envlast: it only sets the order (the frames first, the envelope on boards no frame holds). It is the same lookup, so it is affected with the table.
- the ENVUM veto of stack5: it vetoes envelope moves only (5,971 asked under rule 2, 7 under rule 3), so it works in the same 1 game in 8.
- --tbx: not affected. It is a rule on frame moves, and the frames are found through Tb::norm over the 8 symmetries (563.9 frame moves a game under rule 2, 564.2 under rule 3).
- not affected either: the masked tables (--umask, advice counts equal under both rules within 1%), the relabelled table, the mask store and the free12 store (keyed by the least of the 8 images).
Arms queued on the old-rule seed 1 (arch2/env1.sh, luck_v43g, forks at 29696, 4,000 games each, demo files for data's luck columns): envsym (G2048_ENVSYM=1: the envelope asked on all 8 images, the board as it is first, the move turned back) and noenv (stack6 without the envelope table).
Readers copied into runs/ for the other agents: runs/forkpair.py CONTROL.out ARM.out (wins, pairs with another outcome, plain paired difference, on the game columns) and runs/forkmirror.py CONTROL.tr.zst ARM.tr.zst CONTROL.out ARM.out HI (pairs split by same board, mirror images, neither).
