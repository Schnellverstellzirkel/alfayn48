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
