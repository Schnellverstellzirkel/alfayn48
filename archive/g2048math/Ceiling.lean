import Popcount
/-! The tile-sum walk on a board with c cells.
h = (sum of tiles)/2. A move keeps h. A spawn adds 1 (a 2) or 2 (a 4), and needs an empty cell.
By `tiles_ge_pc` the board holds at least `pc h` tiles, so a spawn is possible only if `pc h ≤ c - 1`.
`Reach c h` holds for every half-sum h that some real game on c cells can produce. -/

theorem pc_pow_sub_one (c : Nat) : pc (2 ^ c - 1) = c := by
  induction c with
  | zero => simp [pc]
  | succ c ih =>
    have hp : 2 ^ (c + 1) - 1 = 2 * (2 ^ c - 1) + 1 := by
      have := Nat.one_le_two_pow (n := c); rw [Nat.pow_succ]; omega
    rw [hp, pc_two_mul_add _ 1 (by omega), ih]; omega

theorem pc_pow_sub_two (c : Nat) (hc : 1 ≤ c) : pc (2 ^ c - 2) = c - 1 := by
  obtain ⟨c, rfl⟩ : ∃ k, c = k + 1 := ⟨c - 1, by omega⟩
  have hp : 2 ^ (c + 1) - 2 = 2 * (2 ^ c - 1) + 0 := by
    have := Nat.one_le_two_pow (n := c); rw [Nat.pow_succ]; omega
  rw [hp, pc_two_mul_add _ 0 (by omega), pc_pow_sub_one]; omega

theorem pc_pow_sub_three (c : Nat) (hc : 2 ≤ c) : pc (2 ^ c - 3) = c - 1 := by
  obtain ⟨c, rfl⟩ : ∃ k, c = k + 1 := ⟨c - 1, by omega⟩
  have h2 : 2 ≤ 2 ^ c := by
    have : 2 ^ 1 ≤ 2 ^ c := Nat.pow_le_pow_right (by omega) (by omega); simpa using this
  have hp : 2 ^ (c + 1) - 3 = 2 * (2 ^ c - 2) + 1 := by rw [Nat.pow_succ]; omega
  rw [hp, pc_two_mul_add _ 1 (by omega), pc_pow_sub_two c (by omega)]; omega

inductive Reach (c : Nat) : Nat → Prop
  | start (h : Nat) : 2 ≤ h → h ≤ 4 → Reach c h
  | step (h d : Nat) : Reach c h → pc h + 1 ≤ c → 1 ≤ d → d ≤ 2 → Reach c (h + d)

/-- No tile above 2^(c+1) on c cells: h never exceeds 2^(c+1) - 2, so the tile sum stays below 2^(c+2). -/
theorem reach_le (c h : Nat) (hc : 2 ≤ c) (r : Reach c h) : h ≤ 2 ^ (c + 1) - 2 := by
  have h8 : 8 ≤ 2 ^ (c + 1) := by
    have : 2 ^ 3 ≤ 2 ^ (c + 1) := Nat.pow_le_pow_right (by omega) (by omega); simpa using this
  induction r with
  | start h h1 h2 => omega
  | step h d _ hpc hd1 hd2 ih =>
    have a2 := pc_pow_sub_two (c + 1) (by omega)
    have a3 := pc_pow_sub_three (c + 1) (by omega)
    by_cases e2 : h = 2 ^ (c + 1) - 2
    · subst e2; omega
    by_cases e3 : h = 2 ^ (c + 1) - 3
    · subst e3; omega
    omega

/-- Paths that never take the step 2^c - 2 → 2^c (a 4 spawn at that exact half-sum). -/
inductive ReachAvoid (c : Nat) : Nat → Prop
  | start (h : Nat) : 2 ≤ h → h ≤ 4 → ReachAvoid c h
  | step (h d : Nat) : ReachAvoid c h → pc h + 1 ≤ c → 1 ≤ d → d ≤ 2 →
      ¬ (h = 2 ^ c - 2 ∧ d = 2) → ReachAvoid c (h + d)

/-- Without that one 4 spawn, h stays below 2^c, so no tile 2^(c+1) can ever appear.
For c = 16: every game that makes a 131072 got a 4 exactly when the tiles summed to 2^17 - 4. -/
theorem avoid_lt (c h : Nat) (hc : 3 ≤ c) (r : ReachAvoid c h) : h ≤ 2 ^ c - 1 := by
  have h8 : 8 ≤ 2 ^ c := by
    have : 2 ^ 3 ≤ 2 ^ c := Nat.pow_le_pow_right (by omega) hc; simpa using this
  induction r with
  | start h h1 h2 => omega
  | step h d _ hpc hd1 hd2 hno ih =>
    have a1 := pc_pow_sub_one c
    by_cases e1 : h = 2 ^ c - 1
    · subst e1; omega
    by_cases e2 : h = 2 ^ c - 2
    · subst e2; omega
    omega

/-- The 4x4 instance. -/
theorem board16 : (∀ h, Reach 16 h → h ≤ 2 ^ 17 - 2) ∧ (∀ h, ReachAvoid 16 h → h ≤ 2 ^ 16 - 1) :=
  ⟨fun h r => reach_le 16 h (by omega) r, fun h r => avoid_lt 16 h (by omega) r⟩

#print axioms board16
