/-
Rank update (kernels/td.cu, RANK). One board, two legal moves.
  move 1 = the move of the 1-ply player, reward r1, afterstate value V1, 1-ply backup of the afterstate B1
  move 2 = the move of the 2-ply search, reward r2, afterstate value V2, 1-ply backup of the afterstate B2
  1-ply scores v1 = r1 + V1, v2 = r2 + V2. 2-ply scores s1 = r1 + B1, s2 = r2 + B2.
  gap = v1 - v2 (>= 0), adv = s2 - s1 (> 0), step d = gap + adv.
All values are integers (the statements are linear, so they hold for any ordered ring).
-/

/-- The step is the difference of the two Bellman residuals. -/
theorem rank_resid (r1 r2 V1 V2 B1 B2 : Int) :
    ((r1 + V1) - (r2 + V2)) + ((r2 + B2) - (r1 + B1)) = (B2 - V2) - (B1 - V1) := by omega

/-- After the full step, split in any way between a raise of V2 (u) and a fall of V1 (w),
    the 1-ply margin of the pair is the 2-ply margin. -/
theorem rank_margin (r1 r2 V1 V2 B1 B2 u w : Int)
    (h : u + w = ((r1 + V1) - (r2 + V2)) + ((r2 + B2) - (r1 + B1))) :
    (r2 + (V2 + u)) - (r1 + (V1 - w)) = (r2 + B2) - (r1 + B1) := by omega

/-- So after the full step the 1-ply player takes the move of the search. -/
theorem rank_flips (r1 r2 V1 V2 B1 B2 u w : Int)
    (h : u + w = ((r1 + V1) - (r2 + V2)) + ((r2 + B2) - (r1 + B1)))
    (adv : r2 + B2 > r1 + B1) :
    r2 + (V2 + u) > r1 + (V1 - w) := by omega

/-- Raise only: the new value of move 2 is its backup minus the residual of move 1.
    A regression would set it to the backup B2 itself. -/
theorem rank_target (r1 r2 V1 V2 B1 B2 : Int) :
    V2 + (((r1 + V1) - (r2 + V2)) + ((r2 + B2) - (r1 + B1))) = B2 - (B1 - V1) := by omega

/-- A bias e shared by the two backups (B = V + e on both moves) gives a zero step:
    the step sees no common error of level. -/
theorem rank_level_free (r1 r2 V1 V2 e : Int) :
    ((r1 + V1) - (r2 + V2)) + ((r2 + (V2 + e)) - (r1 + (V1 + e))) = 0 := by omega

/-- The regression of the rejected move on its backup is not level free: with the same shared bias e,
    the 1-ply player flips to the rejected move as soon as e exceeds the gap, although the 2-ply
    order of the two moves is the 1-ply order. -/
theorem regress_flips (r1 r2 V1 V2 e : Int) (hgap : r1 + V1 > r2 + V2) (he : e > (r1 + V1) - (r2 + V2)) :
    r2 + (V2 + e) > r1 + V1 ∧ r1 + (V1 + e) > r2 + (V2 + e) := by omega

/-- A partial step (factor num/den of the full step, 0 <= num <= den) never passes the search margin:
    den x (new margin) lies between den x (old margin) and den x adv. Raise only, integers scaled by den. -/
theorem rank_partial (gap adv num den : Int) (hg : gap ≥ 0) (ha : adv > 0) (hn : 0 ≤ num) (hd : num ≤ den) :
    den * (-gap) ≤ den * (-gap) + num * (gap + adv) ∧ den * (-gap) + num * (gap + adv) ≤ den * adv := by
  have h1 : 0 ≤ num * (gap + adv) := Int.mul_nonneg hn (by omega)
  have h2 : num * (gap + adv) ≤ den * (gap + adv) := Int.mul_le_mul_of_nonneg_right hd (by omega)
  have h3 : den * (gap + adv) = den * gap + den * adv := Int.mul_add den gap adv
  have h4 : den * (-gap) = -(den * gap) := Int.mul_neg den gap
  omega

/-- The step is zero exactly when the two orders have the same margin, and it is positive at every
    board where the two players differ (gap >= 0 and adv > 0). So the fixed points of the update are
    the value functions whose 1-ply move is the 2-ply move. -/
theorem rank_pos (gap adv : Int) (hg : gap ≥ 0) (ha : adv > 0) : gap + adv > 0 := by omega

/-
Shared weights. The value of an afterstate is the sum of n weights (n = 64). The afterstates of move 1 and move 2
share k of them. One rank step adds u to every weight of move 2 and takes w from every weight of move 1.
-/

/-- The 1-ply margin of the pair moves by (n - k)(u + w): only the weights that the two moves do not share count. -/
theorem share_margin (V1 V2 n k u w : Int) :
    (V2 + n * u - k * w) - (V1 - n * w + k * u) = (V2 - V1) + (n - k) * (u + w) := by
  have h : (n - k) * (u + w) = n * u + n * w - (k * u + k * w) := by
    rw [Int.sub_mul, Int.mul_add, Int.mul_add]
  omega

/-- A raise alone (w = 0) lifts the move of the 1-ply player by k u. -/
theorem share_onpath (V1 n k u : Int) (hk : k ≥ 0) (hu : u ≥ 0) :
    V1 - n * 0 + k * u ≥ V1 := by
  have h : 0 ≤ k * u := Int.mul_nonneg hk hu
  omega

/-- The sum of all the weights moves by n u - n w. The step with u = w leaves it where it was,
    and a raise alone adds n u at every step, which nothing in the update takes back. -/
theorem share_sum (S n u w : Int) (h : u = w) : S + n * u - n * w = S := by
  subst h; omega

theorem raise_drift (S n u : Int) (hn : n > 0) (hu : u > 0) : S + n * u > S := by
  have h : 0 < n * u := Int.mul_pos hn hu
  omega

/-- A third afterstate that shares k2 weights with move 2 and k1 weights with move 1 moves by k2 u - k1 w.
    With u = w and k1 = k2 it does not move: the step is blind to what the two moves have in common with it. -/
theorem share_third (V3 k1 k2 u w : Int) (hk : k1 = k2) (h : u = w) : V3 + k2 * u - k1 * w = V3 := by
  subst hk; subst h; omega

/-- Raise alone, m steps of at least c each: the sum of the weights has gone up by at least m n c. -/
theorem raise_drift_many (n c : Int) (hn : n > 0) :
    ∀ (us : List Int), (∀ u ∈ us, u ≥ c) → (us.map (fun u => n * u)).sum ≥ (us.length : Int) * (n * c) := by
  intro us
  induction us with
  | nil => intro _; simp
  | cons u t ih =>
    intro h
    have hu : u ≥ c := h u (List.mem_cons_self)
    have ht := ih (fun x hx => h x (List.mem_cons_of_mem u hx))
    have h1 : n * c ≤ n * u := Int.mul_le_mul_of_nonneg_left hu (by omega)
    simp only [List.map_cons, List.sum_cons, List.length_cons]
    have h2 : ((t.length + 1 : Nat) : Int) * (n * c) = (t.length : Int) * (n * c) + n * c := by
      rw [Int.natCast_add, Int.add_mul]; simp
    omega

/-! ## Lemma 89: the rank distance is the sum of two one-step residuals

`r1 + V1` is the 1-ply score of the 1-ply move a1, `r2 + V2` the 1-ply score of the 2-ply move a2,
`r1 + B1` and `r2 + B2` their 2-ply scores. `gap = (r1 + V1) - (r2 + V2)`, `adv = (r2 + B2) - (r1 + B1)`.
`e1 = V1 - B1` is how much one more move lowers a1, `e2 = B2 - V2` how much it raises a2. -/

theorem rank_split (r1 r2 V1 V2 B1 B2 : Int) :
    ((r1 + V1) - (r2 + V2)) + ((r2 + B2) - (r1 + B1)) = (V1 - B1) + (B2 - V2) := by omega

/-- If the 1-ply move is not overvalued (e1 ≤ 0), the whole distance sits in the undervalued 2-ply move. -/
theorem rank_split_e2 (r1 r2 V1 V2 B1 B2 : Int) (h1 : V1 - B1 ≤ 0) :
    ((r1 + V1) - (r2 + V2)) + ((r2 + B2) - (r1 + B1)) ≤ B2 - V2 := by omega

/-- Once the value of a2 equals its one-move target B2 (what TD does on a visited afterstate), the 1-ply margin of a2
over a1 is `adv - e1`. So the 1-ply player takes a2 by itself exactly when `adv > e1`. -/
theorem act_margin (r1 r2 V1 B1 B2 : Int) :
    (r2 + B2) - (r1 + V1) = ((r2 + B2) - (r1 + B1)) - (V1 - B1) := by omega

theorem act_flip (r1 r2 V1 B1 B2 : Int) (h : (r2 + B2) - (r1 + B1) > V1 - B1) :
    r2 + B2 > r1 + V1 := by omega

/-- A played 2-ply move with `adv > T` and `e1 ≤ T` becomes the 1-ply move once its value is learned. -/
theorem act_flip_threshold (r1 r2 V1 B1 B2 T : Int) (ha : (r2 + B2) - (r1 + B1) > T) (he : V1 - B1 ≤ T) :
    r2 + B2 > r1 + V1 := by omega

/-! ## Lemma 92: a greedy learner corrects an overvalued move and never an undervalued one

At a board the player takes a1 because r1 + V1 > r2 + V2. TD visits a1 only, and moves V1 toward its one-move
target B1. The value V2 of the move that is not played does not move. -/

/-- The mistake survives the full correction of a1 exactly when gap > e1: the 1-ply score of a2 is below the
corrected score of a1. -/
theorem greedy_stable (r1 r2 V1 V2 B1 : Int) (h : (r1 + V1) - (r2 + V2) > V1 - B1) : r1 + B1 > r2 + V2 := by omega

/-- With gap < e1 the correction of a1 alone makes the player switch to a2. -/
theorem greedy_selfcorrect (r1 r2 V1 V2 B1 : Int) (h : (r1 + V1) - (r2 + V2) < V1 - B1) : r2 + V2 > r1 + B1 := by omega

/-- Any sequence of values of a1 that stays at or above its target keeps a1 the chosen move, for ever. -/
theorem greedy_trap (q1 s2 : Int) (v : Nat → Int) (hq : q1 > s2) (h : ∀ n, q1 ≤ v n) : ∀ n, v n > s2 := by
  intro n; have := h n; omega

/-- The margin that is left after the correction is gap - e1. -/
theorem greedy_margin (r1 r2 V1 V2 B1 : Int) :
    (r1 + B1) - (r2 + V2) = ((r1 + V1) - (r2 + V2)) - (V1 - B1) := by omega
