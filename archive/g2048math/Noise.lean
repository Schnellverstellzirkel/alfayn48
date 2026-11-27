/-! Tools: noise of fixed-rate TD (LMS), temporal coherence rates, snapshot averaging. Lean core only. -/

/-- Sum of a list of integers. -/
def isum : List Int → Int
  | [] => 0
  | x :: xs => x + isum xs

/-- Sum of absolute values. -/
def asum : List Int → Int
  | [] => 0
  | x :: xs => x.natAbs + asum xs

theorem asum_nonneg : ∀ l : List Int, 0 ≤ asum l
  | [] => by simp [asum]
  | x :: xs => by have := asum_nonneg xs; simp [asum]; omega

/-- Temporal coherence: |E| ≤ A, so the rate |E| / A is at most 1. -/
theorem tc_rate_le_one : ∀ l : List Int, ((isum l).natAbs : Int) ≤ asum l
  | [] => by simp [isum, asum]
  | x :: xs => by have := tc_rate_le_one xs; simp [isum, asum]; omega

theorem isum_nonneg : ∀ l : List Int, (∀ x ∈ l, 0 ≤ x) → 0 ≤ isum l
  | [], _ => by simp [isum]
  | x :: xs, h => by
    have hx : 0 ≤ x := h x (by simp)
    have ih := isum_nonneg xs (fun y hy => h y (by simp [hy]))
    simp [isum]; omega

/-- If every error is nonnegative, |E| = A: the rate stays at 1. -/
theorem tc_rate_one_of_nonneg : ∀ l : List Int, (∀ x ∈ l, 0 ≤ x) → ((isum l).natAbs : Int) = asum l
  | [], _ => by simp [isum, asum]
  | x :: xs, h => by
    have hx : 0 ≤ x := h x (by simp)
    have hs := isum_nonneg xs (fun y hy => h y (by simp [hy]))
    have ih := tc_rate_one_of_nonneg xs (fun y hy => h y (by simp [hy]))
    simp [isum, asum]; omega

/-- One error of each sign makes the rate strictly less than 1. -/
theorem tc_rate_lt_one_mixed (a b : Int) (ha : 0 < a) (hb : b < 0) :
    ((isum [a, b]).natAbs : Int) < asum [a, b] := by
  simp [isum, asum]; omega

/-- LMS at rate a = p/q with target noise variance s: the variance recursion v' = (1-a)^2 v + a^2 s
has the fixed point v = a s / (2 - a) = p s / (2q - p). Denominators cleared. -/
theorem lms_fixed_point (p q s : Int) :
    (q - p) * (q - p) * (p * s) + p * p * s * (2 * q - p) = p * s * (q * q) := by
  grind

/-- A network that is a sum of weights is linear: the value of the summed weights is the sum of the values.
So the value of an average of k snapshots is the average of their k values. -/
def val (w : Nat → Int) : List Nat → Int
  | [] => 0
  | i :: is => w i + val w is

theorem val_add (w1 w2 : Nat → Int) : ∀ idx : List Nat, val (fun i => w1 i + w2 i) idx = val w1 idx + val w2 idx
  | [] => by simp [val]
  | i :: is => by have := val_add w1 w2 is; simp [val]; omega

#print axioms tc_rate_le_one
#print axioms tc_rate_one_of_nonneg
#print axioms tc_rate_lt_one_mixed
#print axioms lms_fixed_point
#print axioms val_add
