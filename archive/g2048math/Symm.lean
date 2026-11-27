import Survive
/-!
Symm.lean: the moves commute with the eight symmetries of the board (MATH.md Lemma 141).

What it certifies. Every table and network of the player reads a board up to the eight symmetries of the square:
the n-tuple networks sum their tuples over the eight images, and the frames and masked tables turn a board so that
its largest tile sits in one corner before the lookup. That is sound only if a symmetry maps the game onto itself:
the image of a move is a move of the image. This file proves it on the real board of Survive.lean. With `refl` the
mirror left to right and `tr` the transpose (the two generate all eight symmetries):
- refl (left b) = right (refl b), refl (right b) = left (refl b), refl (up b) = up (refl b), refl (down b) = down (refl b);
- tr (left b) = up (tr b), tr (right b) = down (tr b), tr (up b) = left (tr b), tr (down b) = right (tr b);
- both keep the number of empty cells, both are their own inverse, and a spawn on cell j of b is a spawn on the
  image cell of the image board.
So a move is legal on b exactly when its image move is legal on the image of b (`refl_legal`, `tr_legal`). Not in
this file: the reward of a move (the same lines are slid, so it is the same, but this model does not output it), and
the step from these facts to "every value defined by the game recursion is symmetric". Core Lean only.
-/

def refl : List Nat → List Nat
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] =>
    [a3, a2, a1, a0, a7, a6, a5, a4, a11, a10, a9, a8, a15, a14, a13, a12]
  | l => l

def tr : List Nat → List Nat
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] =>
    [a0, a4, a8, a12, a1, a5, a9, a13, a2, a6, a10, a14, a3, a7, a11, a15]
  | l => l

/-- a board of 16 cells is a list of 16 named cells -/
theorem cells (b : List Nat) (hb : b.length = 16) : ∃ a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15,
    b = [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    exact ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩

theorem refl_left (b : List Nat) (hb : b.length = 16) : refl (mv 0 b) = mv 1 (refl b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem refl_right (b : List Nat) (hb : b.length = 16) : refl (mv 1 b) = mv 0 (refl b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem refl_up (b : List Nat) (hb : b.length = 16) : refl (mv 2 b) = mv 2 (refl b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem refl_down (b : List Nat) (hb : b.length = 16) : refl (mv 3 b) = mv 3 (refl b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem tr_left (b : List Nat) (hb : b.length = 16) : tr (mv 0 b) = mv 2 (tr b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem tr_right (b : List Nat) (hb : b.length = 16) : tr (mv 1 b) = mv 3 (tr b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem tr_up (b : List Nat) (hb : b.length = 16) : tr (mv 2 b) = mv 0 (tr b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem tr_down (b : List Nat) (hb : b.length = 16) : tr (mv 3 b) = mv 1 (tr b) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl

theorem refl_refl (b : List Nat) (hb : b.length = 16) : refl (refl b) = b := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem tr_tr (b : List Nat) (hb : b.length = 16) : tr (tr b) = b := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl

theorem refl_length (b : List Nat) (hb : b.length = 16) : (refl b).length = 16 := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl
theorem tr_length (b : List Nat) (hb : b.length = 16) : (tr b).length = 16 := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb; rfl

theorem refl_c0 (b : List Nat) (hb : b.length = 16) : c0 (refl b) = c0 b := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  simp only [refl, c0_cons, c0_nil]; omega
theorem tr_c0 (b : List Nat) (hb : b.length = 16) : c0 (tr b) = c0 b := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  simp only [tr, c0_cons, c0_nil]; omega

/-- the image cell of j under the mirror and under the transpose -/
def rcell (j : Nat) : Nat := 4 * (j / 4) + (3 - j % 4)
def tcell (j : Nat) : Nat := 4 * (j % 4) + j / 4

/-- a spawn commutes with the symmetries: spawning v on cell j, then mirroring, is mirroring, then spawning v on
the image cell (checked cell by cell for the 16 cells) -/
theorem refl_set (b : List Nat) (hb : b.length = 16) (j v : Nat) (hj : j < 16) :
    refl (b.set j v) = (refl b).set (rcell j) v := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 ∨ j = 10 ∨ j = 11 ∨
      j = 12 ∨ j = 13 ∨ j = 14 ∨ j = 15 := by omega
  rcases this with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl
theorem tr_set (b : List Nat) (hb : b.length = 16) (j v : Nat) (hj : j < 16) :
    tr (b.set j v) = (tr b).set (tcell j) v := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 ∨ j = 10 ∨ j = 11 ∨
      j = 12 ∨ j = 13 ∨ j = 14 ∨ j = 15 := by omega
  rcases this with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

/-- legality is carried over: a move changes b exactly when its image changes the image of b -/
theorem refl_legal (b : List Nat) (hb : b.length = 16) (d : Nat) (hd : d < 4) :
    (mv d b ≠ b ↔ mv (if d = 0 then 1 else if d = 1 then 0 else d) (refl b) ≠ refl b) := by
  have inj : ∀ x y : List Nat, x.length = 16 → y.length = 16 → (refl x = refl y ↔ x = y) := by
    intro x y hx hy
    constructor
    · intro h; rw [← refl_refl x hx, ← refl_refl y hy, h]
    · intro h; rw [h]
  have e : refl (mv d b) = mv (if d = 0 then 1 else if d = 1 then 0 else d) (refl b) := by
    have : d = 0 ∨ d = 1 ∨ d = 2 ∨ d = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl
    · exact refl_left b hb
    · exact refl_right b hb
    · exact refl_up b hb
    · exact refl_down b hb
  rw [← e]
  exact not_congr (inj _ _ (mv_length d b hb) hb).symm

theorem tr_legal (b : List Nat) (hb : b.length = 16) (d : Nat) (hd : d < 4) :
    (mv d b ≠ b ↔ mv (if d = 0 then 2 else if d = 1 then 3 else if d = 2 then 0 else 1) (tr b) ≠ tr b) := by
  have inj : ∀ x y : List Nat, x.length = 16 → y.length = 16 → (tr x = tr y ↔ x = y) := by
    intro x y hx hy
    constructor
    · intro h; rw [← tr_tr x hx, ← tr_tr y hy, h]
    · intro h; rw [h]
  have e : tr (mv d b) = mv (if d = 0 then 2 else if d = 1 then 3 else if d = 2 then 0 else 1) (tr b) := by
    have : d = 0 ∨ d = 1 ∨ d = 2 ∨ d = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl
    · exact tr_left b hb
    · exact tr_right b hb
    · exact tr_up b hb
    · exact tr_down b hb
  rw [← e]
  exact not_congr (inj _ _ (mv_length d b hb) hb).symm

#print axioms refl_left
#print axioms tr_down
#print axioms refl_set
#print axioms tr_legal
