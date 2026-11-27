/-! Horizon.lean: the win horizon. How many moves away is the next doubling of the largest tile?
    Core Lean only. A board is seen through its counts: c e = number of tiles 2^e.
    A move merges p e pairs of tiles 2^e for every e (a tile merges at most once per move, so the p e pairs are
    2 p e different tiles that were on the board before the move). Then one tile 2 or 4 is added. -/

/-- one move and one spawn, on the counts -/
def Step (c c' : Nat → Nat) : Prop :=
  ∃ (p : Nat → Nat) (s : Nat), (∀ e, 2 * p e ≤ c e) ∧ (s = 1 ∨ s = 2) ∧
    ∀ e, c' (e + 1) = c (e + 1) - 2 * p (e + 1) + p e + (if e + 1 = s then 1 else 0)

/-- no two equal tiles above 2^k -/
def NoPair (k : Nat) (c : Nat → Nat) : Prop := ∀ e, k < e → c e ≤ 1

theorem nopair_mono (k k' : Nat) (c : Nat → Nat) (h : k ≤ k') (hp : NoPair k c) : NoPair k' c :=
  fun e he => hp e (Nat.lt_of_le_of_lt h he)

/-- One move raises the largest value that holds a pair by at most one step. -/
theorem step_nopair (k : Nat) (hk : 2 ≤ k) (c c' : Nat → Nat) (h : Step c c') (hp : NoPair k c) :
    NoPair (k + 1) c' := by
  intro e he
  obtain ⟨p, s, hpc, hs, hc⟩ := h
  obtain ⟨e', rfl⟩ : ∃ e', e = e' + 1 := ⟨e - 1, by omega⟩
  have h1 := hp (e' + 1) (by omega)
  have h2 := hp e' (by omega)
  have h3 := hpc e'
  have h4 := hpc (e' + 1)
  have h5 := hc e'
  have h6 : (if e' + 1 = s then 1 else 0) = 0 := by
    have : e' + 1 ≠ s := by omega
    simp [this]
  omega

/-- t moves in a row, from the board c -/
inductive Reach (c : Nat → Nat) : Nat → (Nat → Nat) → Prop where
  | zero : Reach c 0 c
  | succ (t : Nat) (c' c'' : Nat → Nat) : Reach c t c' → Step c' c'' → Reach c (t + 1) c''

/-- After t moves there is no pair above 2^(k+t). -/
theorem reach_nopair (k : Nat) (hk : 2 ≤ k) (c : Nat → Nat) (hp : NoPair k c) :
    ∀ (t : Nat) (c' : Nat → Nat), Reach c t c' → NoPair (k + t) c' := by
  intro t c' h
  induction h with
  | zero => exact hp
  | succ t c' c'' _ hs ih => exact step_nopair (k + t) (by omega) c' c'' hs ih

/-- A tile 2^(m+1) is made by a merge of two tiles 2^m. So the move that makes it starts from a board with a pair
    at 2^m. From a board with no pair above 2^k, such a board is at least m - k moves away. -/
theorem pair_needs (k m : Nat) (hk : 2 ≤ k) (c c' : Nat → Nat) (hp : NoPair k c) (t : Nat)
    (h : Reach c t c') (h2 : 2 ≤ c' m) : m ≤ k + t := by
  have := reach_nopair k hk c hp t c' h
  apply Nat.le_of_not_lt
  intro hlt
  have := this m hlt
  omega

/-- The win horizon. The tile 2^(m+1) cannot be made by any of the first m - k moves: the merge that makes it is
    move number m - k + 1 at the earliest. -/
theorem win_horizon (k m : Nat) (hk : 2 ≤ k) (c c' : Nat → Nat) (hp : NoPair k c) (t : Nat)
    (h : Reach c t c') (ht : k + t < m) : c' m ≤ 1 := by
  apply Nat.le_of_not_lt
  intro h2
  have := pair_needs k m hk c c' hp t h h2
  omega

/-- The 32768 from a board whose equal tiles are all 4 or smaller: no pair of 16384 for the first 11 boards, so the
    32768 is made by move 13 at the earliest. -/
theorem overtime_13 (c c' : Nat → Nat) (hp : NoPair 2 c) (t : Nat) (h : Reach c t c') (ht : t < 12) : c' 14 ≤ 1 :=
  win_horizon 2 14 (Nat.le_refl 2) c c' hp t h (by omega)

/-- A search of d moves sees a 32768 only if the board holds a pair at 2^(15 - d) or above:
    3 moves need a pair of 4096 or larger, 5 moves a pair of 1024 or larger. -/
theorem see_32768 (k d : Nat) (hk : 2 ≤ k) (c c' : Nat → Nat) (hp : NoPair k c) (t : Nat)
    (h : Reach c t c') (ht : t + 1 ≤ d) (hd : k + d < 15) : c' 14 ≤ 1 :=
  win_horizon k 14 hk c c' hp t h (by omega)

theorem see_3ply (c c' : Nat → Nat) (hp : NoPair 11 c) (t : Nat) (h : Reach c t c') (ht : t ≤ 2) : c' 14 ≤ 1 :=
  see_32768 11 3 (by omega) c c' hp t h (by omega) (by omega)

theorem see_5ply (c c' : Nat → Nat) (hp : NoPair 9 c) (t : Nat) (h : Reach c t c') (ht : t ≤ 4) : c' 14 ≤ 1 :=
  see_32768 9 5 (by omega) c c' hp t h (by omega) (by omega)

/-- The bound is reached. The chain 16384, 8192, ..., 16, 8, 4, 4 has its only pair at the 4s. One merge per move
    and no use of the spawns brings a pair of 2^(3 + t) after t moves (the spawned 2s pile up at exponent 1). -/
def chain (t : Nat) (e : Nat) : Nat :=
  if e = 1 then t else if e = t + 2 then 2 else if t + 2 < e ∧ e ≤ 14 then 1 else 0

theorem chain_step (t : Nat) (ht : t + 2 ≤ 13) : Step (chain t) (chain (t + 1)) := by
  refine ⟨fun e => if e = t + 2 then 1 else 0, 1, ?_, Or.inl rfl, ?_⟩
  · intro e
    show 2 * (if e = t + 2 then 1 else 0) ≤ chain t e
    unfold chain
    repeat' split
    all_goals omega
  · intro e
    show chain (t + 1) (e + 1)
      = chain t (e + 1) - 2 * (if e + 1 = t + 2 then 1 else 0) + (if e = t + 2 then 1 else 0) + (if e + 1 = 1 then 1 else 0)
    unfold chain
    repeat' split
    all_goals omega

theorem chain_reach : ∀ t, t + 2 ≤ 14 → Reach (chain 0) t (chain t)
  | 0, _ => Reach.zero
  | t + 1, h => Reach.succ t _ _ (chain_reach t (by omega)) (chain_step t (by omega))

/-- 12 moves after the chain with a pair of 4s there is a pair of 16384, and not before (overtime_13). -/
theorem chain_tight : NoPair 2 (chain 0) ∧ Reach (chain 0) 12 (chain 12) ∧ chain 12 14 = 2 := by
  refine ⟨?_, chain_reach 12 (by omega), by decide⟩
  intro e he
  unfold chain
  repeat' split
  all_goals omega
