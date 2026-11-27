/-
LuckGame.lean: the luck-adjusted estimate is unbiased over whole games (MATH.md Lemma 137, src/bin/luck.rs,
runs/luckfit.py).

What it certifies. Luck.lean shows that the luck of one spawn has mean zero, and the identity along one path. The
headline rate (76.22% luck-adjusted) needs more: over the whole random game, with a random length, a player that may
look at anything, values that may depend on the path, and weights per band, the mean of the adjusted outcome
Z - (sum of the weighted lucks) is the mean of Z, the win rate. This file proves that on any finite game tree.

The model. A game is a tree. A leaf is the end of the game (death, the 32768, or the arrival board of a dump) and
carries the outcome z. A spawn node carries the list of its outcomes: (probability p, luck term r, rest of the game).
The moves of the player are folded into the tree: whatever picks them (network, tables, frames, a search with
pruning, a random rule) only changes which subtree follows. Every number at a node may depend on the whole path
before it, because each node of a tree has its own numbers.

- `ev g` is the mean outcome E[Z] (the win rate when z is 0 or 1).
- `adj g` is the mean of Z minus the sum of the luck terms met along the path.
- `Fair g`: at every spawn node the luck terms have mean zero, sum of p r = 0.

Theorem `adj_eq_ev`: Fair g implies adj g = ev g. The probabilities need not even sum to 1 for this.
Theorem `luckrs_fair`: the luck term of luck.rs and luckfit.py at one node is fair. With probabilities summing to 1,
values u and w of the boards that can come (the search value and the second network), their means ubar and wbar taken
over the same numbers (the explicit branch of luck.rs), and weights b1, b2, c fixed before the spawn (the band of the
afterstate is known before the spawn; c is 0 unless ubar > 1), the term
  b1 (u - ubar) + b2 (w - wbar) + c (u / ubar - 1)
has mean zero. Theorem `adjusted_unbiased` puts the two together for a tree whose nodes carry that term.

What stays outside the proof. (1) The code must compute ubar from the same numbers u it uses for the luck. luck.rs
does so in its explicit branch, which every run with --cprob above 0 or with tables uses. (2) The weights must not
depend on the game they adjust. luckfit.py fits them on the other folds, which is fine, but it divides each column by
its standard deviation over all games, the adjusted game included. That breaks exact unbiasedness by a term of order
1/n. (3) Rounding in f32 and f64. Core Lean only.
-/

/-- A finite game tree: a leaf with its outcome, or a spawn with its outcomes (probability, luck term, rest). -/
inductive Game where
  | leaf (z : Rat)
  | spawn (l : List (Rat × Rat × Game))

mutual
/-- the mean outcome E[Z] -/
def ev : Game → Rat
  | .leaf z => z
  | .spawn l => evl l
def evl : List (Rat × Rat × Game) → Rat
  | [] => 0
  | (p, _, t) :: l => p * ev t + evl l
end

mutual
/-- the mean of the adjusted outcome: Z minus the luck terms met along the path -/
def adj : Game → Rat
  | .leaf z => z
  | .spawn l => adjl l
def adjl : List (Rat × Rat × Game) → Rat
  | [] => 0
  | (p, r, t) :: l => p * (adj t - r) + adjl l
end

/-- the mean of the luck terms of one spawn -/
def lmean : List (Rat × Rat × Game) → Rat
  | [] => 0
  | (p, r, _) :: l => p * r + lmean l

mutual
/-- every spawn node has luck terms of mean zero -/
def Fair : Game → Prop
  | .leaf _ => True
  | .spawn l => lmean l = 0 ∧ Fairl l
def Fairl : List (Rat × Rat × Game) → Prop
  | [] => True
  | (_, _, t) :: l => Fair t ∧ Fairl l
end

mutual
theorem adj_sub_ev : ∀ g : Game, Fair g → adj g = ev g
  | .leaf _, _ => by simp [adj, ev]
  | .spawn l, h => by
      have h2 := adjl_sub_evl l h.2
      simp only [adj, ev]
      have h1 := h.1
      grind
theorem adjl_sub_evl : ∀ l : List (Rat × Rat × Game), Fairl l → adjl l = evl l - lmean l
  | [], _ => by simp only [adjl, evl, lmean]; grind
  | (p, r, t) :: l, h => by
      have ht := adj_sub_ev t h.1
      have hl := adjl_sub_evl l h.2
      simp only [adjl, evl, lmean]
      rw [ht, hl]
      grind
end

/-- The adjusted outcome has the mean of the outcome on every finite game tree whose lucks have mean zero at
every spawn. -/
theorem adj_eq_ev (g : Game) (h : Fair g) : adj g = ev g := adj_sub_ev g h

/-! The luck term of luck.rs at one spawn node. -/

/-- weighted sums over the outcomes of one spawn: (p, u, w) -/
def psum : List (Rat × Rat × Rat) → Rat
  | [] => 0
  | (p, _, _) :: l => p + psum l
def umean : List (Rat × Rat × Rat) → Rat
  | [] => 0
  | (p, u, _) :: l => p * u + umean l
def wmean : List (Rat × Rat × Rat) → Rat
  | [] => 0
  | (p, _, w) :: l => p * w + wmean l

/-- the luck term of luck.rs and luckfit.py for the outcome (u, w) of a spawn whose means are ub and wb -/
def term (b1 b2 c ub wb u w : Rat) : Rat := b1 * (u - ub) + b2 * (w - wb) + c * (u / ub - 1)

/-- the mean of the term over the outcomes, for any ub and wb -/
def tmean (b1 b2 c ub wb : Rat) : List (Rat × Rat × Rat) → Rat
  | [] => 0
  | (p, u, w) :: l => p * term b1 b2 c ub wb u w + tmean b1 b2 c ub wb l

theorem tmean_eq (b1 b2 c ub wb : Rat) (hub : ub ≠ 0) : ∀ l : List (Rat × Rat × Rat),
    tmean b1 b2 c ub wb l = b1 * (umean l - ub * psum l) + b2 * (wmean l - wb * psum l)
      + c * (umean l / ub - psum l)
  | [] => by simp only [tmean, umean, wmean, psum]; grind
  | (p, u, w) :: l => by
      have ih := tmean_eq b1 b2 c ub wb hub l
      simp only [tmean, umean, wmean, psum, term]
      rw [ih]
      grind

/-- The luck term of luck.rs has mean zero at a spawn node, when the probabilities sum to 1 and the means are taken
over the same numbers. The relative luck needs ubar different from 0 (luck.rs adds it only when ubar > 1, and puts
c = 0 otherwise; the case c = 0 is `luckrs_fair_abs`). -/
theorem luckrs_fair (b1 b2 c : Rat) (l : List (Rat × Rat × Rat)) (h1 : psum l = 1) (hub : umean l ≠ 0) :
    tmean b1 b2 c (umean l) (wmean l) l = 0 := by
  rw [tmean_eq b1 b2 c _ _ hub l, h1]
  grind

/-- without the relative luck no condition on ubar is needed -/
theorem luckrs_fair_abs (b1 b2 : Rat) (l : List (Rat × Rat × Rat)) (h1 : psum l = 1) :
    tmean b1 b2 0 (umean l) (wmean l) l = 0 := by
  have key : ∀ (ub wb : Rat) (l : List (Rat × Rat × Rat)),
      tmean b1 b2 0 ub wb l = b1 * (umean l - ub * psum l) + b2 * (wmean l - wb * psum l) := by
    intro ub wb l
    induction l with
    | nil => simp only [tmean, umean, wmean, psum]; grind
    | cons x l ih =>
      obtain ⟨p, u, w⟩ := x
      simp only [tmean, umean, wmean, psum, term]
      rw [ih]
      grind
  rw [key, h1]
  grind

/-! A game tree whose spawn nodes carry the numbers of luck.rs. -/

/-- A game as luck.rs records it: a spawn node carries the weights b1, b2, c of its band (fixed before the spawn)
and its outcomes (probability, search value u of the board that came, second-network value w, rest of the game). -/
inductive LGame where
  | leaf (z : Rat)
  | spawn (b1 b2 c : Rat) (l : List (Rat × Rat × Rat × LGame))

/-- the outcomes of a node without their subtrees -/
def strip : List (Rat × Rat × Rat × LGame) → List (Rat × Rat × Rat)
  | [] => []
  | (p, u, w, _) :: l => (p, u, w) :: strip l

mutual
/-- the same game with the luck term of luck.rs at each outcome -/
def toGame : LGame → Game
  | .leaf z => .leaf z
  | .spawn b1 b2 c l => .spawn (toGamel b1 b2 c (umean (strip l)) (wmean (strip l)) l)
def toGamel (b1 b2 c ub wb : Rat) : List (Rat × Rat × Rat × LGame) → List (Rat × Rat × Game)
  | [] => []
  | (p, u, w, t) :: l => (p, term b1 b2 c ub wb u w, toGame t) :: toGamel b1 b2 c ub wb l
end

mutual
/-- every node has probabilities summing to 1, and a relative-luck weight only where ubar is not 0 -/
def Proper : LGame → Prop
  | .leaf _ => True
  | .spawn _ _ c l => psum (strip l) = 1 ∧ (c = 0 ∨ umean (strip l) ≠ 0) ∧ Properl l
def Properl : List (Rat × Rat × Rat × LGame) → Prop
  | [] => True
  | (_, _, _, t) :: l => Proper t ∧ Properl l
end

theorem lmean_toGamel (b1 b2 c ub wb : Rat) : ∀ l : List (Rat × Rat × Rat × LGame),
    lmean (toGamel b1 b2 c ub wb l) = tmean b1 b2 c ub wb (strip l)
  | [] => rfl
  | (p, u, w, t) :: l => by
      simp only [toGamel, lmean, strip, tmean]
      rw [lmean_toGamel b1 b2 c ub wb l]

mutual
theorem proper_fair : ∀ g : LGame, Proper g → Fair (toGame g)
  | .leaf _, _ => trivial
  | .spawn b1 b2 c l, h => by
      refine ⟨?_, properl_fairl b1 b2 c _ _ l h.2.2⟩
      rw [lmean_toGamel]
      rcases h.2.1 with hc | hu
      · subst hc; exact luckrs_fair_abs b1 b2 (strip l) h.1
      · exact luckrs_fair b1 b2 c (strip l) h.1 hu
theorem properl_fairl (b1 b2 c ub wb : Rat) : ∀ l : List (Rat × Rat × Rat × LGame),
    Properl l → Fairl (toGamel b1 b2 c ub wb l)
  | [], _ => trivial
  | (_, _, _, t) :: l, h => ⟨proper_fair t h.1, properl_fairl b1 b2 c ub wb l h.2⟩
end

/-- The headline estimator is unbiased: on any finite game tree of any player, with probabilities summing to 1 at
every spawn, the mean of Z minus the weighted lucks of luck.rs (the absolute luck of the search value, the luck of a
second network, and the relative luck where its weight is used) is the mean of Z. -/
theorem adjusted_unbiased (g : LGame) (h : Proper g) : adj (toGame g) = ev (toGame g) :=
  adj_eq_ev _ (proper_fair g h)

/-- A paired comparison of two players: the mean of the difference of the adjusted outcomes is the difference of
the win rates. -/
theorem paired_unbiased (g g' : LGame) (h : Proper g) (h' : Proper g') :
    adj (toGame g') - adj (toGame g) = ev (toGame g') - ev (toGame g) := by
  rw [adjusted_unbiased g h, adjusted_unbiased g' h']

#print axioms adjusted_unbiased
#print axioms paired_unbiased
