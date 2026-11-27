/-! Leaf.lean: what an error on the leaves of a search costs (MATH.md Lemma 126). Values are integers (points).
Core Lean only. -/

/-- a player that picks the move with the best estimate loses at most twice the error of the estimates -/
theorem choice_loss (a b a' b' e : Int) (ha : a - a' ≤ e ∧ a' - a ≤ e) (hb : b - b' ≤ e ∧ b' - b ≤ e) (pick : a' ≤ b') :
    a - b ≤ 2 * e := by omega

/-- a one-sided error: if the estimates are never above the truth (b' ≤ b) and the estimate of the chosen move is
exact, the chosen move is truly at least as good as every estimate. Low leaves make a search miss good moves, they do
not make it pick a move that is worse than it thinks. -/
theorem pessimism_safe (b b' a' : Int) (hb : b' ≤ b) (pick : a' ≤ b') : a' ≤ b := by omega

/-- the loss of the choice is bounded by the error on the move that should have been chosen plus the error on the
move that was chosen: with exact values on the path (error 0 on the chosen move) only the undervalued move counts -/
theorem choice_loss_split (a b a' b' ea eb : Int) (ha : a - a' ≤ ea) (hb : b' - b ≤ eb) (pick : a' ≤ b') :
    a - b ≤ ea + eb := by omega

/-- the max over moves moves by at most the largest change of a move (used for the inner nodes of the search) -/
theorem max_shift (a b a' b' e : Int) (ha : a' - a ≤ e) (hb : b' - b ≤ e) : max a' b' - max a b ≤ e := by
  simp only [Int.max_def]
  split <;> split <;> omega

/-- undervaluing the leaves by at most e undervalues the max by at most e and never overvalues it -/
theorem max_under (a b a' b' e : Int) (ha : a' ≤ a ∧ a - a' ≤ e) (hb : b' ≤ b ∧ b - b' ≤ e) :
    max a' b' ≤ max a b ∧ max a b - max a' b' ≤ e := by
  simp only [Int.max_def]
  split <;> split <;> omega
