/-! The 2048 move keeps the tile sum (the step from the game to the walk model).
A row is a list of tile values, 0 = empty. A move left drops the empties, merges equal neighbours
from the left (each tile merges at most once), and pads with empties back to the row length. -/

def compress (l : List Nat) : List Nat := l.filter (· != 0)

def merge : List Nat → List Nat
  | a :: b :: t => if a = b then (a + b) :: merge t else a :: merge (b :: t)
  | l => l
termination_by l => l.length

def slide (l : List Nat) : List Nat :=
  let m := merge (compress l)
  m ++ List.replicate (l.length - m.length) 0

theorem merge_sum : ∀ l : List Nat, (merge l).sum = l.sum
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    have h1 := merge_sum t
    have h2 := merge_sum (b :: t)
    by_cases h : a = b
    · simp [merge, h, h1]; omega
    · simp [merge, h]; simp at h2; omega
termination_by l => l.length

theorem merge_length : ∀ l : List Nat, (merge l).length ≤ l.length
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    have h1 := merge_length t
    have h2 := merge_length (b :: t)
    by_cases h : a = b
    · simp [merge, h]; omega
    · simp [merge, h]; simp at h2; omega
termination_by l => l.length

theorem compress_sum : ∀ l : List Nat, (compress l).sum = l.sum
  | [] => by simp [compress]
  | a :: t => by
    have ih := compress_sum t
    simp [compress] at ih ⊢
    by_cases h : a = 0
    · simp [h, ih]
    · simp [h, ih]

theorem compress_length (l : List Nat) : (compress l).length ≤ l.length := by
  simp [compress]; exact List.length_filter_le _ _

theorem slide_sum (l : List Nat) : (slide l).sum = l.sum := by
  simp [slide, merge_sum, compress_sum]

theorem slide_length (l : List Nat) : (slide l).length = l.length := by
  have h1 := merge_length (compress l)
  have h2 := compress_length l
  simp [slide]; omega

/-- a move right is a move left on the reversed row, read back reversed -/
def slideRight (l : List Nat) : List Nat := (slide l.reverse).reverse

theorem slideRight_sum (l : List Nat) : (slideRight l).sum = l.sum := by
  simp [slideRight, List.sum_reverse, slide_sum]

/-- a board is a list of rows (moves up and down act on the columns, the same rows of the transpose);
moving every row keeps the board sum -/
theorem board_sum (f : List Nat → List Nat) (hf : ∀ l, (f l).sum = l.sum) :
    ∀ rows : List (List Nat), ((rows.map f).map List.sum).sum = (rows.map List.sum).sum
  | [] => by simp
  | r :: rs => by
    have ih := board_sum f hf rs
    simp at ih
    simp [hf r, ih]

#print axioms board_sum
#print axioms slide_length
-- the rule matches the game: [4, 4, 0, 0], [8, 8, 0, 0], [4, 4, 0, 0], [0, 0, 4, 4]
#eval (slide [2, 2, 2, 2], slide [4, 0, 4, 8], slide [2, 2, 4, 0], slideRight [2, 2, 0, 4])

/-! A move never lowers the number of empty cells: the tile count of a row can only go down. -/

theorem compress_pos (l : List Nat) : ∀ x ∈ compress l, x ≠ 0 := by
  intro x hx; simp [compress] at hx; exact hx.2

theorem merge_pos : ∀ l : List Nat, (∀ x ∈ l, x ≠ 0) → ∀ x ∈ merge l, x ≠ 0
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    intro h x hx
    have ha : a ≠ 0 := h a (by simp)
    have hb : b ≠ 0 := h b (by simp)
    have ht : ∀ y ∈ t, y ≠ 0 := fun y hy => h y (by simp [hy])
    have hbt : ∀ y ∈ b :: t, y ≠ 0 := fun y hy => h y (List.mem_cons_of_mem a hy)
    by_cases hab : a = b
    · simp [merge, hab] at hx
      rcases hx with hx | hx
      · omega
      · exact merge_pos t ht x hx
    · simp [merge, hab] at hx
      rcases hx with hx | hx
      · omega
      · exact merge_pos (b :: t) hbt x hx
termination_by l => l.length

theorem compress_append_zeros (m : List Nat) (k : Nat) (h : ∀ x ∈ m, x ≠ 0) :
    compress (m ++ List.replicate k 0) = m := by
  simp [compress, List.filter_append]
  exact h

/-- tiles after a move left <= tiles before, so empty cells never decrease -/
theorem slide_tiles (l : List Nat) : (compress (slide l)).length ≤ (compress l).length := by
  have hp := merge_pos (compress l) (compress_pos l)
  simp only [slide]
  rw [compress_append_zeros _ _ hp]
  exact merge_length _

#print axioms slide_tiles

/-! The biggest tile never shrinks: every tile of a row is at most some tile of the moved row.
So "the board holds a tile >= 2^k" is permanent along any game, and a stage defined by it is absorbing. -/

theorem merge_dom : ∀ l : List Nat, ∀ x ∈ l, ∃ y ∈ merge l, x ≤ y
  | [] => by simp
  | [a] => by intro x hx; exact ⟨x, by simp [merge] at hx ⊢; exact hx, Nat.le_refl x⟩
  | a :: b :: t => by
    intro x hx
    by_cases hab : a = b
    · simp at hx
      rcases hx with rfl | rfl | hx
      · exact ⟨x + b, by simp [merge, hab], by omega⟩
      · exact ⟨a + x, by simp [merge, hab], by omega⟩
      · obtain ⟨y, hy, hxy⟩ := merge_dom t x hx
        exact ⟨y, by simp [merge, hab, hy], hxy⟩
    · simp at hx
      rcases hx with rfl | hx
      · exact ⟨x, by simp [merge, hab], Nat.le_refl x⟩
      · obtain ⟨y, hy, hxy⟩ := merge_dom (b :: t) x (by simp; exact hx)
        exact ⟨y, by simp [merge, hab]; exact Or.inr hy, hxy⟩
termination_by l => l.length

theorem slide_dom (l : List Nat) : ∀ x ∈ l, ∃ y ∈ slide l, x ≤ y := by
  intro x hx
  by_cases h0 : x = 0
  · -- the moved row has the same length, so it is not empty
    have hlen := slide_length l
    have hne : slide l ≠ [] := by
      intro h; rw [h] at hlen; simp at hlen
      have : l = [] := List.eq_nil_of_length_eq_zero hlen.symm
      subst this; simp at hx
    obtain ⟨y, hy⟩ := List.exists_mem_of_ne_nil _ hne
    exact ⟨y, hy, by omega⟩
  · have hc : x ∈ compress l := by simp [compress]; exact ⟨hx, h0⟩
    obtain ⟨y, hy, hxy⟩ := merge_dom _ x hc
    exact ⟨y, by simp [slide]; exact Or.inl hy, hxy⟩

#print axioms slide_dom
