theorem t1 (a b a' b' e : Int) (ha : a - a' ≤ e ∧ a' - a ≤ e) (hb : b - b' ≤ e ∧ b' - b ≤ e) :
    max a b - max a' b' ≤ e ∧ max a' b' - max a b ≤ e := by grind
theorem t2 (m v2 : Int) (h1 : 0 < m) (h2 : m < 1000) : v2 * (1000 - m) - m * (m - v2) = 1000 * v2 - m * m := by grind
theorem t3 (xs : List Int) (h : ∀ x ∈ xs, 0 ≤ x) : 0 ≤ xs.sum := by
  induction xs with
  | nil => simp
  | cons x t ih => simp at h ⊢; grind
#print axioms t1
#print axioms t2
#print axioms t3
