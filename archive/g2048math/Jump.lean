-- Jump.lean: the target of the previous afterstate when the game takes the search move, and what exact values on
-- the path of a policy do not give. Core Lean only.
-- At a board the 1-ply move is a1 (reward r1, value v1, one-move backup b1) and the search move is a2 (r2, v2, b2).
-- gap = (r1 + v1) - (r2 + v2), adv = (r2 + b2) - (r1 + b1), e1 = v1 - b1, e2 = b2 - v2.
-- The previous afterstate holds p. A learner at its TD fixed point on the 1-ply path has p = r1 + v1.

/-- On-policy 1-ply target at a jump: the error of the previous afterstate is minus the gap. -/
theorem onp_error (r1 v1 r2 v2 p : Int) (hp : p = r1 + v1) :
    (r2 + v2) - p = -((r1 + v1) - (r2 + v2)) := by omega

/-- Search-value target at a jump: the error of the previous afterstate is adv - e1. -/
theorem sv_error (r1 v1 b1 r2 b2 p : Int) (hp : p = r1 + v1) :
    (r2 + b2) - p = ((r2 + b2) - (r1 + b1)) - (v1 - b1) := by omega

/-- The two targets differ by e2. -/
theorem sv_minus_onp (r2 v2 b2 : Int) : (r2 + b2) - (r2 + v2) = b2 - v2 := by omega

/-- Where the player prefers its own move (gap > 0) and the search prefers the other move by more than e1,
    the on-policy target lowers the previous afterstate and the search-value target raises it. -/
theorem jump_opposite (r1 v1 b1 r2 v2 b2 p : Int) (hp : p = r1 + v1)
    (hgap : (r1 + v1) - (r2 + v2) > 0) (hadv : (r2 + b2) - (r1 + b1) > v1 - b1) :
    (r2 + v2) - p < 0 ∧ (r2 + b2) - p > 0 := by omega

/-- A path with n boards, k of them jumps with gap at least g, the others with error 0:
    the sum of the on-policy errors is at most -(k * g). Stated for the sum already split. -/
theorem dip_sum (k g s : Int) (hs : s ≤ -(k * g)) (hg : 0 < g) (hk1 : 1 ≤ k) : s < 0 := by
  have h : 0 < k * g := Int.mul_pos (by omega) hg
  omega

/-- Values exact on the move of the policy and free on the other move: for any loss L there is a true value qb
    and a stored value vb of the other move such that the stored values prefer it and it loses L. -/
theorem offpath_free (qa L : Int) : ∃ qb vb : Int, vb > qa ∧ qa - qb = L :=
  ⟨qa - L, qa + 1, by omega, by omega⟩

/-- The loss of the greedy pick b against the move a is at most the undervaluation of a plus the overvaluation of b. -/
theorem greedy_loss_split (qa qb va vb : Int) (hpick : vb ≥ va) : qa - qb ≤ (qa - va) + (vb - qb) := by omega

/-- So with a not undervalued by more than e and b not overvalued by more than e, the pick loses at most 2e. -/
theorem greedy_one_sided (qa qb va vb e : Int) (ha : qa - va ≤ e) (hb : vb - qb ≤ e) (hpick : vb ≥ va) :
    qa - qb ≤ 2 * e := by omega

/-- A learner that visits its pick removes the second term: if the pick is exact, the loss is the undervaluation of a. -/
theorem greedy_trap_loss (qa qb va vb : Int) (hexact : vb = qb) (hpick : vb ≥ va) : qa - qb ≤ qa - va := by omega

/-- A policy evaluation makes the move of the policy exact and leaves the other free: the pick can then be the
    other move with a stored value above any bound, and no error on the path shows it. -/
theorem eval_blind (qa M : Int) : ∃ vb : Int, vb > qa ∧ vb > M := ⟨(if qa > M then qa else M) + 1, by split <;> omega, by split <;> omega⟩

-- The bias of a maximum over values that carry errors. Two moves with true scores a and b. Each stored score is the
-- true score plus d or minus d, the four cases equally likely. The four maxima are summed (4 times the mean).

/-- The mean of the maximum is at least the maximum of the true scores. -/
theorem max_bias (a b d : Int) (hd : 0 ≤ d) :
    max (a + d) (b + d) + max (a + d) (b - d) + max (a - d) (b + d) + max (a - d) (b - d) ≥ 4 * max a b := by omega

/-- For two equal moves the mean of the maximum is above the true score by d / 2. -/
theorem max_bias_eq (a d : Int) (hd : 0 ≤ d) :
    max (a + d) (a + d) + max (a + d) (a - d) + max (a - d) (a + d) + max (a - d) (a - d) = 4 * a + 2 * d := by omega

/-- When the moves are further apart than 2d the errors do not change the pick and the mean of the maximum is exact. -/
theorem max_bias_none (a b d : Int) (hd : 0 ≤ d) (hfar : a - b ≥ 2 * d) :
    max (a + d) (b + d) + max (a + d) (b - d) + max (a - d) (b + d) + max (a - d) (b - d) = 4 * a := by omega

/-- The bias is at most d for any two moves. -/
theorem max_bias_le (a b d : Int) (hd : 0 ≤ d) :
    max (a + d) (b + d) + max (a + d) (b - d) + max (a - d) (b + d) + max (a - d) (b - d) ≤ 4 * max a b + 4 * d := by omega
