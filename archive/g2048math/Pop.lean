/-! Pop.lean: a board with tile sum S holds at least popcount(S) tiles. Core Lean only.
    Consequence: the last rungs of the road to the 32768 force a nearly full board, whatever the player does. -/

/-- number of ones in the binary writing of n -/
def pc (n : Nat) : Nat := if h : n = 0 then 0 else n % 2 + pc (n / 2)
decreasing_by omega

theorem pc_zero : pc 0 = 0 := by unfold pc; simp
theorem pc_pos (n : Nat) (h : n ≠ 0) : pc n = n % 2 + pc (n / 2) := by rw [pc]; simp [h]
theorem pc_eq (n : Nat) : pc n = n % 2 + pc (n / 2) := by
  cases Nat.decEq n 0 with
  | isTrue h => subst h; simp [pc_zero]
  | isFalse h => exact pc_pos n h

/-- adding 1 raises the number of ones by at most 1 -/
theorem pc_succ (n : Nat) : pc (n + 1) ≤ pc n + 1 := by
  induction n using Nat.strongRecOn with
  | _ n ih =>
    rw [pc_eq (n + 1), pc_eq n]
    cases Nat.mod_two_eq_zero_or_one n with
    | inl h0 =>
        have e1 : (n + 1) % 2 = 1 := by omega
        have e2 : (n + 1) / 2 = n / 2 := by omega
        rw [e1, e2, h0]; omega
    | inr h1 =>
        have e1 : (n + 1) % 2 = 0 := by omega
        have e2 : (n + 1) / 2 = n / 2 + 1 := by omega
        have := ih (n / 2) (by omega)
        rw [e1, e2, h1]; omega

/-- adding one tile raises the number of ones by at most 1 -/
theorem pc_add_pow (k : Nat) : ∀ n, pc (n + 2 ^ k) ≤ pc n + 1 := by
  induction k with
  | zero => intro n; simpa using pc_succ n
  | succ k ih =>
      intro n
      rw [pc_eq (n + 2 ^ (k + 1)), pc_eq n]
      have e1 : (n + 2 ^ (k + 1)) % 2 = n % 2 := by rw [Nat.pow_succ]; omega
      have e2 : (n + 2 ^ (k + 1)) / 2 = n / 2 + 2 ^ k := by rw [Nat.pow_succ]; omega
      have := ih (n / 2)
      rw [e1, e2]; omega

/-- tile sum of a board given by the exponents of its tiles -/
def tsum : List Nat → Nat
  | [] => 0
  | e :: l => tsum l + 2 ^ e

/-- A board holds at least as many tiles as its tile sum has ones in binary. -/
theorem tiles_ge_pc : ∀ l : List Nat, pc (tsum l) ≤ l.length
  | [] => by simp [tsum, pc_zero]
  | e :: l => by
      have h1 := pc_add_pow e (tsum l)
      have h2 := tiles_ge_pc l
      simp only [tsum, List.length_cons]; omega

/-- On a board of 16 cells the number of empty cells is at most 16 minus the number of ones of the tile sum. -/
theorem empty_le (l : List Nat) (hl : l.length ≤ 16) : 16 - l.length ≤ 16 - pc (tsum l) := by
  have := tiles_ge_pc l; omega

/-- the same count with a fuel argument, which the kernel can compute -/
def pcf : Nat → Nat → Nat
  | 0, _ => 0
  | f + 1, n => n % 2 + pcf f (n / 2)

theorem pcf_eq : ∀ f n, n < 2 ^ f → pcf f n = pc n
  | 0, n, h => by
      have : n = 0 := by simpa using h
      subst this; simp [pcf, pc_zero]
  | f + 1, n, h => by
      have h2 : n / 2 < 2 ^ f := by rw [Nat.pow_succ] at h; omega
      rw [pc_eq n]; simp only [pcf]; rw [pcf_eq f (n / 2) h2]

/-- The numbers: tile sums 32766 and 32764 force 14 and 13 tiles, 32512 forces 7, 30720 forces 4. -/
theorem pc_values : pc 32766 = 14 ∧ pc 32764 = 13 ∧ pc 32760 = 12 ∧ pc 32512 = 7 ∧ pc 32256 = 6 ∧ pc 31744 = 5 ∧ pc 30720 = 4 := by
  rw [← pcf_eq 15 32766 (by decide), ← pcf_eq 15 32764 (by decide), ← pcf_eq 15 32760 (by decide), ← pcf_eq 15 32512 (by decide),
    ← pcf_eq 15 32256 (by decide), ← pcf_eq 15 31744 (by decide), ← pcf_eq 15 30720 (by decide)]
  decide

/-- The tile sum grows by 2 or 4 at each move, so a game cannot jump over both 32764 and 32766:
    every sum s below 32764 with s + 4 or s + 2 as the next sum lands on one of them before 32768. -/
theorem no_jump (s : Nat) (h1 : s < 32764) (d : Nat) (hd : d = 2 ∨ d = 4) (h2 : 32764 ≤ s + d) (he : s % 2 = 0) :
    s + d = 32764 ∨ s + d = 32766 := by
  omega

/-- So every game that makes the 32768 from a 16384 passes a board with at least 13 tiles, at most 3 empty cells. -/
theorem bottleneck (l : List Nat) (h : tsum l = 32764 ∨ tsum l = 32766) : 13 ≤ l.length := by
  have := tiles_ge_pc l
  have hv := pc_values
  cases h with
  | inl h => rw [h] at this; omega
  | inr h => rw [h] at this; omega

/-- shifting: the ones of 2^j m + r (r below 2^j) are the ones of m plus the ones of r -/
theorem pc_shift : ∀ (j m r : Nat), r < 2 ^ j → pc (2 ^ j * m + r) = pc m + pc r
  | 0, m, r, h => by
      have : r = 0 := by simpa using h
      subst this; simp [pc_zero]
  | j + 1, m, r, h => by
      have h2 : r / 2 < 2 ^ j := by rw [Nat.pow_succ] at h; omega
      have e1 : (2 ^ (j + 1) * m + r) % 2 = r % 2 := by rw [Nat.pow_succ, Nat.mul_assoc, Nat.mul_comm 2 m, ← Nat.mul_assoc]; omega
      have e2 : (2 ^ (j + 1) * m + r) / 2 = 2 ^ j * m + r / 2 := by rw [Nat.pow_succ, Nat.mul_assoc, Nat.mul_comm 2 m, ← Nat.mul_assoc]; omega
      rw [pc_eq (2 ^ (j + 1) * m + r), e1, e2, pc_shift j m (r / 2) h2, pc_eq r]; omega

/-- k ones in a row -/
theorem pc_ones : ∀ k : Nat, pc (2 ^ k - 1) = k
  | 0 => by simp [pc_zero]
  | k + 1 => by
      have hp : 0 < 2 ^ k := Nat.two_pow_pos k
      have e1 : (2 ^ (k + 1) - 1) % 2 = 1 := by rw [Nat.pow_succ]; omega
      have e2 : (2 ^ (k + 1) - 1) / 2 = 2 ^ k - 1 := by rw [Nat.pow_succ]; omega
      rw [pc_eq (2 ^ (k + 1) - 1), e1, e2, pc_ones k]; omega

/-- The rung law. When the k largest tiles of the chain are in place (tile sum 2^j (2^k - 1) + r with r below 2^j),
    the board holds at least k + (ones of r) tiles. -/
theorem rung_tiles (j k r : Nat) (h : r < 2 ^ j) (l : List Nat) (hs : tsum l = 2 ^ j * (2 ^ k - 1) + r) :
    k + pc r ≤ l.length := by
  have := tiles_ge_pc l
  rw [hs, pc_shift j (2 ^ k - 1) r h, pc_ones k] at this; exact this

/-- The last rungs in numbers (j + k = 15): from tile sum 32256 on at least 6 tiles, from 32512 on 7, from 32640 on 8,
    from 32704 on 9, from 32736 on 10, from 32752 on 11, from 32760 on 12, each plus the ones of the rest. -/
theorem rung_32512 (r : Nat) (h : r < 256) (l : List Nat) (hs : tsum l = 32512 + r) : 7 + pc r ≤ l.length :=
  rung_tiles 8 7 r h l (by rw [hs])
theorem rung_32256 (r : Nat) (h : r < 512) (l : List Nat) (hs : tsum l = 32256 + r) : 6 + pc r ≤ l.length :=
  rung_tiles 9 6 r h l (by rw [hs])
theorem rung_32736 (r : Nat) (h : r < 32) (l : List Nat) (hs : tsum l = 32736 + r) : 10 + pc r ≤ l.length :=
  rung_tiles 5 10 r h l (by rw [hs])

/-! The carry (2026-11-15). Just before a boundary the tile sum of the working tiles is 2^(k+1) - 2 and needs k
    tiles. At the boundary it is 2^(k+1) and needs one. So an area that builds the tile 2^(k+1) from new 2s must
    hold k tiles at once, and if the merges do not run at the boundary every one of them is surplus. -/

theorem pc_pow : ∀ k : Nat, pc (2 ^ k) = 1
  | 0 => by rw [pc_eq]; simp [pc_zero]
  | k + 1 => by
      have hp : 0 < 2 ^ k := Nat.two_pow_pos k
      have e1 : (2 ^ (k + 1)) % 2 = 0 := by rw [Nat.pow_succ]; omega
      have e2 : (2 ^ (k + 1)) / 2 = 2 ^ k := by rw [Nat.pow_succ]; omega
      rw [pc_eq (2 ^ (k + 1)), e1, e2, pc_pow k]

theorem pc_before (k : Nat) : pc (2 ^ (k + 1) - 2) = k := by
  have hp : 0 < 2 ^ k := Nat.two_pow_pos k
  have e : 2 ^ (k + 1) - 2 = 2 ^ 1 * (2 ^ k - 1) + 0 := by rw [Nat.pow_succ]; omega
  rw [e, pc_shift 1 (2 ^ k - 1) 0 (by decide), pc_ones k, pc_zero, Nat.add_zero]

/-- An area whose tiles sum to 2^(k+1) - 2 holds at least k tiles. -/
theorem need_cells (k : Nat) (l : List Nat) (hs : tsum l = 2 ^ (k + 1) - 2) : k ≤ l.length := by
  have := tiles_ge_pc l
  rw [hs, pc_before k] at this; exact this

/-- At the boundary one tile is enough: the k tiles needed just before are all surplus if no merge runs. -/
theorem collapse (k : Nat) : pc (2 ^ (k + 1)) = 1 ∧ pc (2 ^ (k + 1) - 2) = k := ⟨pc_pow (k + 1), pc_before k⟩
