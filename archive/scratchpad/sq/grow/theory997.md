### 9.97 Growing the arrangement list from real-root exits: one round cuts the weighted miss from 6.28% to 1.34%, and the holes are content-cap cuts (Lean agent, 2026-11-25)

The chained store holds six levels. Level L is the 32512 stage solved with every tile halved L times (G = 8 - L, target 15 - L, two tiles of 2^(10-L) count as won). A board with a gap is shifted to the next level and read there. Data's 2-ply read on the 8,738,303 real roots of 32512 (`opt3/roots32512_plain9999.bin`, from the record player's own arrivals) found 15.4% of child reads with no value. That count gives the same weight to every root. I weight each read by root weight x spawn probability / empty cells instead (`src/bin/exitarr.rs`). On that measure the miss was 6.28% of the read mass, so most of the unweighted misses sit under roots that are almost never visited.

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

