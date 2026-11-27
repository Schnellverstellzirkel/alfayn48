/-! Popcount.lean: the last squeeze is a law of the game (MATH.md Lemma 124). Core Lean only.
A board with tile sum S holds at least pc S tiles, where pc is the number of ones of S in base 2.
Every game passes through tile sum 32764 or 32766, so through a board with 13 or 14 tiles at least. -/

def pc (n : Nat) : Nat := if h : n = 0 then 0 else n % 2 + pc (n / 2)
decreasing_by omega

theorem pc_eq (n : Nat) : pc n = n % 2 + pc (n / 2) := by
  rcases Nat.eq_zero_or_pos n with h | h
  · subst h; rw [pc]; simp
  · rw [pc]; simp; omega

theorem pc_zero : pc 0 = 0 := by rw [pc]; simp

theorem pc_one : pc 1 = 1 := by rw [pc_eq]; simp [pc_zero]

theorem pc_double (n : Nat) : pc (2 * n) = pc n := by
  rw [pc_eq (2 * n)]
  have h1 : 2 * n % 2 = 0 := by omega
  have h2 : 2 * n / 2 = n := by omega
  rw [h1, h2]; omega

theorem pc_double_succ (n : Nat) : pc (2 * n + 1) = pc n + 1 := by
  rw [pc_eq (2 * n + 1)]
  have h1 : (2 * n + 1) % 2 = 1 := by omega
  have h2 : (2 * n + 1) / 2 = n := by omega
  rw [h1, h2]; omega

/-- one tile is one bit -/
theorem pc_two_pow (e : Nat) : pc (2 ^ e) = 1 := by
  induction e with
  | zero => simpa using pc_one
  | succ k ih => rw [Nat.pow_succ, Nat.mul_comm, pc_double]; exact ih

/-- the full chain below 2^k has k bits -/
theorem pc_ones (k : Nat) : pc (2 ^ k - 1) = k := by
  induction k with
  | zero => simpa using pc_zero
  | succ k ih =>
    have hp : 0 < 2 ^ k := Nat.pow_pos (by omega)
    have h : 2 ^ (k + 1) - 1 = 2 * (2 ^ k - 1) + 1 := by rw [Nat.pow_succ]; omega
    rw [h, pc_double_succ, ih]

/-- the number of ones is subadditive: a carry never adds a one -/
theorem pc_add_le : ∀ (n a b : Nat), a + b = n → pc (a + b) ≤ pc a + pc b := by
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro a b hab
    rcases Nat.eq_zero_or_pos (a + b) with h0 | hpos
    · have ha : a = 0 := by omega
      have hb : b = 0 := by omega
      subst ha; subst hb; simp [pc_zero]
    · rw [pc_eq (a + b), pc_eq a, pc_eq b]
      rcases Nat.mod_two_eq_zero_or_one a with hx | hx <;> rcases Nat.mod_two_eq_zero_or_one b with hy | hy
      · have h1 : (a + b) % 2 = 0 := by omega
        have h2 : (a + b) / 2 = a / 2 + b / 2 := by omega
        have i := ih (a / 2 + b / 2) (by omega) (a / 2) (b / 2) rfl
        rw [h1, h2, hx, hy]; omega
      · have h1 : (a + b) % 2 = 1 := by omega
        have h2 : (a + b) / 2 = a / 2 + b / 2 := by omega
        have i := ih (a / 2 + b / 2) (by omega) (a / 2) (b / 2) rfl
        rw [h1, h2, hx, hy]; omega
      · have h1 : (a + b) % 2 = 1 := by omega
        have h2 : (a + b) / 2 = a / 2 + b / 2 := by omega
        have i := ih (a / 2 + b / 2) (by omega) (a / 2) (b / 2) rfl
        rw [h1, h2, hx, hy]; omega
      · have h1 : (a + b) % 2 = 0 := by omega
        have h2 : (a + b) / 2 = (a / 2 + b / 2) + 1 := by omega
        have i1 := ih (a / 2 + b / 2 + 1) (by omega) (a / 2 + b / 2) 1 rfl
        have i2 := ih (a / 2 + b / 2) (by omega) (a / 2) (b / 2) rfl
        rw [pc_one] at i1
        rw [h1, h2, hx, hy]; omega

/-- tile sum of a board given by the exponents of its tiles -/
def tsum : List Nat → Nat
  | [] => 0
  | e :: l => 2 ^ e + tsum l

/-- a board holds at least as many tiles as its tile sum has ones -/
theorem tiles_ge_pc (l : List Nat) : pc (tsum l) ≤ l.length := by
  induction l with
  | nil => simp [tsum, pc_zero]
  | cons e l ih =>
    have h := pc_add_le (2 ^ e + tsum l) (2 ^ e) (tsum l) rfl
    rw [pc_two_pow] at h
    simp [tsum]; omega

/-- at tile sum 32766 a board holds 14 tiles at least, at 32764 it holds 13 at least -/
theorem squeeze_32766 : pc 32766 = 14 := by
  have h : 32766 = 2 * (2 ^ 14 - 1) := by decide
  rw [h, pc_double, pc_ones]

theorem squeeze_32764 : pc 32764 = 13 := by
  have h : 32764 = 2 * (2 * (2 ^ 13 - 1)) := by decide
  rw [h, pc_double, pc_double, pc_ones]

theorem tiles_at_32766 (l : List Nat) (h : tsum l = 32766) : 14 ≤ l.length := by
  have := tiles_ge_pc l; rw [h, squeeze_32766] at this; exact this

theorem tiles_at_32764 (l : List Nat) (h : tsum l = 32764) : 13 ≤ l.length := by
  have := tiles_ge_pc l; rw [h, squeeze_32764] at this; exact this

/-- the tile sum is even and grows by 2 or 4 per move, so it cannot jump over both 32764 and 32766 -/
theorem pass_squeeze (s s' : Nat) (he : s % 2 = 0) (hs : s < 32764) (step : s' = s + 2 ∨ s' = s + 4) (h : 32764 ≤ s') :
    s' = 32764 ∨ s' = 32766 := by omega

/-- the same law at every power of two: just below 2^(k+1) the board holds k tiles at least -/
theorem squeeze_general (k : Nat) (l : List Nat) (h : tsum l = 2 * (2 ^ k - 1)) : k ≤ l.length := by
  have := tiles_ge_pc l; rw [h, pc_double, pc_ones] at this; exact this

/-! Names used by Ceiling.lean, Minimal.lean and Window.lean (they were written against an earlier Popcount.lean;
restored on 2026-11-21 by the Lean agent so that the three files build again). -/

/-- a last bit x and the bits above it -/
theorem pc_two_mul_add (a x : Nat) (hx : x < 2) : pc (2 * a + x) = x + pc a := by
  rcases (by omega : x = 0 ∨ x = 1) with rfl | rfl
  · simpa using pc_double a
  · rw [pc_double_succ]; omega

theorem pc_pow (e : Nat) : pc (2 ^ e) = 1 := pc_two_pow e

theorem split2 (x : Nat) : x = 2 * (x / 2) + x % 2 ∧ x % 2 < 2 := ⟨by omega, by omega⟩

theorem tsum_map : ∀ l : List Nat, tsum l = (l.map (2 ^ ·)).sum
  | [] => rfl
  | e :: l => by simp [tsum, tsum_map l]

/-- `tiles_ge_pc` with the tile sum written as a sum of powers -/
theorem tiles_ge_pc' (l : List Nat) : pc (l.map (2 ^ ·)).sum ≤ l.length := by
  rw [← tsum_map]; exact tiles_ge_pc l
