/-! Surv.lean: a board with an empty cell and a tile has a legal move (MATH.md Lemma 131, src/surv.rs).
A line is a list of exponents, 0 for an empty cell. A move toward the front packs the tiles at the front, so the
moved line has only zeros after its first zero. A line with a zero before a tile is not of that shape, so the move
changes it. Core Lean only. -/

/-- If a cell is empty and another holds a tile, a row or a column holds both: the row of the empty cell (first case)
or the column of the tile (second case). -/
theorem mixed_line (e : Nat → Nat → Bool) (i0 j0 i1 j1 : Nat) (h0 : e i0 j0 = false) (h1 : e i1 j1 = true) :
    (e i0 j0 = false ∧ e i0 j1 = true) ∨ (e i0 j1 = false ∧ e i1 j1 = true) := by
  cases h : e i0 j1
  · exact Or.inr ⟨rfl, h1⟩
  · exact Or.inl ⟨h0, rfl⟩

/-- only zeros after the first zero -/
def ZeroTail (l : List Nat) : Prop := ∀ l1 l2, l = l1 ++ 0 :: l2 → ∀ x, x ∈ l2 → x = 0

/-- a line with a zero before a tile is not packed -/
theorem not_zeroTail (l1 l2 l3 : List Nat) (a : Nat) (ha : a ≠ 0) : ¬ ZeroTail (l1 ++ 0 :: (l2 ++ a :: l3)) := by
  intro h
  exact ha (h l1 (l2 ++ a :: l3) rfl a (by simp))

/-- tiles packed at the front, then zeros: only zeros after the first zero -/
theorem zeroTail_packed (c : List Nat) (k : Nat) (hc : ∀ x, x ∈ c → x ≠ 0) : ZeroTail (c ++ List.replicate k 0) := by
  intro l1 l2 h x hx
  rcases List.append_eq_append_iff.mp h with ⟨a', h1, h2⟩ | ⟨c', h1, h2⟩
  · -- the first zero of the split lies in the zeros: l2 is a part of them
    have hm : x ∈ List.replicate k 0 := by rw [h2]; simp [hx]
    exact (List.mem_replicate.mp hm).2
  · -- c = l1 ++ c' and 0 :: l2 = c' ++ zeros
    cases c' with
    | nil =>
      have hm : x ∈ List.replicate k 0 := by
        have : (0 :: l2) = List.replicate k 0 := by simpa using h2
        rw [← this]; simp [hx]
      exact (List.mem_replicate.mp hm).2
    | cons y t =>
      have hy : y = 0 := by
        have := h2; simp at this; exact this.1.symm
      exact absurd hy (hc y (by rw [h1]; simp))

/-- so a move toward the front changes a line that has a zero before a tile, whatever the merges do, as long as the
moved line is tiles then zeros -/
theorem move_changes (c : List Nat) (k : Nat) (hc : ∀ x, x ∈ c → x ≠ 0) (l1 l2 l3 : List Nat) (a : Nat) (ha : a ≠ 0) :
    c ++ List.replicate k 0 ≠ l1 ++ 0 :: (l2 ++ a :: l3) := by
  intro h
  exact not_zeroTail l1 l2 l3 a ha (h ▸ zeroTail_packed c k hc)

/-- a line with a zero and a tile has a zero before a tile, or its reverse has -/
theorem zero_before_tile (l : List Nat) (a : Nat) (ha : a ≠ 0) (h0 : 0 ∈ l) (h1 : a ∈ l) :
    (∃ l1 l2 l3 b, b ≠ 0 ∧ l = l1 ++ 0 :: (l2 ++ b :: l3)) ∨ (∃ l1 l2 l3 b, b ≠ 0 ∧ l = l1 ++ b :: (l2 ++ 0 :: l3)) := by
  obtain ⟨s, t, hst⟩ := List.append_of_mem h0
  subst hst
  rcases List.mem_append.mp h1 with hs | ht
  · obtain ⟨s1, s2, e⟩ := List.append_of_mem hs
    subst e
    exact Or.inr ⟨s1, s2, t, a, ha, by simp⟩
  · rcases List.mem_cons.mp ht with e | ht'
    · exact absurd e ha
    · obtain ⟨t1, t2, e⟩ := List.append_of_mem ht'
      subst e
      exact Or.inl ⟨s, t1, t2, a, ha, rfl⟩
