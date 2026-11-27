/-! Lower bounds from restricted play and from pessimistic leaves (MATH.md Theorem 6, squeeze tables).
Values are integers (scaled probabilities or scores); a chance node weights its children by natural numbers.
`lmax_sub`: if every value the restricted player can choose is at most some value the full player can choose,
the restricted maximum is at most the full maximum. This covers both dropping moves and lowering their values.
`lmax_nonneg`: a state with no allowed move is counted as 0, and 0 is at most the full maximum when values are not negative.
`wsum_mono`: a chance node with the same weights and lower children has a lower weighted sum.
By induction over the layers of the game (the sum of the tiles grows with every spawn), the table of the
restricted game is a lower bound on the value of the full game at every state. -/

def lmax : List Int → Int
  | [] => 0
  | [a] => a
  | a :: b :: t => max a (lmax (b :: t))

theorem le_lmax : ∀ (l : List Int) (x : Int), x ∈ l → x ≤ lmax l
  | [], x, h => by simp at h
  | [a], x, h => by simp at h; simp [lmax, h]
  | a :: b :: t, x, h => by
    simp only [lmax]
    rcases List.mem_cons.mp h with h | h
    · subst h; exact Int.le_max_left _ _
    · exact Int.le_trans (le_lmax (b :: t) x h) (Int.le_max_right _ _)

theorem lmax_mem : ∀ (l : List Int), l ≠ [] → lmax l ∈ l
  | [], h => absurd rfl h
  | [a], _ => by simp [lmax]
  | a :: b :: t, _ => by
    simp only [lmax]
    have ih := lmax_mem (b :: t) (by simp)
    by_cases h : a ≤ lmax (b :: t)
    · rw [Int.max_eq_right h]; exact List.mem_cons_of_mem _ ih
    · rw [Int.max_eq_left (by omega)]; exact List.mem_cons_self ..

/-- restricted play: fewer moves, or the same moves with lower values, give a lower maximum -/
theorem lmax_sub (a b : List Int) (ha : a ≠ []) (h : ∀ x ∈ a, ∃ y ∈ b, x ≤ y) : lmax a ≤ lmax b := by
  obtain ⟨y, hy, hxy⟩ := h _ (lmax_mem a ha)
  exact Int.le_trans hxy (le_lmax b y hy)

/-- a restricted state with no allowed move counts as 0, which is a lower bound when values are not negative -/
theorem lmax_nonneg (b : List Int) (h : ∀ y ∈ b, 0 ≤ y) : 0 ≤ lmax b := by
  by_cases hb : b = []
  · subst hb; simp [lmax]
  · exact h _ (lmax_mem b hb)

def wsum : List (Nat × Int) → Int
  | [] => 0
  | (w, v) :: t => (w : Int) * v + wsum t

/-- same weights, every child of the first at most the matching child of the second -/
def leW : List (Nat × Int) → List (Nat × Int) → Prop
  | [], [] => True
  | (w, x) :: t, (w', y) :: s => w = w' ∧ x ≤ y ∧ leW t s
  | _, _ => False

theorem wsum_mono : ∀ (a b : List (Nat × Int)), leW a b → wsum a ≤ wsum b
  | [], [], _ => by simp [wsum]
  | (w, x) :: t, (w', y) :: s, h => by
    obtain ⟨hw, hxy, ht⟩ := h
    subst hw
    have ih := wsum_mono t s ht
    simp only [wsum]
    exact Int.add_le_add (Int.mul_le_mul_of_nonneg_left hxy (Int.natCast_nonneg w)) ih
  | [], _ :: _, h => by simp [leW] at h
  | _ :: _, [], h => by simp [leW] at h

#print axioms lmax_sub
#print axioms lmax_nonneg
#print axioms wsum_mono
