# Methods from outside 2048 for the last stage (search 2026-11-14)

Scope: ideas from other games and from planning/RL that could raise P(32768) from the 16384+8192+... stage. Our base: 71.7%, record 87.67%. Already closed on our side: envelope solve, rollouts, information relaxation bounds, measured-rate boundary, fresh late tables on scrambled layouts.

Only abstracts, HTML pages and search snippets were read. Most PDFs came back as binary and were not read. So the numbers below are the ones visible in abstracts or HTML text. Where a number is from a forum or a secondary page, the entry says so.

Ranked by expected gain for our last stage. Gains are my rough guesses, not measurements.

---

## 1. Bounded pruning at chance nodes (Star1/Star2) plus chance-node transposition, used to buy depth

- Sources:
  - Hauk, Buro, Schaeffer, "*-Minimax performance in backgammon", CG 2004. https://papersdb.cs.ualberta.ca/~papersdb/view_publication.php?pub_id=824
  - Veness, Blair, "Effective use of transposition tables in stochastic game tree search", CIG 2007. https://cgi.cse.unsw.edu.au/~blair/pubs/2007VenessBlairCIG.pdf
  - Hauk preliminary numbers on bug-gnubg: https://lists.gnu.org/archive/html/bug-gnubg/2003-08/msg00428.html
- Idea: Star1 cuts a chance node once the partial weighted sum plus (remaining probability times the upper bound U) cannot beat the best sibling move. Star2 adds a cheap probe of one child per chance outcome first. Veness and Blair store bounds for chance nodes in the transposition table.
- Measured: Star2 with probing and move ordering lets backgammon programs search full-width depth 5 instead of 3 under tournament time (abstract). Chance-node TT cuts Star2 search effort by 37% (abstract). A forum test on a toy domain showed a 25.5x node reduction (informal).
- Mapping: our values are win probabilities in [0,1], so U = 1 and L = 0 are always valid bounds. That is the condition Star1 needs and that expected-score expectimax lacks. Frame lookups give exact values (U = L) at many leaves, and the information relaxation bounds we closed as a policy tool can serve as a tighter U here. Max-over-moves with a running best is the alpha. In the last stage most moves are clearly bad, so cutoffs should be frequent. The gain is depth: one more ply in the last stage. For scale, macroxue went from 68.0% at depth 6 to 70.7% at depth 7 (their README).
- Cost: medium. A change to the search code only, no training. Needs an upper bound per leaf (1, or a frame bound, or the relaxation bound), and move ordering by the network value. Can be checked on node count first at equal decisions, then on win rate from saved 16384 starts.
- Expected gain: +1 to +3 points if one extra ply fits in the same time.

## 2. Tablebase rescoring of training targets and a phase-specific late network (Lc0, gnubg, checkers)

- Sources:
  - Lc0 rescorer description: https://google.18789066745.workers.dev/chanind/lc0_colab_notebooks and https://draft.lczero.org/blog/2021/04/joking-ftw-seriously
  - gnubg nets by phase (contact, crashed, race, bearoff) and training method: https://lists.gnu.org/archive/html/bug-gnubg/2003-11/msg00104.html , https://compgammon.blogspot.com/p/how-to-make-backgammon-bot.html
  - Wang, Müller, Schaeffer, "Deep dive on checkers endgame data", CoG 2023. https://leonardowjq.github.io/publication/2023-08-21-Deep%20Dive%20on%20Checkers%20Endgame%20Data
  - CeresTrain (chess endgame nets trained from tablebases): https://github.com/dje-dev/CeresTrain
- Idea: Lc0 rewrites the outcome of every training game from the first tablebase position onward with the tablebase value. All its best nets are trained this way (no Elo number published). gnubg splits play into phases with one net each, and a phase net is trained first by TD and then supervised on rollout-labelled reference positions. In checkers, a net trained on a small random subset of the Chinook database, plus a dynamic choice between the net and a 1-ply search, reaches about 96% accuracy on WLD. CeresTrain reports 97.9% WLD accuracy for a KRPvKRP net trained in 4 hours on one GPU.
- Mapping: (a) every TD target in a game that enters a frame should be replaced by the frame's exact win probability, and the TD chain should bootstrap from that exact value backwards. (b) A separate last-stage win-probability net (we have envfit) trained supervised on frame values plus luck-adjusted outcome labels of states just outside the frames. The checkers result says the net generalises from a small sample of exact values to the rest of the table, which is what we need for layouts the frames do not cover. The "net or 1-ply search" switch is cheap to copy: trust the net where its training error was low, search where it was high.
- Cost: low to medium. Uses frames we already have. One training run on the GPU.
- Expected gain: +1 to +2 points, mostly on near-frame states.

## 3. Partial information tables: store bounds where the exact value is unknown

- Source: Björnsson, Schaeffer, Sturtevant, "Partial information endgame databases", ACG 2006. https://staff.ru.is/yngvi/pdf/BjornssonSS06.pdf . Forum note on a 9-piece draughts build: https://www.damforum.nl/viewtopic.php?p=91310
- Idea: run retrograde analysis even when some successors are unknown. Store a lower and upper bound per position. Large parts of the 10-piece checkers databases resolved this way (abstract). The forum build reports 74% exact, 2% fully unknown, and the engine clips its heuristic value into the stored interval during search (informal).
- Mapping: our frames are exact only inside a fixed layout family. Outside, a frame build with unknown boundary values set to [0,1] (or to [relaxation lower bound, relaxation upper bound]) gives an interval per state. Many late states will have a narrow interval. In search, clip the network's leaf value into that interval. This also feeds item 1, because an interval is exactly the L and U that Star1 uses.
- Cost: medium. A frame-build variant with interval arithmetic, and twice the storage per state.
- Expected gain: +0.5 to +2 points. It extends frame coverage without needing exact boundary values, which is where our measured-rate boundary failed.

## 4. Exact DP of a simplified game as an evaluation feature (Zweistein, EinStein würfelt nicht)

- Source: Hsueh, Hsu, "Zweistein: a dynamic programming evaluation function for EinStein würfelt nicht!", arXiv 2502.15547 (2025). https://arxiv.org/html/2502.15547v1
- Idea: drop the hard rule (captures), solve the simplified game exactly in under a second (5^6 states per side), and store a distribution of the outcome, not a single expected value. The leaf value is a probability composed from two CDFs. Search covers what the simplification ignores.
- Measured: won TCGA 2023 (429 wins, ahead of 414 and 401). Against ODEMA, win rates of 0.52 to 0.62 at depths 2 to 7 over 100,000 games each. Even with EWNNY from depth 4. 52% faster per call. On a capture-free position the estimate was 0.589 against an exact 0.564.
- Mapping: a simplified 2048 where the board is reduced to the chain of large tiles plus a count of free cells and a "small tile mass" resource, solved exactly for P(reach 32768). Its output becomes one more input feature, or a prior that the n-tuple net corrects. Our closed relaxation bounds were used as bounds and as a policy. This is different: the relaxed value is a feature, and search plus the net fix its bias.
- Cost: medium. Designing the abstraction is the hard part. The solve itself is small.
- Expected gain: +0.5 to +1.5 points, high uncertainty.

## 5. Direct policy search on the win rate for a few late-stage weights (Tetris)

- Sources:
  - Gabillon, Ghavamzadeh, Scherrer, "Approximate dynamic programming finally performs well in the game of Tetris", NIPS 2013. https://papers.nips.cc/paper_files/paper/2013/file/7504adad8bb96320eb3afdd4df6e1f60-Paper.pdf
  - Thiery, Scherrer, "Improvements on learning Tetris with cross entropy". https://hal.archives-ouvertes.fr/inria-00418930
  - Survey: "The game of Tetris in machine learning", arXiv 1905.01652. https://arxiv.org/pdf/1905.01652
- Idea: in Tetris, a survival game with a rare-failure structure like ours, the cross-entropy method tuning a small weight vector directly on the outcome beat value-based TD by orders of magnitude (350,000 lines for Szita and Lörincz, 35 million on the simplified board for BCTS). CBMPI matched CE with about a tenth of the samples.
- Mapping: do not retrain the net this way. Tune a handful of last-stage knobs directly on the win rate: the mix weight between the n-tuple value and the win-probability net, the frame trust threshold, a per-rung bonus, a depth switch threshold. Evaluate each candidate from saved late starts with luck-adjusted evaluation, which already cuts games needed 8 to 10 times.
- Cost: low code, high game count. With 10 knobs, CE needs about 20 to 50 iterations of 50 to 100 candidates.
- Expected gain: +0.5 to +1.5 points. Cheap to stack with items 1 to 3.

## 6. Online TD search and a transient memory during the late game (Dyna-2)

- Sources: Silver, Sutton, Müller, "Sample-based learning and search with permanent and transient memories", ICML 2008. https://icml.cc/imls/conferences/2008/papers/564.pdf . "Temporal-difference search in computer Go", Machine Learning 2012. https://webdocs.cs.ualberta.ca/~mmueller/ps/2012/2012-Silver-Temporal-difference-search.pdf
- Idea: keep the trained weights (permanent memory) and add a small weight set trained online by TD on simulated games from the current position (transient memory). The value used in search is the sum. In 9x9 Go, transient alone matched UCT and both together clearly beat UCT (no figure in the abstract).
- Mapping: the last stage keeps the same large tiles in place for hundreds of moves. A transient correction trained on short simulations from the current board would specialise the net to this layout. It differs from the closed rollouts because rollouts were used as the value, and here they only train a correction that search then uses.
- Cost: high per move. Only worth running in the last 500 moves.
- Expected gain: 0 to +1.5 points, uncertain.

## 7. Sparse sampling at chance nodes with Star bounds (Monte Carlo *-minimax)

- Source: Lanctot, Saffidine, Veness, Archibald, Winands, "Monte Carlo *-minimax search", IJCAI 2013. https://ar5iv.arxiv.org/html/1304.6057
- Idea: sample c spawn outcomes per chance node with replacement and keep Star1/Star2 cutoffs on the sample.
- Measured: at equal time, the sampled versions beat their full-width versions in every game tested. star2ss beat Star2 85.0% in Can't Stop, about 60% in Ra. It was weak in EWN for lack of a good evaluation. It helps most when the chance branching is large.
- Mapping: the 2048 spawn branching is at most about 2 times the empty cells, and in the late stage the board is crowded, so the branching is small. Sampling is useful only for the extra ply beyond what item 1 gives, and it adds variance near 0 and 1 win probabilities.
- Cost: low once item 1 exists.
- Expected gain: 0 to +1 point.

## 8. Multilevel splitting for late-state data and for evaluation (RESTART, generalized splitting)

- Sources: Botev, Kroese, generalized splitting, Statistics and Computing 2012. https://springerlink.bibliotecabuap.elogim.com/content/pdf/10.1007/s11222-010-9201-4.pdf . Glasserman et al., "Multilevel splitting for estimating rare event probabilities", Oper. Res. 1999. https://pubsonline.informs.org/doi/references/10.1287/opre.47.4.585
- Idea: define nested levels and clone trajectories that reach each level. The rare probability is the product of conditional level probabilities. Levels too close or too far apart make the clone count blow up or die out.
- Mapping: the rungs are natural levels. Cloning at each rung (with fresh spawn seeds) gives many more late-stage training states and lower-variance per-rung success estimates per CPU hour. It also gives the per-rung failure states for item 2's supervised set. This mostly pays through faster measurement of items 1 to 5.
- Cost: low.
- Expected gain: indirect. It speeds up the measurement of the other items.

## 9. Start states of intermediate difficulty (reverse curriculum)

- Source: Florensa et al., "Reverse curriculum generation for reinforcement learning", CoRL 2017. https://arxiv.org/abs/1707.05300
- Idea: train from start states whose current success rate is between 10% and 90%. Find new ones by short random walks from the previous set.
- Mapping: weight late-stage TD or supervised training toward states where our player's win probability is between 0.1 and 0.9, because states near 0 or 1 teach little. This is a sampling rule for items 2 and 6.
- Cost: low.
- Expected gain: small alone, +0.3 to +1 inside item 2.

## 10. Classification losses for value nets

- Sources: Farebrother et al., "Stop regressing: training value functions via classification for scalable deep RL", 2024. https://arxiv.org/abs/2403.03950 . Success-probability Bellman with binary cross-entropy, Stanford CS224R report 2026: https://cs224r.stanford.edu/projects/pdfs/Armaan%20Alan%20Abraham%20submission_416253123/cs224r_final_report_2026.pdf
- Idea: train value with cross-entropy (HL-Gauss or binary) instead of MSE. Abstract claims clear gains on Atari, chess, Wordle and robotics from robustness to noisy targets. No numbers on the abstract page.
- Mapping: for the win-probability net, use binary cross-entropy on a logit output with TD targets in [0,1]. Our targets are noisy near rare wins, which is the case the paper names.
- Cost: low. A loss change in envfit.
- Expected gain: +0 to +0.5 points.

## 11. ChanceProbCut forward pruning

- Source: Schadd, Winands, Uiterwijk, CIG 2009. https://cris.maastrichtuniversity.nl/en/publications/chanceprobcut-forward-pruning-in-chance-nodes/
- Idea: predict a deep chance node value from a shallow search with a fitted linear model and cut when the prediction is far outside the window. Smaller trees and stronger play in Stratego and Dice (no numbers in the abstract). Lanctot et al. say the gains from forward pruning at chance nodes have been small.
- Mapping: an add-on to item 1.
- Cost: medium.
- Expected gain: 0 to +0.5 points.

## 12. Goal-probability heuristic search (MaxProb)

- Sources: Kolobov, Mausam, Weld, "A theory of goal-oriented MDPs with dead ends", arXiv 1210.4875. https://arxiv.org/pdf/1210.4875 . Steinmetz, Hoffmann, Buffet, "Goal probability analysis in probabilistic planning", JAIR 2016. https://www.jair.org/index.php/jair/article/view/11027 . Klößner, Hoffmann, Steinmetz, Torralba, "Pattern databases for goal-probability maximization", ICAPS 2021. https://people.cs.aau.dk/~alto/papers/icaps21b.pdf
- Idea: heuristic search (LRTDP-style) with admissible upper bounds on goal probability. The 2021 paper builds upper bounds from projections onto variable subsets, solved exactly.
- Mapping: the pruning half is item 1. The solve-what-the-policy-visits half is our closed envelope solve. The projection bound is one more source of U for item 1 and of intervals for item 3.
- Cost: medium.
- Expected gain: small beyond items 1 and 3.

## Lower ranked, read and set aside

- Threshold objective in Yahtzee. https://www.ifaamas.org/Proceedings/aamas2019/pdfs/p2159.pdf . Confirms that maximising expected score and maximising win chance are different objectives. We already have a win-probability net, so nothing new.
- Glenn, Fang, Kruskal, retrograde approximation with Newton's method for one-player Can't Stop, CG 2006. https://www.springerprofessional.de/a-retrograde-approximation-algorithm-for-one-player-can-t-stop/2891308 . Built for games with cycles. 2048 has no cycles (the tile sum grows), so plain retrograde already works.
- Klondike lower bound with UCT and hindsight optimisation, 35% wins. https://ojs.aaai.org/index.php/ICAPS/article/view/13363 . A rollout-family method, and rollouts are closed for us.
- Stochastic MuZero, about 510,000 average score on 2048. https://iclr.cc/virtual/2022/poster/6832 . Below n-tuple programs. No last-stage method.
- Syzygy WDL/DTZ split. https://talkchess.com/viewtopic.php?p=513581 . Engines probe only WDL inside search and DTZ at the root. Mapping: keep a small win/lose-only frame index in RAM for search and the full probability table on disk for root decisions. A memory trick, no direct win-rate gain.
- Contrastive goal-conditioned RL (Eysenbach et al. 2022). https://arxiv.org/pdf/2206.07568 . Made for goal reaching in continuous control. No fit to a known-model game.
- Splitting and importance sampling for RL (OFFER, APE). https://arxiv.org/pdf/2106.10566.pdf . Rare-event estimation for policy evaluation. Item 8 covers what we can use.

## Note on the record

A secondary wiki page (https://www.doc.surf/wiki/2048-video-game) and a copy (https://irc.pcper.com/2048-ai.html) quote a 2025 program using expectimax plus pre-built tablebases: 99.9% for 16384, 86.1% for 32768, 8.4% for 65536 over 1,200 games. I did not find the primary source. Its numbers are close to the 87.67% record and point the same way: tables plus deeper search.
