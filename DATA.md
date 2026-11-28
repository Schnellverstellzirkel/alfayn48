# DATA.md: ledger of the data-representation agent

Scope: how the game and our data are stored (boards, tables, frames, networks, traces), so that the player and the
research run fast. The measure is bytes in RAM and on disk, and lookups or values per second, with the same player
output bytes. A lossy form needs the same win rate within error on a paired reading. Nothing here changes what the
player knows (TOP RULE "technique, not tables"): only how existing data is stored.

M = /mnt/steamlibrary/g2048math.

## 1. Inventory: what THE player loads (runs/player.sh + runs/player.conf, 2026-11-21)

Lookups per game are from the whole-player traces of 2026-11-21 (r4_s30016, r4_s30017: 500 games each from the
pool start, rung 4 on the flight, 14,550 moves per game).

| object | path | bytes on disk | format | how it is read | lookups per game |
|---|---|---|---|---|---|
| network f94 | M/nets/j11_ema_f94.bin | 5,905,580,032 | 11 stage tables x 8 tuples x 16^6 f32 | mapped from the shared copy M/shared/j11_ema_f94.bin.*.plain (or .fold7 with --fold); on the GPU for the flight | about 64 reads per leaf value, all the search |
| sq8y | M/blk/sq8y | 11.7 GB (zb 7.13, zn 4.23, cnt 0.35) | masked table: per family and layer a bitmap of the states with advice (zstd 3, 16 KB chunks), the 4-bit masks of those states (zstd 3), a u64 count per 4,096 states | pread of the compressed chunk, zstd decode of 16 KB, popcount, pread of the count, pread and decode of the mask chunk | 58 with advice |
| uni8q | M/blk/uni8q | 22.3 GB (zb 9.74, zn 12.01, cnt 0.55) | same | same | 358 |
| st11k | M/blk/st11k | 7.8 GB | same | same | 768 |
| uni6x | M/blk/uni6x | 10.4 GB | same | same | 390 |
| st13c | M/blk/st13c | 2.5 GB | same | same | 457 |
| st12i | M/blk/st12i | 5.7 GB | same | same | 778 |
| st11j (relabelled) | M/blk/st11j | 5.5 GB | same, read through rel3 | same | 335 |
| 55 frames | M/tb/f94*_g{7,8,9}_*.pol | 57 GB (one file 34.9 GB: g9_14_13_12_11_10_9) | dense 2 bits per state (the stored move), all states of the frame | one pread of 1 byte per lookup; 55 hash probes (Tb::norm) per move, twice with --tbx | 561 moves from a frame |
| envelope table | M/tb/keep_env30656.pol | 2,033,956,728 | 9-byte records (board u64, move u8), sorted by tile sum then board | mapped with MAP_POPULATE (all 2.03 GB read at start), binary search per move at tile sum 30656 and above | 31 moves from it (0.2%) |
| spec files | runs/tbspec/*.txt | small | text | read at start | |

Other data of the team (not loaded by THE player):

| object | path | bytes | format |
|---|---|---|---|
| frame values | M/tb/*.val | 38 GB | f32 per frame state (the build of the frames) |
| other masked tables | M/blk (st2a 15 GB, free512i 7.8, uni6b 4.7, st12a 2.2, u4 to u8) | 31 GB | same format as above |
| other networks | M/nets (hyb_x14mid_f94late, x19s_ema, x19x_ema 5.9 GB each, bt_a, bt_b 2.1 each, s2oi 1.1) | 28 GB with f94 | f32 |
| shared copies of networks | M/shared (f94, b20_h1, x19x: .plain and .fold7) | 35 GB | header + f32 |
| traces | M/traces (r3_*, r4_*, whole_*) | 3.3 GB | u64 board and u64 afterstate per move (16 bytes per move) |
| record player's run | M/macroxue/run (tuple_moves.11b 24.6 GB, tuple_moves.10a 2.65 GB, mx_* logs) | 26 GB | its own format |
| rule player's small tables | td/e40r2_avg_f.bin | 975 MB | f32 n-tuple |
| solver, distill | M/solver, M/distill | 7.2, 12 GB | |

## 2. Measured run (2026-11-21 14:16 to 14:18)

`PLAYER_DROP=rule perf record -F 499 bash runs/player.sh 100 777 OUT pools/leaf_f94_16384.bin` through
`runs/qrun.sh data 1 9 --shared f94:6`: the whole player with every table, frame and the envelope table, the search at
3-ply on the CPU (the depth rule left out, so no flight and no GPU), one core (two threads).

- 100 games, 741,025 moves (7,410 per game), 82.00% +- 3.84 plain, 84.93% +- 3.64 luck-adjusted.
- 137 s wall, 217 s user, 11.3 s system; 2.60 s per game per core.
- Peak RSS 7.26 GB: network 3.7 GB of shared page cache, envelope table 2.03 GB (MAP_POPULATE), the rest the
  arrangement hashes and Blk tables of the 7 masked tables and the 55 frames.
- 3.2 GB read from the disk (6,310,024 blocks of 512 bytes) for 100 games, 32 MB per game: preads of the masked
  tables and frames whose pages were not cached, with the kernel's read-ahead around each one. 576 major faults
  only (the network was in the page cache).
- Moves from a table: masked tables 3,322 per game (sq8y 61, uni8q 382, st11k 820, uni6x 416, st13c 474,
  st12i 821, st11j relabelled 348), frames 183, envelope 34 (0.46%).

Profile (112,885 samples):

| part | share of CPU |
|---|---|
| network search (Search::flast_g 78.4, fchance 0.8, fbest 0.6) | 79.9% |
| zstd decoding of masked-table chunks (libzstd) | 5.97% |
| kernel (preads, page cache, faults; symbols not readable) | 7.34% |
| memset (the 16 KB chunk buffer zeroed on the stack at each ZLayer::read, twice per mask read) | 1.62% |
| table lookups proper: Tb::norm 0.70, Tb::apply 0.23, Uni::locate 0.33, UMask::advise 0.14, ZLayer 0.07 | 1.5% |
| start-up: check of the 226 million envelope records 1.65, Blk line tables 1.03 | 2.7% |

So the masked tables cost about 10 to 14% of the CPU of this player (zstd, memset and most of the kernel time):
about 0.3 s per game. In the flight player the search leaves the CPU, and the same 0.3 s weigh against 4.4 s of
CPU per game per core (r4 traces), about 7%. The frames and the envelope table cost under 1% each at play.

## 3. Measured facts on the forms (2026-11-21)

Network f94, 16-bit quadratic code (src/net16.rs, w = 5000 + step c |c|, full range, no exceptions; written
13:53 by target_data/release/net16bench convert ... 16 100 all 00000000 1):
- 2,952,794,112 bytes (half of 5,905,580,032). Converted in 16.4 s, decoded back to f32 in 7.6 s.
- Trained entries (not 5000.0): 94.8 to 98.6 million of 134.2 million per stage table (71 to 73%). So the touched
  part of the network is most of it, and a sparse form cannot gain much.
- Range of a stage table: -870,000 to +1,666,000; step 0.0011 to 0.0015; rms error per weight 0.73 to 0.88 value
  units. A value sums 64 weights, so its error is about 7 units (0.05 of win probability is about 20,000 units).
- Files: M/nets/f94_q16.n16 (sha256 a5b8294a...), decoded f32 copy M/nets/f94_q16dec.bin (d6e160e5..., for the
  win-rate check only; to delete after it).
- Earlier (JOURNAL 2026-11-13): 2.48% of picks change at 1-ply, 3-ply 74.37% against 73.63% (2048 games each), and
  cache misses per value 30 against 28 (halving an entry does not make two reads share a line on the CPU).

Traces (src/repr_trace.rs, src/bin/repr_trace.rs, 2026-11-21 13:52): every word of a trace after the first board of
a game follows from the word before by one move or one new tile, so it is one byte (escape for anything else).
- M/traces/r3_s30009.bin: 14,557,672 words, 116,461,376 bytes raw, 14,561,188 bytes coded (8.0 times), 0 escapes,
  decoded back word for word (check mode). Encode 0.73 s, decode 0.30 s (48 million words per second).
- With zstd on top: 6,177,670 bytes at level 3 (18.9 times the raw file), 5,123,365 at level 19 (22.7 times);
  zstd 3 on the raw file gives only 41,114,230 (2.8 times). Decompression of the level-19 file: 0.09 s.
- So the 3.3 GB of M/traces would hold in about 0.15 GB.

Envelope table keep_env30656.pol: 225,995,192 records, 2,298 layers (tile sums 30,656 to 35,250), largest layer
189,775 boards. Moves 0..3: 67.7, 54.8, 77.2, 26.3 million (1.91 bits of entropy). Elias-Fano on the sorted boards
of each layer: 48.7 bits per board, 1.43 GB with 2-bit moves (1.42 times smaller only). The gaps between sorted
boards are 2^28 to 2^40 for most of them: the boards are spread, a generic sorted-set code does not gain much.

Frames: the dense 2-bit policy of the 34.9 GB frame g9_14_13_12_11_10_9 has 1.89 to 1.99 bits of order-0 entropy,
1.59 to 1.80 bits with one symbol of context, 1.53 to 1.73 with two (4 MB samples at 5, 30, 55, 80% of the file);
zstd 3 gives 1.2 to 1.7 times on 16 MB samples. A lossless coder of the policy symbols gains at most 1.3 times.

## 4. Symmetry keys for memos (coordinator's input, 2026-11-21 14:00)

MATH.md Lemma 143 (SurvSym.lean): the survival value is the same on the 8 images of a board; Lemma 141 gives the
same for moves. So a memo of survival (src/survive.rs, 16 levels x 2^14 slots per thread) may key on one canonical
board. Where this pays:
- src/survive.rs is not in THE player (player.conf has no --survive); it is a cost in the techniques agent's runs
  only. The gain is the extra hits: a miss on board a that would hit on an image of a. Search trees anchor the large
  tiles in one corner, so images of the same board inside one search should be rare; the canonical form costs 8
  transforms per probe. To count before any change: per probe, hit on the raw key, hit on the canonical key only.
- The network's leaf and search caches (G2048_TTBITS, G2048_LCBITS, the flight's leaf table): the 8x6 network sums
  the 8 symmetries, so its value is symmetric in exact arithmetic, but the f32 sum runs in another order on an image
  of the board. A canonical key there changes the last bits of some values, so it is a lossy change of the bytes and
  needs the win-rate check. Same count first (the speed agent counted 17% of leaves shared between requests; the
  share of images among them is unknown).

## 5. Ranked changes (2026-11-21 15:00) and their state

1. Masked tables in block form (src/repr_zread.rs BlockZ, converter src/bin/repr_zconv.rs, reader in
   blkl::ZLayer since 15:05: a layer whose directory holds L{h}.zk is read in block form, every other layer as before).
   One zstd frame per 4,096 states (bitmap of the block, then the masks of its set states), dictionary of 16 KB per
   layer trained on 1 block in 50, zstd 3. Measured on real layers (src/bin/repr_zblock.rs): 2.3 to 4.4 us per
   lookup against 41 us today (src/bin/repr_zprobe.rs, 438,789 lookups of 2M trace boards, both readers equal),
   1.08 to 1.25 times the bytes. Predicted 3 to 5% of the CPU of the player. Lossless: certified by the Lean agent
   (BlockZ.lean, MATH.md Lemma 147: both readers return mk[i] for every state, given that each frame decodes to its
   block, which the converter asserts frame by frame; it also compares 20,000 states per layer with ZLayer::read).
   Copies go to M/blkz/NAME; the tables in M/blk stay. Off by default: player.conf points at M/blk.
   st13c done 15:12: 4,743 layers, 30.7e9 states (8.96e9 with a mask), 3,059,056,866 bytes against 2,543,195,843
   (1.203 times; 3,903 small layers have too few blocks for a dictionary), 83,028,339 states checked equal, 877 s
   on 2 cores.
2. f94 at 16 bits (quadratic code). Lossy: -2.95 GB of RAM, VRAM and disk per network. CLOSED 15:15
   (under 0 after 2,000 pairs): whole player on the flight, 16384 pool, seeds 4101 and 4102 of
   1,000 games, luck-adjusted B - A -0.62 +- 0.84 (seed 4101 -1.24 +- 1.21, seed 4102 -0.09 +- 1.20), plain
   +0.00 +- 1.03, 211 gained and 211 lost. The decoded copy and its shared copy are deleted; M/nets/f94_q16.n16
   (2.95 GB) is kept on disk.
3. Traces at one byte per word (src/repr_trace.rs, library module since 15:05; luckcol, tdlines --lines and --pool
   read any form through repr_trace::read_any). 8.0 times, 22.7 with zstd 19 (G2048RT2). Coded copies NAME.rt2 next
   to the raw files. Certified lossless by the Lean agent (Trace.lean,
   MATH.md Lemma 148: decode(encode(raw)) = raw for every list of words, using only that Tables::mv is a function).
Dead: a cache of decoded chunks (11.0% hits at 16,384 chunks of 16 KB, 34.9% at 65,536 = 1 GB), and the reader
without the 16 KB memset and the allocation per chunk (0.93 to 1.18 times, flat).

Survival memo with a canonical key, counted (src/bin/repr_survsym.rs, 2026-11-21 15:40, afterstates of crowded
boards of trace r4_s30017): at n = 4, 200,000 roots, 8.45 million probes: hit on the board 25.59%, hit on an image
only 1.25%, miss 73.16%; at n = 6, 100,000 roots, 114 million probes: 39.24%, 0.00%, 60.76%. The slot memo of
survive.rs keyed by the canonical board: the same hit rate (25.54% and 38.81%) and 14 to 19% slower (0.494 against
0.432 s, 6.21 against 5.22 s), the 8 transforms per probe. Values equal on every root. DEAD: the images of a board
almost never meet inside these searches (the large tiles stay in their corner).

Byte check of the block form (2026-11-21 15:25): the whole player (3-ply on the CPU, depth rule left out), 100 games
from the 16384 pool, seed 777, the same build (target_data2, pinned as M/bin/luck_data1), st13c in the old form
against M/blkz/st13c, twice each: all four .out files the same bytes (sha256 b91f4c24...), the same 47,446 moves
with advice from st13c. User time 176.3, 176.2 s (old) against 196.1 (first, the new files cold) and 170.6 s.
st13c answers 474 lookups a game, so the expected gain is about 1.8 s per 100 games: inside the noise of one run.
Note: this build (the tree of 15:05) and luck_v22 play the same games (moves, score and outcome of all 100 games
equal), but the luck columns of the .out differ in the 4th digit: the tree's luck.rs has changed since luck_v22
was pinned. Not from the drop-in (same build both ways).

Note (networks agent, 17:37): builds of src/net.rs from the tree after 17:37 refuse a network of more than 3 tables
unless G2048_SUMSPLIT, G2048_TIGHT and G2048_TMAP are set (player.sh exports them). My tools (repr_zprobe,
repr_zconv, repr_zblock, repr_trace, repr_survsym) load no network. M/bin/luck_data1 (built 15:05) predates the
guard. A runs/player_blkz.conf must source or copy the layout line of player.conf.

Block-form copies, all checked (2026-11-21, repr_zconv on 2 cores, zstd 3, dictionary of 16 KB per layer):

| table | layers | old form bytes | block form bytes | ratio | states checked equal | s |
|---|---|---|---|---|---|---|
| st13c | 4,743 | 2,543,195,843 | 3,059,056,866 | 1.203 | 83,028,339 | 877 |
| st12i | 7,349 | 5,690,810,893 | 6,509,964,139 | 1.144 | 131,664,277 | 1,495 |
| st11k | 6,941 | 7,849,502,426 | 9,724,115,980 | 1.239 | 130,431,837 | 1,502 |
| st11j | 6,941 | 5,479,339,573 | 6,232,389,093 | 1.137 | 129,076,830 | 1,498 |
| uni6x | 8,896 | 10,386,193,163 | 12,698,497,123 | 1.223 | 168,334,783 | 1,908 |
| uni8q | 1,242 | 22,326,146,552 | 28,449,562,518 | 1.274 | 24,747,672 | 1,208 |
| sq8y | | 11.7 GB | not converted: the data disk had 72 GB free, the copy needs about 15 GB above the 60 GB floor | | | |

Six tables: 54.3 GB old, 66.7 GB block form (+12.4 GB if the old form is dropped after the switch). They answer
3,261 of the 3,322 masked-table moves per game; sq8y answers 61. runs/player_blkz.conf points at these copies.

Whole-player check of the block form (2026-11-21 19:00 to 19:20, one job, 2 cores):
- Byte check: PLAYER_CONF=runs/player_blkz.conf (luck_v22q, six tables in block form), rung 4 on the flight,
  pool_start.bin, seed 30001, 500 games: the .out file is the same bytes as the luck_v22p run p4s_30001 (old form),
  and the table counters of the log are the same (md5 27150b8c...). 74.60% plain, 75.21 +- 1.46 luck-adjusted.
- Timing, same build luck_v22q, whole player at 3-ply on the CPU, 100 games from the 16384 pool, alternated:
  old form user 210.0 and 206.0 s, block form 195.4 and 192.2 s: 7.0% less CPU (14.2 s per 100 games, 0.14 s a
  game, as the 41 us against 4 us per lookup predicts for 3,261 lookups a game); system 9.8 against 7.6 s; wall
  70.2 against 64.0 s (8.7%). All four .out files the same bytes (b91f4c24...).
- On the flight the same 0.14 s a game is CPU time of the feeding cores (about 5 s per game per core there, 3%).

## 6. The flight player outside the search (2026-11-21 19:40, perf of 200 games, rung 4 on the flight, pool_start.bin
seed 30003, runs/player_blkz.conf, 2 cores and the GPU)

255 s wall, 722 s user, 27 s system (3.6 s of CPU and 1.27 s of wall a game); the GPU server busy 211.6 of 243.3 s
(87%). 75.50% plain, 75.26 +- 2.47 luck-adjusted. Shares of the CPU samples (367,853):

| part | share |
|---|---|
| the search on the feeding cores (GS::ensure 45.4, fbest 15.0, fchance 15.0, serve and its request packing 4.0, memmove 3.9) | 83% |
| frames: Tb::norm 1.24, Tb::apply 0.08, pol_at 0.00 | 1.3% |
| masked tables: Uni::locate 0.59, advise 0.10, zstd 1.30 (block frames and sq8y), BlockZ::read 0.01 | 2.0% |
| envelope table: the check of its 226 million records at start 0.30, the lookups too small to see | 0.3% |
| other start-up (Blk line tables) | 0.3% |
| kernel 6.8, libcuda 1.7, libc other | |

Start-up of the envelope table (2-game runs, with and without it, twice): user +2.0 s, system +1.2 s, wall +1.8 and
-0.7 s (noise of the 10 to 14 s start). So it costs about 3 s of CPU and 1 to 2 s of wall per run (0.3 to 0.8% of a
200-game run, less on longer ones) and 2.03 GB of page cache that MAP_POPULATE reads at every start. Its saving is
memory, not time.

The frames cost 1.3% of the CPU: Tb::norm runs three times per move (the --envlast test, the frame loop, the --tbx
test of the stored move), each time over all 55 frames; each frame computes its own mask of the cells at or above
its 2^g. The 55 frames have only three values of g (7, 8, 9).

Frame index (src/repr_frames.rs, library module; check src/bin/repr_framecheck.rs, 2026-11-21 20:05): for each of
the 3 thresholds g, one 16-bit mask per board and a dense table of 65,536 entries pointing into a flat list of the
frames (in order) that have a candidate placement for that mask (786 KB in all). On 3,000,002 boards of trace
r4_s30017 and their afterstates: the list of frames whose Tb::norm is Some and the first such frame are the same as
the walk over all 55 frames on every board (0 differences; 299,022 boards in some frame); 3.03 frames listed per
board; 61 to 64 ns per board against 358 to 406 ns (5.8 to 6.1 times). Lossless by construction: a frame left out
has an empty candidate list for the board's mask, so its norm is None. Predicted saving on the flight player: most
of the 1.3% of CPU of Tb::norm (about 1%). Drop-in for luck.rs (networks agent, off by default, G2048_FRAMEIX=1):
lines 540 and 589 (`tbs.iter().any(|x| x.0.norm(..).is_some())` -> `fix.first(&tbr, ..).is_some()`), the loops of
lines 585 and 718 over the listed frames only, and only when --tbrel is off (norm_rel needs every frame).
The envelope table: its cost is memory (2.03 GB read at each start) and 3 s of CPU per start, not play time.
Status (20:15): FrameIndex deferred by the networks agent to its next luck.rs byte check (the flight is card-bound).

## 7. Resident memory of a player job (2026-11-21 evening)

Envelope on demand (src/repr_env.rs, G2048_ENVLAZY=1, sidecar FILE.eix of 7.7 MB written by repr_envidx).
A lookup checks the board's key (its tiles of 2^11 and up) against the sorted keys of its layer in RAM. An absent key
means the board is not in the table, and that answers 97.8% of the misses of real games. A board that passes gets one
pread of at most 256 records (2,304 bytes), found through every 256th board of the layer.
- 0 differences with the old search on 161M boards.
- 500 flight games: md5 ea6ac1f3de2d, the same as p4s_30001.
- Resident in the job: 1,940 MB before, 0 after.
- The shared page cache gets 265 MB of pages after 1,000 games and 478 MB after 5,000.
- Dead forms: mmap without MAP_POPULATE (606 MB resident, because fault-around maps cached neighbours) and the
  1.4 GB compact form (private in each job).
- Binary M/bin/luck_data2, patch runs/data_envlazy_luck.patch. With the networks agent for player.conf.

Flight player job (current player.conf plus the envelope on demand), peak RSS 6.68 GB:
| item | resident | kind | who |
|---|---|---|---|
| f94 host copy | 4,225 MB | file pages of the shared copy, touched at the upload | architecture agent (G2048_NETDROP) |
| per-game search tables, 256 games | 2,251 MB | private, 54 malloc arenas | architecture and networks agents |
| zstd dictionaries of the block layers | 414 MB of the private memory | 11,346 digested dictionaries, 37.4 KB each | data agent (G2048_DDLAZY) |
| heap: table indexes, frame specs, envelope index | about 100 MB | private | |
| CUDA driver, nvrtc | about 85 MB | | |
| envelope | 0 (was 1,940 MB) | pread | data agent |
| frames (55), table blocks | 0 | pread into the shared page cache | |

Open files: 72,224 (two per block layer, 36,112 layers), plus 56 frame policies and the old-form layers of sq8y.
Opening all of them takes 0.57 s warm and 1.24 s cold, with kernel slab +1 to 8 MB, and it is far under the
ulimit of 262,144. The file count costs nothing worth packing. The dictionaries opened with them cost 414 MB.

Dictionaries on first use (G2048_DDLAZY=1, src/repr_zread.rs, 2026-11-21 22:40).
- Opening the 36,112 layers takes 0.26 s and +2 MB, against 5.57 s and +415 MB eager.
- 500 flight games give md5 ea6ac1f3de2d, the same as p4s_30001.
- Flight private memory: max 2,040 MB against 2,356 MB with the envelope change alone, median 1,884 against 2,112.
  So the saving is about 300 MB a job, because a run still loads the dictionaries of the layers it touches.
- Binary M/bin/luck_data3 (ENVLAZY and DDLAZY), patch runs/data_ddlazy_zread.patch.

## 8. TD data path and per-layer hits (2026-11-21 night)

TD fine-tune (tdtrace) on the block mix: all mx_d*, blkopen5 c0 and c1, blkforce c0, and r4_s30001 to 30004. That is
7,466 games and 49.5M records, tables 2 to 10 from 16384, 3 epochs, 4 cores.
- Every macroxue trace is in --tracex form. A "b:" prefix gives 0 records.
- Coded copies: runs/data_trcode.sh writes FILE.rt2. 55 files go from 1,119 MB to 46 MB (24.3 times), and the decoded
  md5 equals the raw md5 for all of them.
- The records update 14.7 to 14.9M weight slots (60 MB), on 1,538 MB of 4 KB pages, out of the 4.8 GB of the 9 tables.
- G2048_TDCOW trains the shared mapping in place: 93 s, coded read 7 s, planner peak 6.0 GB with the write of OUT (max RSS
  5.67 GB), on this 7,466-game mix only. The peak grows with the mix: every touched page of a trained table stays mapped
  (read) or turns private (written), up to 537 MB per table, 4.8 GB for tables 2 to 10, plus the decoded traces (8 bytes
  a word). The networks agent's larger block mix (d8 + d4 + A's arms + traces) passed 8 GB 25 s after its start (2026-11-22 13:02). At 12 GB, blk2a (4.46 GB of
  trace words) held 10.0 GB after 2 minutes, with a peak of 10.8 GB: touched pages + words + about 1.5 to 2.5 GB. Dense (blk1): 95 s, raw
  read 16 s, 7.5 GB.
- G2048_TDCOMPACT (src/repr_tdw.rs): 375 s. It is only for when memory is very tight.
- On one thread, both modes give the same OUT md5 as dense.
- Patch runs/data_tdtrace_cow.patch, applied by the networks agent at 23:20.

Masked-table hits per layer (repr_zhot, 2,000 games): flat, 0.8 to 0.9 lookups per game per layer, because a layer is
one tile sum. No layer is hot, so a per-layer RAM cache would gain nothing.
| table | lookups a game |
|---|---|
| sq8y | 62 |
| uni8q | 373 |
| st11k | 786 |
| uni6x | 427 |
| st13c | 466 |
| st12i | 794 |
| st11j | 347 |

sq8y, mixed copy at M/blkz/sq8y: the 139 smallest layers in block form (7.18 GB) and 40 links to the old files. It
serves 48.9% of sq8y's lookups. Live since 2026-11-22 01:12 (.done touched by the networks agent after the 500-game check).

Live in runs/player.conf since 2026-11-22 01:12 (networks agent): BIN=luck_v22e with G2048_ENVLAZY=1, G2048_DDLAZY=1
and G2048_FRAMEIX=1, and sq8y in block form. The 500-game flight check gave ea6ac1f3de2d, the same as p4s_30001.

## 9. Network overlays (2026-11-22 00:05)

A derived net is stored as its changes against f94 (src/repr_netovl.rs, tool repr_netovl, files in M/ovl). The weights
are cut in blocks of 2^24 (one pattern block). A changed block has one record: a list of constants added in turn to every
weight, then exceptions. An exception is a slot and the XOR of its bits with the f94 bits. The payload is zstd.
repr_netovl check rebuilds each block in file order and in the folded order (i ^ (i >> 7)) and compares bits.

| net | full file | overlay | records | check |
|---|---|---|---|---|
| blk1_f94 (TD fine-tune) | 5.9 GB | 50.5 MB | 72 blocks, 14.7M exceptions | same bits |
| stg_f94 (offsets) | 5.9 GB | 1,424 B | 40 blocks, one constant each, 0 exceptions | same bits |
| tgtp_f94, tgtm_f94 | 5.9 GB each | 896 B each | 24 blocks, one constant each | same bits |
| stg2_f94 (offset of stg) | 5.9 GB | 2,904 B | 80 blocks, two constants (diff --via stg) | same bits |

The five overlays take 50.5 MB against 29.5 GB. A constant must be searched near the most common difference, within
2 ulp, because fl(w + c) - w is not always c. The first search took the plain mode and left 3.9M exceptions per block.
stg2 needs two constants in turn, because fl(fl(w + c1) + c2) is not fl(w + c) for any single c.

Loading (G2048_NETOVL=FILE, patch runs/data_netovl_net.patch for src/net.rs, off by default). The overlay applies to the
file named in its header (canonical path) and its checksum is checked. A shared load makes its own copy of f94 + overlay
(the overlay's checksum is in the copy's name and header), so the folded copy, clones and the GPU upload all carry it,
and no page is private. Patching the f94 mapping in place would dirty 1.5 GB per process for blk1 and 537 MB per table
of an offset. A private load patches the buffer (only the loaded tables with G2048_LOADFROM).
The copy is a cache: 5.9 GB in shared/ while the net is in use, deletable after. Byte check on the CPU (2026-11-22 00:2x, binary luck_ovl from the tree copy, depth rule with --fold, 100 games of
leaf_f94_16384 to +2048, seed 41): blk1_f94.bin against f94 + blk1_f94.ovl, the same .out bytes (bc931b7236dd). The log
shows that the overlay arm made its own plain and fold7 copies of f94 + overlay. Flight check (100 games of leaf_f94_16384 to the end,
seed 41): blk1_f94.bin against f94 + blk1_f94.ovl, the same bytes (1dd2164eeb50). The hook binary with the overlay off
against luck_v22f, the same bytes (214cc2fce740). The stg full file was deleted before its arm ran, so the offset
overlays were checked through the loader instead (repr_ovlcopy): W::load with G2048_NETOVL makes the shared copy, and
the checksum of its weights equals the derived checksum of the full file for stg, stg2, tgtp and tgtm.
Live since 2026-11-22 04:55 (networks agent): the hook is in luck_v22n (500 games ea6ac1f3de2d) and luck_v22u. New
derived arms go as G2048_NETOVL on v22n or later, with no full file. The full files of blk1, stg2, tgtp and tgtm go
once the arms that pin luck_v22f have run.

## 10. Disk survey of M (2026-11-22 morning, /mnt 72 GB free)

M holds 369 GB: tb 97, blk 91, blkz 69, nets 54, macroxue 29, shared 12, solver 7.2, distill 5.8, traces 3.5.

| item | size | read by the player | lossless option |
|---|---|---|---|
| blk originals of st11j, st11k, st12i, st13c, uni6x, uni8q | 51.8 GB | no (their blkz copies, .done, 500-game checks equal) | safe to delete |
| blk/sq8y | 11.2 GB | yes: 40 layers of blkz/sq8y are links into it | keep |
| blk tables outside player.conf: st2a 14.5, free512i 7.9, uni6b 4.6, st12a 2.2, u8 0.5 | 29.7 GB | no | unused |
| frame values tb/*.val | 38 GB | no (frame builds) | zstd -19: 0.58 to 0.59 of the size, about 16 GB freed |
| frames tb/*.pol (2 bits per state) | 57 GB | yes, one pread of 1 byte per lookup | zstd -19: 0.62 (g9) to 0.74 (g8); a block form would cost a decompress per lookup |

The block form of the masked tables is 1.2 times the old form on disk (uni8q 27.1 against 21.3 GB) for 7% less CPU.
The compression ratios come from 8 samples of 16 MB per file at spread offsets (zstd -3 and -19, scratchpad cz/samp.sh).
Status (2026-11-22): blk originals kept while verifying the blkz switch; tb/*.val can be compressed if /mnt drops under 50 GB free.

Entropy of the stored masks (2026-11-22, scratchpad cz/nib.py): uni8q F8/L94 has 244M masks, 14 distinct values. Its order-0
entropy is 2.007 bits per mask (1.881 per mask over pairs), and zstd-3 holds them at 1.921 bits now. st11k F0/L50 has an
order-0 entropy of 2.597 and is held at 1.904. The masks are already at their entropy. A retrieval structure (BuRR,
4.04 bits) or Elias-Fano for the bitmaps (2 bits or more per advice state, against about 1.56 now) would be larger
(RESEARCH.md, 15:10).

## 11. Frame storage for wider frames (2026-11-22 afternoon)

The largest frame (g9, 33 GB, about 1.33e11 states) stores a 2-bit move per state. Its moves are nearly flat (27.5,
20.5, 16.2, 35.8%), with an order-0 entropy of 1.94 bits, and zstd -19 brings it to 1.23 bits. A win probability per
state frees nothing at play. It could free memory at build (f32 to u16 halves the memory per layer). A, which owns the
frames, says nothing limits its builds now. The frames in use have 2.5e8 to 7.9e9 states, the largest layer is
0.38 GB, and the next candidate (macroxue's corner 2x2 block with a free edge column, chain 14..8) has about 1e9 states.
So nothing changes. If a build ever runs out of memory, the test is tb solve with f32 and with u16 values on
runs/tbspec/f94c_g7_14_13_12_11_10_9_8_7.txt (2.5e8 states, 17 s), the chained 14..8 case included (--next reads the
child's .val), comparing the .pol bytes.

## 12. macroxue's tuple tables and the graded work area (2026-11-22)

Read with src/bin/repr_mxtuple.rs (read only). Format (array.h): 4096-byte header, a bitmap of used 512-slot chunks, then the used
chunks. A slot is 2 bytes: move in bits 0-1, win probability in bits 2-15 in units of 1/16000, 0xFFFF for not computed. The index is
a mixed-radix number over the small cells in cell order; the five or six big cells of the 3x2 corner block are not in the key.

- Tuple11 (11b): 2.18e10 slots, 56.4% of chunks stored, 24.6 GB. In the stored chunks 27.5% of slots are computed. Of those, 23.3%
  have prob 0, median 0.34. Order-0 entropy 12.1 bits per computed slot.
- Tuple10 (10a): 2.12e9 slots, 62.4% of chunks stored, 2.65 GB, 27.7% computed. 43% have prob 0, median 0.001. Entropy 7.9 bits.
- macroxue holds one 8-byte pointer per chunk: 340 MB of RAM for Tuple11. A rank count over the bitmap does the same in 8 MB.

Use in play: only at the root. Tuple11 overrides search when prob > 0.1. Search leaves use a row and column score map.
In the 1024 build (tile sum 30720 to 31744), macroxue d8 takes 86.1% of its moves from Tuple11 (330,884 boards, 42 files). Our
rung-4 boards fit the block on 0.15% (330 of 215,715 in r4_s30001), so the table form does not carry to our row plan.

Leaf cost on 215,715 band boards of r4_s30001 (1 core, best of 5):
- tile sum alone 2.8 ns; A's LEAFFAR (sum gate + far_excess) 16.7 ns; far_excess alone 17.5 ns
- the same far_excess from a 64 KB row-max table 7.8 ns, the same value on every board (0 mismatches)
- macroxue's Tuple11 regular test: 4.4 ns in one orientation, 80 ns over the 8 symmetries (the cell permutation is the cost)

## 13. Fast far-row leaf term, CPU and card (2026-11-22 evening)

src/repr_far.rs: A's G2048_LEAFFAR term with the same values and f32 bits. Two static row tables, built at compile time:
ROW (64 KB, largest rank and its first column per 16-bit row) and RSUM (256 KB, tile sum per row).
- On 1,288,422 boards of r4_s30001 (800,412 in 28672-30720): 0 mismatches against search::far_excess and the lv arithmetic.
- Per leaf: search.rs LEAFFAR 14.2 ns, repr_far::leaf_far 5.1 ns, tile_sum 1.5 ns (16 shifts: 2.8 ns).
- Card: FAR_CU, the same function with no tables, compiled only with -DFAR_CB (f32 bits of C), FAR_K, FAR_LO, FAR_HI. On the card
  it matched the CPU bit for bit on all 1.29M boards for C 0.005, 0.02, 0.1 and K 2, 3 (src/bin/repr_far.rs gpu).
- Found: --gpuflight ignores LEAFFAR, LEAFTIGHT and LEAFBLK (only LEAFMIN asserts). The card values depth-1 nodes raw.
- Patches: runs/data_far_search.patch (search.rs, networks agent), runs/data_far_fastgpu.patch (fastgpu.rs and fastleaf.cu,
  architecture agent). Base md5: search.rs 48f93fe3, fastgpu.rs c52ef273, fastleaf.cu 93a8d99e.

Card check (2026-11-23 06:35, data_1122_234437). The card flight gives the same bytes as the CPU in all three arms: off f090fc2e, on 6c02d444, far term with MAXLAM 16206085. The allow list refuses G2048_LEAFTIGHT with exit 3. The old binary luck_v22g gives the off bytes with LEAFFAR set on the card, because its flight ignores the setting.

## 14. One network copy for two card jobs (2026-11-23)

src/repr_gpushare.rs and runs/data_gpushare_fastgpu.patch. A server process holds f94 (5632 MiB) on the card and shares it through a CUDA IPC handle (G2048_GPUW). Each client checks the shared copy against its own file before play, in 5 to 8 s, and panics on any mismatch or if the server dies.

Measured with 200 games per seed from the pool, ply 4, cprob 0.05:

| arm | cores | time | bytes |
|---|---|---|---|
| ref, seed 30001 then 30002, own weights | 4 cores (8 threads) each in turn | 193 + 190 = 383 s | reference |
| one client, seed 30001 | 4 cores (8 threads) | 192 s | same |
| two clients together | 2 cores (4 threads) each | 306 s wall | same, both seeds |

Two clients play 1.25 times the games per second of one job on the same cores. The card peaks at 6811 MiB with the server and both clients, against about 6460 MiB for one ordinary job. Mean card use is 75%.

Planner path (2026-11-23 09:05). runs/gpuw_server.sh plus the --gshared option of q.py (scheduling agent). Two clients of luck_v23 (md5 a211420f) on seeds 30001 and 30002 give the same bytes as the reference. Each client checks the 5632 MiB of weights in 2 to 4 s. Host memory of a client is about 2 GB anon plus up to 4.7 GB of file pages (f94 mapped for the check, page cache that the kernel reclaims at the cap): a 4 GB cap holds. The server's host memory is 42 MiB in steady state and 182 MiB at its peak; the planner counts 0.5 GB. With two clients of 2 cores each the card runs at 94 to 98%, so a third client or more cores per client buys little: the card is the limit at two.

## 15. Weight layout and L2 pinning for the card's value kernel (2026-11-23 morning)

Tool: src/bin/repr_wlayout.rs. It rebuilds the leaves of the rung 3 node dump (speed agent's net/nodes.dump, 24 requests, 275,482 distinct leaves each) in the card's order: bucket by cells 569a, and inside a bucket the order of the insert (node, cell, tile, move). A warp is 32 leaves; a warp load is one of the 64 (symmetry, tuple) loads of value(). The L2 model is this card's: 32 MiB (cuDeviceGetAttribute 38), 16-way, sector LRU, warm across requests. The card allows at most 22 MiB of persisting lines (attribute 108).

The model is checked: live layout 10.653 sectors per warp load, the speed agent's mergeproxy gave 10.65 on the same dump. (A first model with the leaves in hash order inside a bucket gave 16.2: the node order inside a bucket matters.)

| measure | live layout |
|---|---|
| L2 requests (distinct sectors per warp load) | 10.65 a load, 21.3 a leaf |
| distinct weights per warp load | 13.28 (so 1.25 weights a sector already) |
| L2 misses (32 MiB LRU) | 0.425 a leaf: 98% of requests hit |
| sectors touched by the 24 requests | 1.93 M (59 MiB of 5632), tables 2 (38.7%) and 5 (61.3%) |
| share of requests in the hottest 1 / 4 / 8 / 16 / 22 / 32 MiB | 34 / 61 / 77 / 90 / 94 / 98% |

Layouts (each one gives the same sum in the same order, so the same bits):

| layout | sectors per warp load | L2 misses a leaf |
|---|---|---|
| live (cell j of the pattern in bits 4j to 4j+3) | 10.653 | 0.425 |
| another tuple cell in the low nibble (a pattern reorder, free in the kernel) | 11.19 to 12.60 | 0.385 to 0.435 |
| greedy per tuple: the 3 index bits of the sector offset chosen freely | 9.823 (0.922) | 0.388 (0.913) |

The greedy offsets are two low bits of one cell and one bit of another (for example tuple 0: bits 0, 1 and 12).

L2 pinning (hottest sectors chosen on the same data, so an upper bound): pinning 8, 16 or 22 MiB, with LRU for the rest, gives 0.373, 0.325 and 0.298 misses a leaf against 0.425.

Reading. The value kernel makes 21.3 L2 requests a leaf and 98% of them hit. The 11-21 measurement (SPEED.md) found the kernel latency-bound on L2 requests, not on memory bandwidth. So the cost scales with the L2 requests, and misses are a small part. Pinning cuts at most 30% of 0.425 misses a leaf. If a miss costs about three hits, misses are about 6% of the kernel's time and pinning saves at most 2% of it. The best static layout cuts the requests by 7.8%. At 53.5% of card time for the value kernel, that is at most 4% of card time, and it needs a bit permutation in the kernel index, the upload and the G2048_GPUW check. Both are under the 10% bar agreed with architecture. The floor of any layout is set by the 13.28 distinct weights a warp load: lanes read different weights, and no static order puts the weights of 32 different boards in the same sectors. The lever on the card is fewer distinct weights per warp load (the leaf order, which the speed agent tuned) or fewer leaves.

Tuple-major order (coordinator's question, 2026-11-23 09:25, repr_wlayout ... tmajor). One warp reads one tuple for 32 (leaf, symmetry) items sorted by that tuple's table address, one sort per tuple and request (8 x 8 = 64 items a leaf). L2 requests a leaf, against 21.3 live: full sort 3.76; bucket sort on the top 20, 16, 12, 8 index bits 3.97, 8.22, 13.57, 16.73. The requests fall 5.7 times with a full sort. The cost: the sort handles 64 items a leaf where the live sort handles one. The live one-pass sort (histogram, scan, scatter) cost 0.158 ms on about 600,000 leaves at rung 4, about 0.26 ns an item, so 64 items a leaf at rung 3 (275,482 leaves) is about 4.6 ms a request against 0.395 ms for the whole value kernel. The same-bits sum then needs the 64 values of every leaf written and read again in order (70 MB a request each way). So tuple-major costs about 12 times the kernel it would speed up. It is dead on cost, before any card work.

Card bench of the sector layout (queued): src/bin/repr_wlbench.rs runs td.cu's value() on the dump's leaves (tables 2 and 5 on the card, 1 GiB) in file order and in the layout of src/repr_wperm.rs, checks the bits leaf by leaf and against Net::v, and times both. The live patch (G2048_WPERM=1, default off) is runs/data_wperm.patch: the idx4 hook in kernels/td.cu, the device function, and the permuted upload in src/fastgpu.rs. With G2048_GPUW it panics, because the shared copy is in file order.
Sizing from the architecture agent's profile (nsys, 100 games from 28672, one shared client, 2026-11-23 10:2x): ch_value_p is 50.6% of kernel time (2.44 of 4.82 s), ch_insert_c 20.2%, ch_combine_p 17.8%; by the server's events the value step is 8.3 of 40.1 s of server time, and about three quarters of server time is outside the kernels. So the 0.922 layout is worth at most about 4% of kernel time and 1 to 2% of server time. The bench runs once to measure it.

Card bench with the control (2026-11-23 15:2x, repr_wlbench, rung 3 dump, 24 requests, 6.61 M leaves, card otherwise idle), best over cycles 1 to 3:

| kernel | registers | ms a request | against file order |
|---|---|---|---|
| file order (live code) | 48 | 0.273 | 1.000 |
| permuting code, identity offsets 0,1,2 (file-order weights) | 106 | 0.255 | 0.935 |
| permuting code, the sector layout | 106 | 0.236 | 0.867 |

All three give the same bits on every leaf (0 of 6,611,563 differ), and file order matches Net::v (0 of 68,160). So the 0.867 splits into code generation 0.935 (the permuting code makes the compiler use 106 registers and schedule the loads differently) and the layout itself 0.236 / 0.255 = 0.927. The proxy predicted 0.922 for the layout: it holds within 0.5%. Per request the total ranges 0.841 to 0.914. On the server (2.44 s of value kernel in 13.8 s busy per 100 games) the total is worth about 2.3%.

Register test (2026-11-23, architecture's question): the live file-order kernel with only --maxrregcount changed, same bench. 64 registers (spill 112 bytes) 1.107 of live, 96 (spill 160) 1.072, 128 (spill 144) 1.065; same bits for all (0 of 6,611,563). The card was 72% busy with other jobs, but cycles 1 to 3 agree to 0.3%. The register count alone does not give the 0.935 of the WPERM code. The gain comes with the idx4 arithmetic, so it is taken with WPERM.

## 16. Play-time solve sizing (2026-11-23)

repr_solve (src/bin/repr_solve.rs). Model: tiles of 2048 and up become anonymous blocks that slide but never merge. Canonical form is the least of the 8 relabelled symmetric images, and states are layered by the small-tile sum.

To the win: 51 real 31744 arrival boards (f94_3ply_31744, small sum 1024). None solves. Each layer is 3.34 to 3.91 times the last (median 3.60), and a 3M-board layer is reached after 12 to 15 layers, with a median of 10.9M states. The win is about 512 layers away. The exact solve also goes over 40M states on every near-win board tried (btb_over32766 small sum 2046, btb_sum32740, btb_sum32700), because the losing lines run on until the board locks. Exact solving to the win is closed.

## 17. Frame tables as decision diagrams (2026-11-23, repr_mdd)

Two exact frame tables were read as words [placement, digits of the free cells, move] in rank order. Each table was built into its minimal acyclic automaton, which is the reduced MDD with that variable order (Daciuk et al. 2000, incremental, sorted input).

| table | contents | moves explicit (2 bits) | moves MDD | MDD against explicit |
|---|---|---|---|---|
| g7_14_13_12_11_10_8_7_7 (8 free cells) | 57.6M | 13.7 MB | 1.25M nodes, 8.7M edges, 41.6 MB at 5 bytes an edge | 3.02 |
| g7_14_13_12_11_10_8_8 (9 free cells) | 363.2M | 86.6 MB | 6.66M nodes, 46.6M edges, 222.3 MB | 2.57 |

The diagram is about 7 edges a node, so nearly every node keeps all 7 digit branches, and little is shared. Even at 1 byte an edge it would be 0.6 and 0.5 of the 2-bit array, and that is with no pointer at all, which no real diagram can do. The dense ranked array is already close to the floor for the moves.

Values were measured by statistics, because the value diagram of the small table passed the 4 GB job cap. The small table has 16.8M distinct f32 among 57.6M, with an order-0 entropy of 22.87 bits a value (0.715 of the 4 bytes). The 9-cell table has 46.0M distinct, at 23.99 bits (0.750). The top 16 bits have 3,626 and 4,977 distinct values, at 8.4 and 9.1 bits. So the values hold about 23 bits of real detail each and have no shared structure for a diagram to merge. Decision diagrams are closed for these tables. If the values were ever cut to bfloat16, entropy coding would give 9 bits, but that is lossy and the byte check would fail.

Stage-goal solves (coordinator's (a) and (b), 2026-11-23). Success means a merge makes a new tile of the goal code. Failure means the small sum passes the cap or the board locks. The state cap is 60M canonical boards (1.5 GB at 24 bytes).

- Arrival boards (31744): goal 16 fits in 8k states, goal 32 in 0.25M, goal 64 at cap +96 in 10 to 15M states. Every move is worth 1.000. The solve fits but never changes a move.
- Lean's turning boards: 30 of 1,500, every 47th. The goal is the next cascade merge: the lowest tile of the chain down from the largest small tile. A chain down to 4 or 2 folds whole, and then the goal is the tile above its top. Cap +32:
  - 16 of 30 fit, at 0.02M to 51.7M states with peak layers up to 36.8M. 14 go over 60M.
  - Of the 16 that fit, 4 have every move at 0 and 12 have moves that differ.
  - The exact best move agrees with the played move on 10 of the 12.
  - The 2 disagreements split against Lean's replay survival to +512. On board 611 the exact R is right (replay R 1.00 against the played L 0.88). On board 235 the exact U is wrong (replay U 0.25 against the played D 0.58).
- Read: a cap short enough to fit measures something other than survival, and a cap long enough does not fit. No gain is visible. The line is closed. The +64 and +128 passes run on for the record.

## 18. Representation and storage ideas, round 3 (2026-11-23 23:15)

The aim is ideas that change what the player can know or compute, not only bytes. There are no odds here. The last one is the target the coordinator set: the part of free12-2k our games reach.

1. Static-function move tables (ribbon retrieval, Dillinger and Walzer 2021; MWHC hashing). A 2-bit move for each of a fixed set of keys, at about 2.2 bits a key, with no keys stored. A 1e9-board set is 275 MB. Queries outside the set return junk, so it pairs with idea 2 or with a membership test that holds by construction, such as a masked frame.
2. Xor or binary fuse filters (Graf and Lemire 2020, 2022) as a "this board is in the table" test, at 9 bits a key for a 0.4% false-positive rate. Together with 1, a whole exact move table costs about 11 bits a board, against 64 bits of key plus 2 of move in a hash table.
3. Exception tables against a policy (the Syzygy "don't care" idea, made general). Store only the boards where the exact move differs from what the f94 search plays. Measured on our frames, search agrees with the table on most boards, so the table shrinks to its disagreements, and each disagreement is a lesson for the player.
4. WDL-style quantized values (Syzygy WDL). Keep the success rate as 4 to 8 bits of log-odds of failure, not an f32. Section 17 measured 23 bits of real detail in our f32 values, most of it noise far below any move-changing gap. A move-preserving quantizer, picked per board so the best move does not change, is lossless for play.
5. DTZ-style split. Keep 2-bit moves for the boards play reaches, and values only at the boundary where search reads them. Syzygy keeps DTZ for one side only and lets search do the rest.
6. Elias-Fano or partitioned Elias-Fano for sorted masked keys (Ottaviano and Venturini 2014). That is 2 + log2(U/n) bits a key with random access, in place of 8-byte keys. With n = 1e9 in a 2^48 key space, about 22 bits a key.
7. Learned index over sorted keys (Kraska et al. 2018; PGM-index, Ferragina and Vinciguerra 2020). Locate a key in a sorted on-disk layer with one 4 KiB read. It turns an NVMe-resident table into one I/O a probe, at 0.1 to 1 ms a probe.
8. GPU-resident static hash tables (cuCollections static_map; WarpCore, Juenger et al. 2020; BGHT bucketed cuckoo, Awad et al. 2023). Probe the exact tables from inside the card's search, so a table probe is a leaf evaluator like f94 at about 1e9 probes a second. Free card memory, about 3 GB beside f94, holds about 1e9 entries at 2 bits plus a fuse filter.
9. A reached-set tablebase, the coordinator's target. Hold only the masked boards our games visit, plus the boards one move and one spawn away, which is what the record's lookup reads to pick a move. The census (repr_reach, started) counts the distinct masked boards in our 4,500 traced games and how fast new ones appear. If the set saturates near 1e8 to 1e9, idea 1 plus 2 holds it in 0.1 to 1.5 GB.
10. Values for the reached set without the full table: retrograde over the reach closure with f94 at the cut (bounded retrograde). Exact inside the envelope, with the network outside. The earlier envelope table equalled 3-ply because the boundary was the network. The new part is a deep envelope (tens of layers) built from where our games go, not from a fixed depth.
11. A table that learns. Keep a persistent memo of exact sub-solves (the stage-goal solver, the frame solver) keyed by masked board, which grows as our games visit and is shared across games and runs. Over many games the hot set gets exact values for free. Needs a persistent mmap hash table with eviction by visit count.
12. The record's own pruning knobs as storage levers: STSL (small-tile sum limit), the deletion threshold, and "keep only optimal branches". Sweep them on 4442f-2k layers to find the smallest table that keeps every move our boards need. Their help gives 40% as the threshold for 32k endgames.
13. Hot and cold tiering by visit frequency. Keep the top 1% of boards (which may cover 90% of visits) in RAM or on the card, and the rest on NVMe behind a learned index (7). The census gives the coverage curve that sizes the tiers.
14. Symmetry plus anonymity beyond the 8 board symmetries. Masked large tiles are interchangeable, so a board and its images under relabelling are one key. The record already masks to 0xF. The next step is colour-blind folding of small-tile pairs that never interact within the horizon, a canonical form of "independent regions". It can collapse the free cells into products of smaller tables.
15. Delta-coded layer streams. Write each sum layer as sorted keys with byte-aligned deltas and LZMA, so generation streams to disk in fixed RAM. The record's generator already uses layers and LZMA, so this is mostly a question of whether its compressed formats (bc_*.md) fit 90 GB.

Picked first: 9, with 1, 2 and 13 for the storage. The census decides it. If our games visit a small saturating set, the record's knowledge for our boards fits in under 2 GB, and the only question is how to compute those values (10, or the record's generator over a reached-envelope seed set). Started 23:15 as repr_reach on the r3 traces, L = 4 (free12-2k stage) and L = 3 (4442f-2k stage).

Second idea, one that changes what the search can compute (2026-11-23 23:40). Two quick checks on the rung 3 node dump closed two candidates:
- Leaf reuse across moves: WITHDRAWN. I read 0.0% overlap between neighbouring requests of the dump, but G2048_NODEDUMP writes only every 40th request (architecture, 11-23), so neighbours are 40 requests apart, and one request mixes many games. The right count is architecture's treestat (SPEED.md 19:57): 23.0 to 24.3% of a root's leaves were in the same game's previous-move tree. The live answer is ct1chk's LEAFTT=22 hit rate on the real request stream.
- Symmetric duplicates among leaves (src/bin/repr_symdup.rs): 6,546,416 orbits in 6,611,563 leaves (0.990). Evaluating one board per orbit would save 1%. Dead.
Started: 16-bit weights (src/bin/repr_qflip.rs). f16 or bf16 halves f94 from 5.6 to 2.8 GiB on the card and in host memory. That leaves room for a second network beside f94 on the 8 GB card, which changes what the search can compute. The tool rounds the weights and counts how often the last-ply move decision changes over the dump's 6.6M leaves, with the f32 value lost when it does. It goes to the networks agent for a win-rate check only if the flip rate is tiny.

Bounded RTDP (McMahan et al. 2005) on the real game with trivial [0, 1] bounds, 120 s a board, 16 boards (repr_solve certify with SOLVE_NOEXACT):
- Only 1 of 12 near-win boards certifies its root move: btb_over32766 board 4500, in 6.2 s and 3.4M states.
- The other 11 touch 17.5M to 46.7M states and stop with gaps of 0.05 to 0.07 (small sum 2020 and 2046) or nearly the whole [0.1, 0.99] (small sum 1980).
- Arrival boards (31744) stay at [0, 1] after 70M states.
- Read: a bound-guided search does not certify the root move in under about 10M states, so it is not a better critical-move engine than architecture's deduplicated expectimax with an f94 frontier.

Sampled share check (2026-11-24, scheduling agent's idea). The full client compare read all 5.9 GB of f94 at each segment start, and RSS peaked at 5.3 GB for about 10 s. Now servenet reads its card copy back against the file once after the upload. Only if that is equal does it write HANDLE.verified (its pid as text) before the handle. The handle file format is unchanged at 76 bytes, so live players built before this keep working. A client built after this (shared_weights in src/repr_gpushare.rs) that finds HANDLE.verified with the server's pid compares a sample: 1 in 64 chunks of 64 KiB, 1.6% of the weights or about 92 MiB, with the start rotated by pid. A wrong network differs in every chunk, so the sample finds it, and the server's read-back covers corruption on the card. G2048_GPUWFULL=1 keeps the full compare. The bytes of play cannot change, because the same card weights are used. It takes effect when the server restarts on target/release/repr_gpushare (md5 below) and the player is rebuilt with the new library.

Reached-set census (2026-11-24, src/bin/repr_reach.rs). The input is 4,500 rung-3 games from the r3_s* traces. Tiles of 2048 and up are masked to one code, as the record's 0xF, and boards are folded over the 8 symmetries.

| stage | visits | distinct boards | seen once | 50% / 90% / 99% of visits in the top | distinct after 1125, 2250, 3375, 4500 games |
|---|---|---|---|---|---|
| 4 large tiles (free12-2k, 30720 to 32767) | 7.64M | 2.18M | 62% | 120k / 1.42M / 2.10M | 0.87M, 1.41M, 1.82M, 2.18M |
| 3 large tiles (4442f-2k and the like) | 32.3M | 7.28M | 59% | 303k / 4.05M / 6.96M | 3.07M, 4.79M, 6.13M, 7.28M |

The set does not saturate. Distinct boards grow as games^0.66 (4 large) and games^0.62 (3 large), Heaps' law. Extrapolated to 1e6 games, that is about 77M and 210M distinct boards. A free12 layer holds 1e10 to 1e11 boards (the record's help), so our games touch about 1e-5 to 1e-4 of it.

What it would take to hold the part we reach. The moves alone for the boards we visit fit easily: 2.2 bits a board in a ribbon retrieval table is 0.6 MB now and about 21 MB for 1e6 games. The record's lookup also reads the values of every board one move and one spawn away, about 30 a visited board. That is 65M now and about 2.3e9 for 1e6 games, which is 3 GB at 11 bits a board with a fuse filter. The storage fits on our disk, and even on the card. The obstacle is computing those values: an exact value needs the full forward closure of each board, which is what makes free12 1 TB+. So for analysis, the record's knowledge of our boards is cheap to store and expensive to compute. The only way in is the record's own generator, run over the whole stage.

16-bit weights (2026-11-24, src/bin/repr_qflip.rs). The input is the rung 3 node dump: 4.32M last-ply move decisions over 6.60M distinct leaves, read from tables 2 and 5. The largest weights are 1.67e6 and 1.13e6, so plain IEEE half overflows on 25,496 weights.

| format | value error, mean / max | decisions changed | f32 value lost when changed, median / max |
|---|---|---|---|
| f16 after a power-of-two scale per table | 64 / 1,316 | 3.10% | 66 / 1,301 |
| int16, linear scale per table | 76 / 599 | 2.29% | 48 / 627 |
| bfloat16 | 534 / 11,260 | 9.74% | 291 / 12,420 |

The changed decisions are near ties. The value lost is small against board values of 1e5 to 1e6, but 2 to 3% of last-ply moves change, and that is far from same bytes. int16 is the best of the three. It halves f94 on the card (5.6 to 2.8 GiB) at the cost of those flips. It is an option only if a win-rate check shows the flips are free, and only if something needs the 2.8 GiB, such as architecture's level arrays or a second network. It is not adopted.

## 19. The record's 4442f-2k table, sizing (2026-11-24)

The record's own generator ran headless: formation_core was built in my copy, with the AD algorithm, STSL 96, 2 threads and no compression. The planner killed it at its 5 GB cap at 01:42, after 31 of the 1,072 layers in 2.7 minutes. Boards per layer (output_live):

| layer | 16 | 20 | 24 | 26 | 28 | 30 | 31 |
|---|---|---|---|---|---|---|---|
| boards | 2.37M | 9.21M | 22.2M | 30.9M | 41.7M | 54.6M | 61.8M |

On disk a layer is 8 bytes a board (layer 31 is 494 MB), and the first 31 layers are 3.0 GB. Peak memory is about 80 bytes per board of the newest layer (two raw arrays, the input, the output and the growth headroom of 1.6 to 1.8x).

The growth ratio falls slowly: 1.185 at layer 24, 1.130 at layer 31. ln(ratio) times the layer stays near 4 (4.1 at 24, 3.8 at 31), so the layers grow like layer^4, polynomially, not exponentially. If that held to layer 500, a layer would hold about 3e12 boards, which is the TB scale of the record's free tables. It must flatten once the masked large tiles (64 and up) and the STSL bound on small tiles bind, but these 31 layers do not show where. The deleted layer files freed the 3 GB.

## 20. Where our games put the 1024, 512 and 256 after 31744 (2026-11-24, src/bin/repr_chain.rs)

The input is 3.72M boards to move from the 4,500 rung-3 traced games, taking those with the four blocks (16384 8192 4096 2048) and a 1024. Boards are folded so the blocks read smallest.

- Blocks: one layout, row 0 (cells 0 1 2 3), in 92.6% of boards. 8 layouts cover 99%.
- The 1024, 512 and 256 have 149 distinct absolute placements. 3 cover 50%, 4 cover 90% (1024 at 4 with 512 at 5 and 256 at 6, or some of them absent), and 25 cover 99%.
- As a relative shape (the 512 one step from the 1024, the 256 one step from the 512) there are 79 shapes. 1 covers 50% (no 512 and no 256 yet), 3 cover 90%, and 12 cover 99%.

So our play holds the chain in the snake cells 4, 5, 6 almost always, and a model that fixes them sees 90% of our boards. The free cases are the other 10%, spread over about 145 placements. They are where a fixed model is blind.

Representation that holds the tiles free at an affordable size, three options ordered by cost:
1. Anchor-relative tuples (egocentric n-tuples). Index each tuple by cells relative to the 1024's cell, with weights shared across anchor positions. The weight count is that of one placement, so the size is about uni8q's. Rare placements get the same weights moved with the anchor. That is generalization by translation, the same idea as a convolution.
2. Placement-class context. Separate weights for the top K absolute placements plus one shared class for the rest. K = 25 covers 99% of our boards, at 26 times a fixed model. With relative shapes, K = 12 covers 99%.
3. An exact reference for testing 1 and 2. Lean's capped free solve is 1.4e11 states over all placements of the three tiles (about 1,320 for 3 tiles in 12 cells). Cut to the 25 placements that hold 99% of our visits, it would be about 1.4e11 x 25 / 1320, or about 2.7e9 states. That is a solve we could afford as an analysis reference for what a free model should learn, not for play.

## 21. Round 4: exact play from a compressed store (2026-11-24 and 25)

The goal is a small store that plays exactly like the record-size tables. The scratch files are in opt3/ of the data agent's scratchpad.

### The 32512 stage store against uni8q

The input is a weighted closure of the 32512 stage under uni8q's own advice, built from every arrival (src/bin/repr_closurep.rs). In eps-set mode it plays every allowed move where uni8q advises and every legal move where it does not. The cut keeps the boards that carry 99.99% of the need weight.

| store | boards | size | sets equal to uni8q | paired play (8,192 games) |
|---|---|---|---|---|
| plain cut, solve A values | 8.74M | 39 MB (u16) | 98.08% | -0.13 +- 0.08 |
| eps-set cut | 11.61M | 51.89 MB | 99.83% | -0.05 +- 0.03 |
| eps-set cut + fringe (value only) | 11.61M + 6.78M | 82.20 MB | 99.84% | -0.01 +- 0.02 |
| the same, u16-grid eps rule (G2048_CSMASK=3) | 11.61M + 6.78M | 82.20 MB | 99.986% | -0.00 +- 0.00, 8,190 of 8,192 games identical |

uni8q itself is 21 GB. Three things closed the gap:
1. The cut has to follow the eps set. A board that only the eps set reaches is missing from a plain cut.
2. A missing child reads 0, and that shrinks the set. The fringe (src/bin/repr_fringe.rs) is every listed child of a cut board that the cut does not hold. Solve A values it.
3. uni8q's mask compares afterstate values on blku's u16 grid, because pass_a stores T::of of the spawn mean. The store has to round each afterstate mean the same way before the eps test. The unrounded margins of the last 92 narrower sets were 0.000200 to 0.000212, and rounded they are 0.000198, which is 13 steps against eps = 13.1 steps (opt3/edgecheck.py).

The 8 sets that still differ are one-step edges on about 3 positions.

### Chained store with Lean's gap shift (32512, levels 0 to 5)

On the 8.74M real boards of the cut, with 119M child reads:
- The u16 value code costs about 2e-10 a game in every arm. u12 costs 4e-5 to 1.6e-4 a game.
- 15.4% of child reads miss the bag. They are list exits at levels 2 to 4: 3.6%, 6.7% and 3.8% of all reads.
- Holes (a listed arrangement, in the window, class missing) are 0.6% of the misses. They are the default content cap of the level solves (h over 2^(G-1)+32), not the bag key.
- Keeping gap boards unshifted (relative rules k7, k6, k5) does not lower the miss on real boards. It stays at 15.4% while the store grows from 3.39M to 4.19M, 5.30M and 6.70M boards. It only helps on image roots, where the miss falls from 20.2% to 15.0%.

### st14 sizing (G 6, target 14, from real arrivals at 12288)

The closure (src/bin/repr_closurest.rs) starts from 2,493 arrivals from the r4 traces, with f94 greedy in the stage and beam K 2^20. Each round adds the exits that carried 90% of the out mass of the round before.

| round | listed | won | out (list / frame) | dead | beam drop | no-gap 99% / 99.9% | all in stage 99.99% |
|---|---|---|---|---|---|---|---|
| 0 | 1,050 | 0.419 | 0.537 (0.504 / 0.034) | 0.025 | 0.018 | 17.3M / 57.5M | 345M |
| 1 | 1,282 | 0.548 | 0.397 (0.362 / 0.034) | 0.033 | 0.023 | 18.4M / 64.5M | 389M |
| 2 | 1,725 | 0.619 | 0.316 (0.281 / 0.034) | 0.038 | 0.027 | 19.5M / 71.3M | 450M |
| 3 | 2,337 | 0.720 | 0.204 (0.170 / 0.035) | 0.045 | 0.030 | 20.3M / 77.2M | 508M |
| 4 | 3,504 | 0.739 | 0.179 (0.144 / 0.035) | 0.049 | 0.033 | 21.0M / 82.8M | 579M |
| 5 | 4,956 | 0.764 | 0.146 (0.111 / 0.035) | 0.052 | 0.038 | 21.7M / 90.2M | 655M |

The list exit falls about 25% a round, because new arrangements bring their own exits. The frame exit (tile sum 16896 or hcap 80 still in stage) stays at 0.035, and only a wider frame removes it. Round 6 and a rerun at K 2^22 follow.

Rounds 6 to 9 at K 2^20, and the round-6 list at K 2^22 (2026-11-25):

| round | listed | won | out | beam drop | no-gap 99% / 99.9% | all in stage 99.99% | states from 14336 |
|---|---|---|---|---|---|---|---|
| 6 | 7,147 | 0.773 | 0.128 | 0.044 | 22.3M / 96.3M | 742M | 1.27e12 |
| 7 | 10,357 | 0.789 | 0.098 | | 23.0M / 102.8M | 823M | 1.74e12 |
| 8 | 16,123 | 0.794 | 0.083 | | 23.6M / 106.2M | 890M | 2.72e12 |
| 9 | 25,009 | 0.795 | 0.075 | | 23.7M / 109.2M | 951M | 4.16e12 |
| 6 at K 2^22 | 7,147 | 0.797 | 0.141 | 0.006 | 23.7M / 121.8M | 1.11e9 (all in stage, 99.99%) | 1.27e12 |

The rounds stopped after round 9 because won gained only 0.0004. Most of the beam drop at K 2^20 was won mass: the same round-6 list gives 0.773 at K 2^20 and 0.797 at K 2^22. So the beam, not the list, held won near 0.795. The round-9 list at K 2^22 is queued.

## 22. free12_2048 and 4442f_2048 sizing from real play (2026-11-25)

Tools: opt3/f12trace.py (stage decisions of a trace, walls masked to 15, least of the 8 turns; F_TOP picks the walls), opt3/f12cov.py (held-out coverage), src/bin/repr_freeclos.rs (closure, now with CLOS_DUMP; its f94 rule read zeros under 31744 before the fix), src/bin/repr_freemc.rs (sampled free play), src/bin/repr_freesolve2.rs (reach-restricted solve by rounds, bounds V_L with exit 0 and V_U with exit 1, growth rule of bounded RTDP).

| stage | games | decisions a game | distinct boards / decisions | our stage win | held-out coverage, 1/16 .. all of the even games |
|---|---|---|---|---|---|
| free12 (16384 8192 4096 2048) | 5,614 | 912 | 1.73M / 5.12M | 0.8164 | 32.0, 41.7, 51.7, 61.6, 70.5% (1.08M boards at 2,807 games) |
| 4442f (16384 8192 4096, no 2048) | 5,729 | 927 | 2.15M / 5.31M | 0.9799 | 25.0, 34.0, 44.0, 54.3, 64.1% (1.33M boards at 2,865 games) |

- Coverage grows about 10 points a doubling of games. The late third of each stage is held best (77 to 78%) and the early third worst (49 to 64%). Extrapolated, 99% of free12 needs about 500k games and about 12M boards.
- The record standalone (381 traced games) and we never visit the same boards: 0.29% and 0.39% overlap on free12, 0.011% and 0.001% on 4442f. It holds the walls as a square and we hold them as a row.
- f94 cannot judge the square: from the record's roots it dies at a small sum near 500.
- Closures from 562 of our free12 arrivals under f94 greedy: 12.95M states at 2^-22 (72% of the mass under the floor) and 50.4M at 2^-26 (16.9% under, won 0.556). They hold 61.5% and 67.6% of the real decisions of the other games (thirds 82 / 68 / 53% at 2^-26).
- The all-moves closure from the record's 296 roots at 2^-24 holds 15.6M decisions and 34.2M need states, and leaves 91% of the mass under the floor. An exact solve over the whole reach is therefore TB scale, but a restricted solve on a policy's reach is cheap.

## 23. After-31744 policy iteration in frontier mode (2026-11-27)

Setup: the 5,567 rung-4 arrivals at 31744 (stack5, player_stack5bl.conf, luck_v42) as roots. The free model uses free12 keys, and the window leaf is the second 2048. The floor is 2^-24, and deviations are expanded at 1/1024. The live moves come from BLIST batches by architecture (w32b.sh, the CPU path). Tools are in the scratchpad's opt3: w32pi_A3.sh (pass A, freesolve14), w32pi_Ft.sh and w32pi_loopG.sh (frontier passes, freesolve15), w32share.py (shares and the live-play simulation), w32cert.py (strict certificates, one-step dead mass), and w32pi_Fsum.txt (one line per pass).

- Strict mode: src/bin/repr_freesolve14.rs, FREE_UNKSTRICT=1. A state without a live move takes the bounds (0, 1). A certificate (Q_L alt > Q_U played) is then a proof whatever the live player does there.
- Frontier mode: src/bin/repr_freesolve15.rs, FREE_FRONTIER=1. A state without a live move is a leaf (0, 1) and is not expanded. Only those first unknown boards go to the next batch. The byte check ran on 279 roots: freesolve15 without the frontier matches freesolve14 line by line, and its clean masses (policy weight through live moves only) equal the frontier masses to 6 digits.
- Pass A (14) sent each f94 subtree below an unknown board to the batch. That gave 20.7M and 17.8M boards a batch, and the unknown reach fell only from 0.090 to 0.080 a pass, because live play never visits most of those subtrees. Pass A also sent boards with no legal move (463k and 551k MOVE 9 lines). Frontier mode keeps those dead.

| pass | won | dead | floor | unknown | frontier mean sum | frontier boards | run length (moves) |
|---|---|---|---|---|---|---|---|
| F1 | 0.0003 | 0.0105 | 0.0511 | 0.9381 | 31867 | 457,026 | 91 (after F1's batch) |
| F2 | 0.0063 | 0.0122 | 0.0631 | 0.9184 | 31926 | 577,898 | |
| F3 | 0.0169 | 0.0146 | 0.0733 | 0.8951 | 31985 | 586,618 | |
| F4 | 0.0268 | 0.0169 | 0.0821 | 0.8742 | 32030 | 518,734 | |
| F5 | 0.0337 | 0.0187 | 0.0892 | 0.8584 | 32062 | 431,206 | |
| F6 | 0.0383 | 0.0199 | 0.0948 | 0.8470 | 32081 | 345,844 | 167.5 |
| F7 | 0.0413 | 0.0208 | 0.0990 | 0.8390 | 32097 | 274,767 | 174.6 |
| F8 | 0.0435 | 0.0213 | 0.1024 | 0.8329 | 32107 | 215,454 | 179.3 |

Masses are policy weight through live moves only. Run length is the mean number of moves of a simulated live game (4 per root, real boards) before it meets a board without a live move. It was 22 after batch 0 and 60 after batch 1. A pass costs 0.9 to 2.0 CPU minutes, and a batch 1 to 3 minutes on 3 cores; most of the wall time was queue. The loop stopped after F8 by the coordinator's rule: the run length grew 4.2% and then 2.7%.

What the passes proved:
- Through live moves alone, the stack5 player makes the second 2048 with probability at least 0.0435 and dies with probability at least 0.0213. Both are lower bounds. The real stack5 window loses 0.177, and dead plus unknown plus floor (0.957) covers that.
- Strict certificates are near nothing. Pass A 2 had 5,387 (0.0187 win points), F6 had 2,379 (0.0008) and F8 had 2,521 (0.0009). All of them sit at sums 32768 to 32895, on envelope and search moves. There is no certificate in the squeeze (32640 to 32767), and none on u8m_CD or sq8y moves of any weight.
- The live player leaves the boards answered so far quickly. The frontier sits early (mean sum 31867 to 32107, against a window end near 32768), and the run length stalls near 180 of about 470 window moves.

What they did not prove:
- No convergence. At the stop, 0.833 of the policy mass meets a board without a live move. So the window value of the live player is bracketed only between 0.0435 and 0.979.
- No improvement is shown, and none is ruled out. With most leaves at (0, 1), a missing certificate is not evidence that the live move is optimal. The 413,996 deviation-only frontier boards (itF8A_dev.bin) were never answered, so alternatives deeper than one unknown board have Q_L near 0.
- The dead-mass check against the real 0.177 cannot close while the unknown mass is this large.
- The floor stayed under 0.12 (0.102 at F8), so the switch to 2^-25 never happened.

Why it stalls: the frontier is a breadth-first expansion of the live player's reach. Each answered board spawns about 2 times its empty cells new children, and most of those are unknown again. So a pass moves most paths one move deeper: the mean sum moved +59, +58, +45, +32, +20, +15, +10. Reaching the window end this way takes hundreds of passes. The fix is to let the batch itself run the closure: answer a board, play the live move, enumerate the spawns and answer those in the same job, layer by layer down to the floor. The live reach above 2^-24 is about 30M decisions (pass A 2's R is 32.9M states). At the batch rate of about 4,000 boards a second on 3 cores, that is about 2 hours of one job, with no pass round trips.

## 24. u8x stores, the square frame, and folders to delete (2026-11-27)

S is the session scratchpad, M is /mnt/steamlibrary/g2048math.

### u8x mask stores

Script S/opt3/u8xstore/u8xstore3.sh, frozen tools in S/opt3/u8xstore/bin. It is the u8m_CD recipe on u8x, with sqX and sq8y asked first as in stack6. It starts when Lean's u8x pair reads 0 or above.

| cut | arrivals at 31744 | floor |
|---|---|---|
| C | 1 in 10 of the recipe's 5,567 | 2^-33.3 |
| D | all 5,567 | 2^-29.5 |
| E | 48,084 of Lean's 53,427 (9 games in 10) | 2^-32.61, the depth of D per arrival |

Store 1 is C + D (u8x_CD.cs). Store 2 is C + D + E (u8x_CDE.cs). The other 5,343 of Lean's arrivals are held out, and bin/msmiss.sh replays both stores from them with G2048_MSMISS=1 (stack6 with u8x at table 2, luck_v43b on the CPU path, seed 1127). On u8m_CD with the real uni8q the same replay gave 0.15 misses a game on 200 held-out arrivals.

Two facts for the next recipe. The old table form is 4.2 times slower than the block form in the closure (173 s against 41.5 s on the same small cut, cold and warm). mask9q.py writes mask9.py's bytes in bounded memory.

### What a square-frame table chain needs from the storage tools

Lean sized d8's frame (THEORY 11.37): cascade 3.4e9 states, endgame 2.1e10, last stage 2.3e10, squeeze with a one-move ring 2.1e10.

- Lists: no change. A table finds a board by hashing the cells of its tiles of 2^G and more, and every listed arrangement is stored under its 8 turns (blku find). Any placement can be listed. The list tool reads a pool of real boards, and Lean ran it on d8's.
- Masks: no code change in repr_closurem, mask9q.py or unionm9b.py. They need the square tables as TABLE and CLOS_FIRST, and entry boards in the square frame. Only d8's 973 arrivals exist. Our player never reaches the square, so no arrivals of our own exist, and a store's coverage follows its entries (56 arrivals held 99.14% of uni8q's real decisions, 557 held 99.85%).
- Store: no change. The m4 store is keyed by the least of the 8 turns of the whole board, and G2048_MSTORE takes a list of stores, one per table index.
- Size: at our tables' 0.5 to 0.9 bits a state the four tables are about 5 to 6 GB of masks in all (estimate, no square table has masks yet). They are read on demand, so a first chain can play from its full masks with no store.
- Player: the masked-table lookup has no row assumption. The frames (a top row and two walls), the envelope table and the free12 store hold row boards only, so a square board gets advice from square tables and the search alone. The player takes up to 64 --umask tables. Not run: no square table was played in the player.

### Folders to delete

Stand-in test outputs of the store pipeline, about 410 MB, safe to delete: S/opt3/u8xstore/t2 and S/opt3/u8xstore/t2_dest. A safety check refused my removal on 2026-11-27. S/opt3/u8xstore/t3, t4 and test_logs are small test outputs too.

## 25. New data agent, 2026-11-27 evening: exact luck, arrival dictionaries, the armed set

S is the session scratchpad, M is /mnt/steamlibrary/g2048math. My files are in S/data2. Ideas: IDEAS_1125.md, "Data representation, 2026-11-27 (new agent)", 17 ideas.

### Exact luck (the bold line)

The idea: inside a table stage the result is nearly a known number once the arrival board is known, because the table's exact value of that board is calibrated on real play. So "result minus exact arrival value" is a luck column of the whole late stage.

First read, no new compute. Sample: the 20,000 old-live games from empty (conf a81d905e0877, seeds 1 to 5, M/traces/base). Values: sq8y's exact value of the arrival board at 32640 (my predecessor's dense probe re-solve, M/chain/sq8y_probe_vals.txt and entry32640_sq8y.txt).

| estimator | rate | error | variance ratio to plain |
|---|---|---|---|
| plain | 75.69 | 0.303 | 1.00 |
| luck bands (luckfit --line) | 75.85 | 0.226 | 1.81 |
| exact column alone | 75.74 | 0.209 | 2.11 |
| luck bands + exact column | 75.80 | 0.174 | 3.05 |

- On the 50,948 ring entries the value is calibrated in every band (0.8645 against 0.8618 real; bands 0 to 0.3: 0.148 against 0.147; 0.3 to 0.6: 0.489 against 0.471; 0.6 to 0.8: 0.706 against 0.688; 0.8 to 0.85: 0.824 against 0.822; 0.85 to 0.9: 0.893 against 0.892). Its variance is 0.0074 against 0.119 for the win flag.
- The column's mean is not zero. It is the regret of real play against the table after the arrival: -0.0027 +- 0.0015 at 32640 (50,948 games). So the column is for paired reads of arms that play the same conf from the arrival sum on. For arms that differ after the arrival it would subtract the effect under test. For an absolute headline give the read with and without it.
- Arrivals are few in kind. At 31744: 53,427 arrivals, 1,982 distinct boards up to turns, top 10 boards 50.7%, top 100 82.2%; nine tenths of the games hold 98.50% of the arrivals of the last tenth. At 32640: 50,948 arrivals, 3,436 distinct, top 100 71.6%; 96.09% held out. So the value store for this column is a dictionary, not a table.
- Tools: runs/xvcol.py (make: dictionary from probe files, keyed by the least of the 8 turns; col: X.xv beside X.out for luckfit --pair --common .xv). M/xv/xv32640_sq8y.npz holds 397,126 boards. With the probe file's border boards, 17,547 of the 17,549 arrivals at 32640 of the five base runs are in it.
- Residual variance after the 32640 column is mostly "did the game reach 32640" (between-group 0.038 of 0.058). Reach-only bound of the variance when the arrival value is known from sum X on: 32640 0.080, 31744 0.047, 30720 0.032, 28672 0.025, 16384 0.008 (plain 0.18).

Per-spawn form. With a value for every board, each spawn has luck V(board that came) less the mean over the spawns, mean zero for any V (Lemma 137). Two tools:
- src/bin/repr_closurev.rs: values on a mask closure by one backward pass, with bounds lo and hi (a board under the floor counts 0 and 1). First fact: from few arrivals the floor eats the whole value (6 arrivals at 2^-20: 0.9992 of the visit mass falls under the floor and hi - lo is 1). Paths only stay above the floor when thousands of arrivals merge, so the bounds are only tight on a cut like D. That run is queued (valD.sh).
- src/bin/repr_xluck.rs: per-spawn luck of a tracex trace from such a value file.
- src/bin/repr_winluck.rs: per-spawn luck inside the carry windows of THEORY 11.42. A window board has 8 different tiles of 64 and more, a spawn never changes them, so `blk 4 6 8 --probe` values every board a spawn can give.

### Armed set (one waiter per job)

- S/opt3/u8xstore/u8xstore5.sh: the u8x stores, after the pair's read if it is 0 or above. It is u8xstore4.sh with the /mnt floor at 30 GB (was 50, which left 12 GB of room; a cut stops itself at its floor plus 1) and with the job function renamed mkcut. In u8xstore4.sh the function was named cut, so every "| cut -c" of the script called it; the tiny end-to-end run in the short lane showed the empty md5.
- S/opt3/opt3u/handoff2.sh: option 3 pricing after the pair's read (unchanged).
- S/data2/after_pair.sh: after the pair's read it queues the replay test of msmiss.sh (59.5), valD.sh (58) and sqxstore.sh (57).

### sqX small store

- sqX starts at tile sum 32740 and its entries are at 32640. A closure of sqX alone dies as free play before sqX speaks. repr_closurem now takes CLOS_AFTER (tables asked after the table), and the sqX closure asks sq8y and uni8q after it.
- First signal, 50 entries at floor 2^-16: sqX's set differs from sq8y's answer on 890 of 31,991 boards where sqX advises (2.8%). Script S/data2/sqxstore.sh builds the exact store and tech A's spec store and replays both against ring1.out.

### macroxue's tables (coordinator's question, 18:00)

Facts in section 12. Added today: the key space is 21,767,823,360 slots, 3.4e9 computed, 58 bits on disk per computed slot. A table of this kind (five tiles fixed, 11 free cells with tiles to 512) in our layered form is 5.2e10 states for one placement, largest layer 1.8e8; the unit "make a 512 beside five walls" with tiles to 256 is 1.5e10 states at G = 9. With four fixed tiles and 12 free cells it is 4.5e11. uni8q's 956 arrangements hold 376 distinct placements of the tiles of 1024 and more. In the row frame the frozen form gave 0.4064 on 11-15 (lab_row_par), so the kind fits the block frame only.

### Exact luck, state at 2026-11-28 00:50 (same 20,000 old-live games)

| columns beside the luck bands | error of the rate | variance ratio | valid for |
|---|---|---|---|
| none (today's read) | 0.226 | 1.81 | every read |
| epoch luck, short-lane tables (K 9, 8, 7 at the 64 threshold) | 0.161 | 3.56 | every read |
| epoch luck, larger tables (K 9, 8, 7, 6 at 64; K 8, 7 at 128), a column per table and band | 0.136 | 4.95 | every read |
| the same + closure luck of the last stage (per-spawn, uni8q's cut D values) | 0.118 | 6.55 | every read |
| epoch luck + 32640 arrival column | 0.120 | 6.34 | arms with the same conf from 32640 |
| epoch luck + calibrated 31744 arrival column | 0.102 | 8.91 | arms with the same conf from 31744 |

- Epoch luck (src/bin/repr_epochluck.rs). On a board whose tiles of 2^G and more are all different, a spawn never changes those tiles. So every board a spawn can give is a board of the block game "K blocks, make a tile 2^G" and has an exact value there. 77.9% of all moves qualify at G = 6 and 89.6% at G = 7. By number of blocks at G = 6 the moves are 24% K 5, 19% K 4, 13% K 6, 5.3% K 7, 1.5% K 8, 0.15% K 9. The values are the block game with the blocks on the layouts real play visits (all 8 turns of each layout, so moves between visited layouts count). Tables: K 9 5.7e7 states, K 8 2.1e8 (18 layout classes), K 7 3.2e8 (4 classes, 98.3% of its spawns valued), K 6 4.8e8 (1 class, 94%); 14 to 47 s each. The last epoch alone (K 9, 21 spawns a game) lifts the bands from 1.81 to 2.42. Columns must stay apart per table: summed over K the read falls to 3.3 to 3.8.
- Carry-window luck (repr_winluck, THEORY 11.42) was the first form: K 8 only, values through `blk --probe` on a pool of 761,608 boards. Epoch luck replaces it.
- Closure luck. repr_closurev on uni8q's cut D (the u8m_CD recipe, sq8y asked first): 84,105,510 boards, 75,734,103 where uni8q advises (the 11-25 count), 0.0178 of the visit mass under the floor, 216 s on 2 cores, 0.47 GB. Entry bounds lo 0.8135 and hi 0.9042: lo is near real play (0.822 against 0.827 on the base arrivals), hi is loose because the max takes branches with unknown mass. repr_xluck values 99.9% of the spawns after 31744 (439 a game); the luck sum has mean -0.0043 +- 0.0026. Value file M/xv/u8D_closure.val (1.35 GB, u64 board + f32 lo + f32 hi per board, by layer).
- 31744 arrival column: u8x's probe values rank arrivals better than uni8q's closure values (correlation with the result 0.114 against 0.073; column 7.40 against 5.93), though u8x lost as a table and reads 2.5 points high. runs/xvcol.py calib maps a dictionary value to the real result by 20 value bands (pooled to be monotone, mean kept): M/xv/xv31744_u8xcal.npz. Without calibration the column's mean (-0.023) moved the absolute read by 2 points, because luckfit applies a column uncentred.
- Use: `bash runs/xluck.sh X.out [X.tr]` (one planner job, 2 cores, 5 GB) writes X.xv; `luckfit.py A.out --pair B.out --common .xv`. The side file is wider than 33 numbers. Two unpaired halves of 8,000 games differ by +- 0.23 with it, +- 0.50 with the bands, +- 0.68 plain.
- Remaining variance sits in games that end between 16384 and 31743 and in won games. Next: the closure luck from 30720 (uni6x asked after sq8y, uni8q, st11k; queued as val6x.sh) and for the squeeze tables st13c, st12i, st11k.

### sqX small store, result (2026-11-27 23:13)

sqX's reach from the 50,948 ring entries at floor 2^-32.7 (sq8y and uni8q asked after sqX): 11,336,979 boards where sqX advises. Its set differs from what sq8y gives on 2,230,065 (19.7%): another set on 648,204, no sq8y advice on 1,581,861 (1,322,910 of them outside sq8y's list). Exact store 9.99 MB against 5.6 GB. Replay of the 50,948 entries: 2 game lines differ from sqX whole, same wins. Both are won games in the overtime past tile sum 32790, on boards under the closure's floor. tech A's spec store: 1,816,538 rows, 8.14 MB, 830 lines differ, +0.043 +- 0.015 against the control (sqX whole +0.033 +- 0.020). A rebuild at floor 2^-40 runs (M/chain/sqxstore_work40).

### Block-frame unit of macroxue's kind (2026-11-27 night)

`blk 4 9 5 --only LAYOUT`: five anonymous walls that never move, 11 free cells with tiles to 256, win = a 512 made. 3.14e10 states a layout, 63 minutes on 2 cores, 1.2 GB. The tiles of 512 and more of d8's entries stand on XXX./XX../..../.... (976 of 976 at 30720, 971 of 973 at 31744). Ours stand on XXXX/X.../..../.... (98.6% at 30720, 98.5% at 31744). On d8's layout the exact value from d8's entries is 0.99559 at 30720 and 0.99775 at 31744 (failure 0.44% and 0.23%; d8 loses 0.3 to 0.5% there). From an empty region the same game is worth 0.363. The row layout from our entries is running.
