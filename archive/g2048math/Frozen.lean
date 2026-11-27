/-! Frozen tiles. One 2048 move on one line: drop the empty cells (0), then merge equal neighbours
from the wall side, each tile at most once. Values are exponents (tile 2^v), points = 2^(v+1) per merge.
`merge_map`: relabelling the tiles by an injective φ (fixing 0) commutes with the move and keeps the points,
as long as every value that actually merges, and the merged result, is fixed by φ.
Frozen tiles (distinct, never equal to a buildable tile) satisfy this, so their exact values are irrelevant:
boards that differ only in them have the same future. -/

def merge : List Nat → List Nat × Nat
  | a :: b :: t =>
    if a = b then ((a + 1) :: (merge t).1, (merge t).2 + 2 ^ (a + 1))
    else (a :: (merge (b :: t)).1, (merge (b :: t)).2)
  | l => (l, 0)

def Ok (φ : Nat → Nat) : List Nat → Prop
  | a :: b :: t => (a = b → φ a = a ∧ φ (a + 1) = a + 1) ∧ Ok φ (b :: t)
  | _ => True

theorem ok_tail (φ : Nat → Nat) (x : Nat) (t : List Nat) (h : Ok φ (x :: t)) : Ok φ t := by
  match t, h with
  | [], _ => trivial
  | [_], _ => trivial
  | b :: c :: u, h => exact h.2

theorem merge_map (φ : Nat → Nat) (inj : ∀ a b, φ a = φ b → a = b) :
    ∀ l : List Nat, Ok φ l → merge (l.map φ) = ((merge l).1.map φ, (merge l).2)
  | [], _ => by simp [merge]
  | [a], _ => by simp [merge]
  | a :: b :: t, h => by
    have h1 := h.1
    have h2 : Ok φ (b :: t) := h.2
    by_cases e : a = b
    · subst e
      have ⟨f1, f2⟩ := h1 rfl
      have iht := merge_map φ inj t (ok_tail φ a t h2)
      simp [merge, iht, f1, f2]
    · have ne : φ a ≠ φ b := fun q => e (inj a b q)
      have ihb := merge_map φ inj (b :: t) h2
      simp only [List.map_cons] at ihb ⊢
      simp [merge, ne, e, ihb]

theorem filter_map_comm (φ : Nat → Nat) (inj : ∀ a b, φ a = φ b → a = b) (z : φ 0 = 0) :
    ∀ l : List Nat, (l.map φ).filter (· ≠ 0) = (l.filter (· ≠ 0)).map φ
  | [] => rfl
  | x :: t => by
    have ih := filter_map_comm φ inj z t
    by_cases hx : x = 0
    · subst hx; simp only [List.map_cons, List.filter_cons, z]; simpa using ih
    · have : φ x ≠ 0 := fun q => hx (inj x 0 (q.trans z.symm))
      simp only [List.map_cons, List.filter_cons]; simp only [ne_eq, decide_not] at ih ⊢; simp [hx, this, ih]

/-- The full move on a line with empty cells. -/
theorem move_map (φ : Nat → Nat) (inj : ∀ a b, φ a = φ b → a = b) (z : φ 0 = 0)
    (l : List Nat) (h : Ok φ (l.filter (· ≠ 0))) :
    merge ((l.map φ).filter (· ≠ 0)) = ((merge (l.filter (· ≠ 0))).1.map φ, (merge (l.filter (· ≠ 0))).2) := by
  rw [filter_map_comm φ inj z l]; exact merge_map φ inj _ h

#print axioms move_map
