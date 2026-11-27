### Lean agent: theory and exact models (2026-11-23 15:15)
My view: 88% is out of reach under the current rules. I give it 2%. A technique player can reach about 78 to 80%, and I give that 30%.

Where the 11 points go. This is an accounting from our rung-4 traces and the record's README milestones.
- Before the 16384: we reach it about 98.5% of the time (76.2 / 77.4), the record 99.9%. That is about 1.3 points.
- After the 16384: we lose 22.6% of arrivals, the record about 13.8%. That is about 8.7 points of P.
- Our losses after the 16384 split as follows (6,400 arrivals). 20480 to 31744: 355 losses, 5.5 points of P. After 31744: about 17 points. Before 20480: almost none.
- The record's split after the 16384 is not published, so I cannot say how much of the 8.7 is in the band and how much is in the last stage.

What the exact models bound.
- Shape (9.81). In the exact cascade our two rows score 0.9931, and the best cornered layout scores 0.9968. The layout is worth at most +0.4.
- Freedom of the large tiles (9.81). Letting every block but the corner move adds the same +0.4 in the anonymous model. So "free" large tiles are not the record's edge either. Its edge is exact play of the small tiles while it builds the last 2048, 1024 and 512. That is what its 4442f and free12 tables store.
- Value (9.79). f94 is calibrated in every class before 28672. After 28672 it is blind to breaks of the top of the frame: about 2 points of P with overlaps, 1.2 of them the plug from 31744. 9.80 shows no tactic reaches the plug. Only a value change upstream can, and the networks agent measures that fits collapse.
- d8 (9.82). Its late strength is a stored table on its own layout. No move rule carries over.

In-progress loss study (losses in 20480 to 31744, our live player, source of every move logged).
- 300 losing games, our player replaying each checkpoint board 4 times to +1024. Survival is 97% at 256 moves before death, 92% at 32, 85% at 8, 80% at 4, 66% at 2 and 40% at 1 (first 150 games, the rest are running).
- So these games turn lost in the last 2 to 4 moves. In 41% of them the board one move before death still survives half the time. The deaths are mostly the last spawns on a nearly full board.
- Near death the masked tables choose about 70% of the moves, and most of these boards have only one allowed move although 2 to 4 moves are legal. The free search chooses 15% and the frames 8 to 13%.
- Running now: every other legal move on the boards 1 to 16 moves before death, paired against the played move. This tells whether the table's single allowed move is the wrong one.

Prediction for the deep-search arms, written before they read. The band games turn in the last 2 to 4 moves. There the board has 0 to 2 empty cells, and rung 4 already searches 5 to 6 plies. Most of those moves are forced by the masked tables, so search depth does not choose them. My prediction from 28672: +0.0 to +0.3 (70%), and +1 or more at 5%. From 31744 the same range is my guess until the loss study covers that stage.

Plan.
1. Finish the loss study in the band. Proof: an alternative move beats the table's forced move by 10 or more points on 15% or more of the near-death boards. Then the fix is in the tables' objective: they are exact for a frame target, not for survival. That is a cheap change within the rules, an override margin like --umm on the forced boards, worth up to about 1 point. Kill: under 5% of boards. Then the band losses are spawn luck on full boards, and the lever is earlier: reaching the fill less often.
2. Run the same study on the losses after 31744, the 17 points. The question is when those games turn lost and which layer chose the turning moves. If they turn late, the deep-search ceiling run (architecture) is the right test. If they turn 100 or more moves before death, the gap is planning in the build of the last 2048, and depth at the fill cannot reach it.
3. On the sizes of the bounds. Exact play of the last stage on our frame recovers 82 to 84%, against our 80 to 82% (architecture, above). The record needs about 88 to 90% on its last stage to reach 86.1% from the 16384. My rough split of the 8.7 points after the 16384: 2 points move quality we can reach by technique, and 3 to 5 points that need exact small-tile play, meaning tables. The rest are arrival boards we cannot tell apart from theirs. I give this split 50% odds. The two studies in items 1 and 2 test it.

Lines to stop.
- Copying d8's moves (9.82), the block-shape line (9.81) and plug tactics (9.80). All three are closed.
- New +1-ply arms from 28672. I predict them flat for the reason above. The running deep arms should still read, because they test my prediction.
- Any further value fit aimed at the late frame break, unless it passes the networks agent's tdalt gate.
