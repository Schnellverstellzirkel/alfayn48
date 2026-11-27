/-! Waste. h = (sum of tiles)/2, pc = popcount, t1 = number of trailing ones.
A spawn of 2 adds 1 to h and one tile to the board. `pc_succ_carry`: the popcount then changes by 1 - t1 h,
so the waste (tiles - pc h) rises by exactly t1 h. A spawn of 4 adds 2 to h: `pc_add_two_carry`. -/

def pc : Nat → Nat
  | 0 => 0
  | n+1 => (n+1) % 2 + pc ((n+1) / 2)
decreasing_by omega

def t1 : Nat → Nat
  | 0 => 0
  | n+1 => if (n+1) % 2 = 1 then 1 + t1 ((n+1) / 2) else 0
decreasing_by omega

theorem pc_eq (n : Nat) : pc n = n % 2 + pc (n / 2) := by
  cases n with
  | zero => simp [pc]
  | succ k => rw [pc]

theorem t1_eq (n : Nat) : t1 n = if n % 2 = 1 then 1 + t1 (n / 2) else 0 := by
  cases n with
  | zero => simp [t1]
  | succ k => rw [t1]

/-- one more tile, popcount up by 1 - (trailing ones): the waste rises by the trailing ones -/
theorem pc_succ_carry : ∀ n : Nat, pc (n + 1) + t1 n = pc n + 1
  | n => by
    rw [pc_eq (n + 1), pc_eq n, t1_eq n]
    by_cases h : n % 2 = 1
    · have h1 : (n + 1) % 2 = 0 := by omega
      have h2 : (n + 1) / 2 = n / 2 + 1 := by omega
      have ih := pc_succ_carry (n / 2)
      simp only [h, h1, h2, ite_true]
      omega
    · have h0 : n % 2 = 0 := by omega
      have h1 : (n + 1) % 2 = 1 := by omega
      have h2 : (n + 1) / 2 = n / 2 := by omega
      simp only [h1, h2, h0]
      simp
      omega
decreasing_by omega

/-- a spawn of 4: h rises by 2, the waste rises by the trailing ones of h / 2 -/
theorem pc_add_two_carry (n : Nat) : pc (n + 2) + t1 (n / 2) = pc n + 1 := by
  rw [pc_eq (n + 2), pc_eq n]
  have h1 : (n + 2) % 2 = n % 2 := by omega
  have h2 : (n + 2) / 2 = n / 2 + 1 := by omega
  have := pc_succ_carry (n / 2)
  rw [h1, h2]; omega

#print axioms pc_succ_carry
#print axioms pc_add_two_carry
