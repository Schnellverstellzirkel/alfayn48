import Popcount
/-! Empty cells in the window below a power of two.
Complement identity: for x < 2^m, pc (2^m - 1 - x) + pc x = m. With h = 2^m - 1 - x this says that a half-sum
r = x + 1 ages before the exact point 2^m - 1 has popcount m - pc x, so (lemma 1) the board holds at least
m - pc x tiles. In the last 2^j ages before 2^m - 1 that is at least m - j tiles. -/

theorem pc_compl : ∀ m x : Nat, x < 2 ^ m → pc (2 ^ m - 1 - x) + pc x = m
  | 0, x, h => by
    have : x = 0 := by simp at h; omega
    subst this; simp [pc_zero]
  | m + 1, x, h => by
    have hs := split2 x
    have ha : x / 2 < 2 ^ m := by rw [Nat.pow_succ] at h; omega
    have ih := pc_compl m (x / 2) ha
    have hp : 1 ≤ 2 ^ m := Nat.one_le_two_pow
    have e1 : 2 ^ (m + 1) - 1 - x = 2 * (2 ^ m - 1 - x / 2) + (1 - x % 2) := by rw [Nat.pow_succ]; omega
    rw [e1, pc_two_mul_add _ _ (by omega)]
    conv => lhs; rhs; rw [hs.1]
    rw [pc_two_mul_add _ _ hs.2]
    omega

/-- in the last 2^j ages before 2^m - 1 the half-sum has popcount at least m - j -/
theorem window_pc (m j x : Nat) (hx : x < 2 ^ j) (hj : j ≤ m) : m - j ≤ pc (2 ^ m - 1 - x) := by
  have hxm : x < 2 ^ m := Nat.lt_of_lt_of_le hx (Nat.pow_le_pow_right (by omega) hj)
  have h1 := pc_compl m x hxm
  have h2 : pc x ≤ j := by
    have := pc_compl j x hx
    omega
  omega

#print axioms window_pc
#eval (List.range 8).map fun x => pc (2 ^ 14 - 1 - x)
