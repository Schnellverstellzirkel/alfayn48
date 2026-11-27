/-!
Lemma 94 (a leaf value below 0 can be read as 0) and Lemma 95 (the two-state example of a bootstrapped update
that is made on one state only). Core Lean only.
-/

/-- Lemma 94. The true value t of an afterstate is at least 0. A network value v below 0 is further from t than 0 is. -/
theorem clamp_closer (v t : Int) (hv : v < 0) : t - 0 < t - v := by omega

/-- Lemma 94. The clamp never moves a value away from a target that is at least 0: it stays on the same side. -/
theorem clamp_between (v t : Int) (ht : 0 ≤ t) (hv : v < 0) : v < max v 0 ∧ max v 0 ≤ t := by
  have : max v 0 = 0 := by omega
  omega

/-- Lemma 94. A value that is already at least 0 is not changed. -/
theorem clamp_id (v : Int) (hv : 0 ≤ v) : max v 0 = v := by omega

/-- Lemma 94. A max over moves and a mean over spawns keep the order, so a search with clamped leaves
    returns at least the search value with raw leaves (two leaves shown, the general case is the same step). -/
theorem clamp_mono (a b : Int) : max a b ≤ max (max a 0) (max b 0) := by omega

/-- Lemma 95. One weight w. State A has feature 1 (value w), state B has feature 2 (value 2w), A goes to B with
    reward 0. The TD error at A is 2w - w. A step on A alone moves w by rate x error x feature = (k/n) w,
    written here with the rate k/n cleared: n w' = n w + k (2w - w). The weight grows at every step. -/
theorem triad_step (w w' k n : Int) (hw : 0 < w) (hk : 0 < k)
    (h : n * w' = n * w + k * (2 * w - w)) : n * w' > n * w := by
  have h1 : 2 * w - w = w := by omega
  rw [h1] at h
  have : 0 < k * w := Int.mul_pos hk hw
  omega

/-- Lemma 95 at rate 1: the step on A alone doubles the weight. -/
def stepA (w : Int) : Int := w + (2 * w - w)

theorem stepA_double (w : Int) : stepA w = 2 * w := by unfold stepA; omega

/-- n steps on A alone. -/
def iterA : Nat → Int → Int
  | 0, w => w
  | n + 1, w => iterA n (stepA w)

/-- After n steps on A alone the weight is 2^n times its start: the growth is exponential. -/
theorem stepA_iter : ∀ (n : Nat) (w : Int), iterA n w = 2 ^ n * w := by
  intro n
  induction n with
  | zero => intro w; simp [iterA]
  | succ n ih => intro w; rw [iterA, ih, stepA_double, Int.pow_succ, Int.mul_assoc]

/-- Lemma 95. When B is updated as well (B ends the game, target 0, feature 2), the two errors times their
    features sum to -3w: the pair of steps pulls the weight back toward 0. This is the on-path case. -/
theorem onpath_pair (w : Int) : (2 * w - w) * 1 + (0 - 2 * w) * 2 = -3 * w := by omega

/-- Lemma 95. With rate k/n below 1/3 the pair of steps shrinks a positive weight and keeps it positive. -/
theorem onpath_contract (w w' k n : Int) (hw : 0 < w) (hk : 0 < k) (hkn : 3 * k < n)
    (h : n * w' = n * w + k * ((2 * w - w) * 1 + (0 - 2 * w) * 2)) : n * w' < n * w ∧ 0 < n * w' := by
  have h1 : (2 * w - w) * 1 + (0 - 2 * w) * 2 = -3 * w := by omega
  rw [h1] at h
  have h2 : k * (-3 * w) = -(3 * k * w) := by
    rw [Int.mul_comm (-3) w, ← Int.mul_assoc, Int.mul_comm (k * w) (-3), Int.neg_mul, Int.mul_assoc]
  rw [h2] at h
  have h3 : 0 < 3 * k * w := Int.mul_pos (by omega) hw
  have h4 : 3 * k * w < n * w := Int.mul_lt_mul_of_pos_right hkn hw
  omega
