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

