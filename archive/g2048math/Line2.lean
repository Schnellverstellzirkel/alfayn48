/-! More facts about one line of a 2048 move (MATH.md Lemmas 36 to 40). Core Lean only.
`merge` is the move on a line without empty cells, as in Frozen.lean: exponents, merge from the wall side. -/

def merge : List Nat → List Nat × Nat
  | a :: b :: t =>
    if a = b then ((a + 1) :: (merge t).1, (merge t).2 + 2 ^ (a + 1))
    else (a :: (merge (b :: t)).1, (merge (b :: t)).2)
  | l => (l, 0)

/-- the line has two equal neighbours -/
def HasPair : List Nat → Prop
  | a :: b :: t => a = b ∨ HasPair (b :: t)
  | _ => False

/-- the line has two neighbours equal to `x` -/
def PairAt (x : Nat) : List Nat → Prop
  | a :: b :: t => (a = x ∧ b = x) ∨ PairAt x (b :: t)
  | _ => False

/-- A move never adds tiles to a line. -/
theorem merge_len_le : ∀ l : List Nat, (merge l).1.length ≤ l.length
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    have h1 := merge_len_le t
    have h2 := merge_len_le (b :: t)
    by_cases e : a = b
    · simp [merge, e]; omega
    · simp [merge, e]; simp at h2; omega

/-- A line with two equal neighbours loses at least one tile: the move frees a cell. -/
theorem merge_len_lt : ∀ l : List Nat, HasPair l → (merge l).1.length < l.length
  | [], h => by simp [HasPair] at h
  | [a], h => by simp [HasPair] at h
  | a :: b :: t, h => by
    have h1 := merge_len_le t
    by_cases e : a = b
    · simp [merge, e]; omega
    · have hp : HasPair (b :: t) := by
        simp only [HasPair] at h
        rcases h with h | h
        · exact absurd h e
        · exact h
      have h2 := merge_len_lt (b :: t) hp
      simp [merge, e]; simp at h2; omega

/-- A line with no two equal neighbours does not change: the move is not legal on a full line. -/
theorem merge_stuck : ∀ l : List Nat, ¬ HasPair l → (merge l).1 = l
  | [], _ => by simp [merge]
  | [a], _ => by simp [merge]
  | a :: b :: t, h => by
    have e : a ≠ b := fun q => h (by simp only [HasPair]; exact Or.inl q)
    have hp : ¬ HasPair (b :: t) := fun q => h (by simp only [HasPair]; exact Or.inr q)
    have ih := merge_stuck (b :: t) hp
    simp [merge, e, ih]

/-- Every tile after the move was there before, or is the merge of two equal neighbours one step smaller. -/
theorem merge_new : ∀ (l : List Nat) (x : Nat), x ∈ (merge l).1 → x ∈ l ∨ ∃ a, x = a + 1 ∧ PairAt a l
  | [], x, h => by simp [merge] at h
  | [a], x, h => by simp [merge] at h; exact Or.inl (by simp [h])
  | a :: b :: t, x, h => by
    by_cases e : a = b
    · subst e
      simp [merge] at h
      rcases h with h | h
      · exact Or.inr ⟨a, h, by simp [PairAt]⟩
      · rcases merge_new t x h with h' | ⟨c, hc, hp⟩
        · exact Or.inl (by simp [h'])
        · refine Or.inr ⟨c, hc, ?_⟩
          simp only [PairAt]
          refine Or.inr ?_
          match t, hp with
          | p :: q :: u, hp => simp only [PairAt]; exact Or.inr hp
    · simp [merge, e] at h
      rcases h with h | h
      · exact Or.inl (by simp [h])
      · rcases merge_new (b :: t) x h with h' | ⟨c, hc, hp⟩
        · exact Or.inl (List.mem_cons_of_mem a h')
        · exact Or.inr ⟨c, hc, by simp only [PairAt]; exact Or.inr hp⟩

theorem pairAt_mem : ∀ (l : List Nat) (x : Nat), PairAt x l → x ∈ l
  | [], x, h => by simp [PairAt] at h
  | [a], x, h => by simp [PairAt] at h
  | a :: b :: t, x, h => by
    simp only [PairAt] at h
    rcases h with h | h
    · simp [h.1]
    · exact List.mem_cons_of_mem a (pairAt_mem (b :: t) x h)

/-- The biggest tile grows by at most one step per move. -/
theorem merge_bound (l : List Nat) (m : Nat) (h : ∀ a ∈ l, a ≤ m) : ∀ x ∈ (merge l).1, x ≤ m + 1 := by
  intro x hx
  rcases merge_new l x hx with h' | ⟨a, ha, hp⟩
  · have := h x h'; omega
  · have := h a (pairAt_mem l a hp); omega

/-- A tile `g` that is new on the line needs two neighbours `g - 1` before the move. -/
theorem goal_needs_pair (l : List Nat) (g : Nat) (hg : (g + 1) ∈ (merge l).1) (hn : (g + 1) ∉ l) : PairAt g l := by
  rcases merge_new l (g + 1) hg with h' | ⟨a, ha, hp⟩
  · exact absurd h' hn
  · have : a = g := by omega
    subst this; exact hp

#print axioms merge_len_lt
#print axioms merge_stuck
#print axioms goal_needs_pair
#print axioms merge_bound
