import Popcount
/-! A board whose tile count equals popcount(h) has all tiles different (no merge is possible).
Tiles are given by their exponents. With lemma 1 (`tiles_ge_pc`) this makes the bottleneck boards of
Corollary 3 exact: at h = 2^m - 1 with m tiles, every tile is distinct. -/

theorem sum_erase (a : Nat) : ∀ t : List Nat, a ∈ t →
    (t.map (2 ^ ·)).sum = 2 ^ a + ((t.erase a).map (2 ^ ·)).sum
  | [], h => by simp at h
  | b :: t, h => by
    by_cases e : b = a
    · subst e; simp
    · have ht : a ∈ t := by simp [e, Ne.symm e] at h; exact h
      have ih := sum_erase a t ht
      have : (b :: t).erase a = b :: t.erase a := by simp [List.erase_cons, e]
      rw [this]; simp [ih]; omega

theorem length_erase_of_mem' (a : Nat) : ∀ t : List Nat, a ∈ t → (t.erase a).length + 1 = t.length
  | [], h => by simp at h
  | b :: t, h => by
    by_cases e : b = a
    · subst e; simp
    · have ht : a ∈ t := by simp [e, Ne.symm e] at h; exact h
      have : (b :: t).erase a = b :: t.erase a := by simp [List.erase_cons, e]
      rw [this]; simp [length_erase_of_mem' a t ht]

theorem min_nodup : ∀ L : List Nat, L.length = pc (L.map (2 ^ ·)).sum → L.Nodup
  | [], _ => List.nodup_nil
  | a :: t, h => by
    have hs : ((a :: t).map (2 ^ ·)).sum = 2 ^ a + (t.map (2 ^ ·)).sum := by simp
    rw [hs] at h
    simp at h
    by_cases m : a ∈ t
    · -- two copies of 2^a: merge them into one 2^(a+1), same sum, one tile fewer
      exfalso
      have e1 := sum_erase a t m
      have e2 := length_erase_of_mem' a t m
      have key := tiles_ge_pc' ((a + 1) :: t.erase a)
      have : (((a + 1) :: t.erase a).map (2 ^ ·)).sum = 2 ^ a + (t.map (2 ^ ·)).sum := by
        simp [e1, Nat.pow_succ]; omega
      rw [this] at key; simp at key; omega
    · have h1 := pc_add_le _ (2 ^ a) (t.map (2 ^ ·)).sum rfl
      rw [pc_pow] at h1
      have h2 := tiles_ge_pc' t
      have ht : t.length = pc (t.map (2 ^ ·)).sum := by omega
      exact List.nodup_cons.mpr ⟨m, min_nodup t ht⟩

#print axioms min_nodup
