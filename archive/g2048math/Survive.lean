import Move
import Surv
/-!
Survive.lean: the cut of the survival search is exact on the real 4x4 board (MATH.md Lemma 138, src/survive.rs,
src/surv.rs).

What it certifies. `survival(a, n)` in src/survive.rs (and `Surv::after` in src/surv.rs) is the largest probability
of staying alive over the next n spawns after the afterstate a. Both return 1 at once when n < (empty cells of a),
and both stop the loop over the moves at the first move whose value reaches 1. Lemma 116 (the 87.96% ceiling of
the overtime), Measurement 131 and the exact survival numbers of THEORY 11.19 point 8 come out of that code. This
file proves on the real board that
1. `surv n a = 1` whenever n < (empty cells of a) (`survive_cut`), and
2. every value lies in [0, 1] (`surv_bounds`), so the best move value is 1 as soon as one legal move has value 1
   (`best_one`): the early stop changes no number.

The model. A board is the list of its 16 cells, row by row, 0 for an empty cell and the tile value otherwise. A move
reads each line from the side it moves toward, applies `slide` of Move.lean (drop the empties, merge equal
neighbours from the front once each, pad with empties) and writes the line back. A move is legal when it changes
the board. A spawn puts a 2 (probability 9/10) or a 4 (1/10) on an empty cell chosen uniformly. survive.rs stores
exponents in place of values, which changes no emptiness, no equality of tiles and so no legality. Core Lean only.
-/

/-- 1 for an empty cell, 0 for a tile -/
def z (x : Nat) : Nat := if x = 0 then 1 else 0

/-- the number of empty cells of a list -/
def c0 (l : List Nat) : Nat := l.count 0

theorem c0_nil : c0 [] = 0 := rfl

theorem c0_cons (x : Nat) (l : List Nat) : c0 (x :: l) = z x + c0 l := by
  cases x with
  | zero => simp [c0, z]; omega
  | succ k => simp [c0, z]

theorem c0_compress : ∀ l : List Nat, c0 l + (compress l).length = l.length
  | [] => rfl
  | x :: l => by
      have ih := c0_compress l
      cases x with
      | zero => simp [c0_cons, z, compress] at ih ⊢; omega
      | succ k => simp [c0_cons, z, compress] at ih ⊢; omega

/-- a move of one line never lowers its number of empty cells -/
theorem slide_c0 (l : List Nat) : c0 l ≤ c0 (slide l) := by
  have h1 := slide_tiles l
  have h2 := slide_length l
  have h3 := c0_compress l
  have h4 := c0_compress (slide l)
  omega

def g (l : List Nat) (k : Nat) : Nat := l.getD k 0

theorem four (l : List Nat) (h : l.length = 4) : l = [g l 0, g l 1, g l 2, g l 3] := by
  match l, h with
  | [a, b, c, d], _ => rfl

theorem c0_four (l : List Nat) (h : l.length = 4) : c0 l = z (g l 0) + z (g l 1) + z (g l 2) + z (g l 3) := by
  conv => lhs; rw [four l h]
  simp only [c0_cons, c0_nil]; omega

/-- the empty cells of a moved line of four, cell by cell -/
theorem slide4 (a b c d : Nat) :
    z a + z b + z c + z d ≤ z (g (slide [a, b, c, d]) 0) + z (g (slide [a, b, c, d]) 1)
      + z (g (slide [a, b, c, d]) 2) + z (g (slide [a, b, c, d]) 3) := by
  have h := slide_c0 [a, b, c, d]
  rw [c0_four (slide [a, b, c, d]) (by rw [slide_length]; rfl)] at h
  simp [c0_cons, c0_nil] at h
  omega

/-! The four moves. -/

def mvL : List Nat → List Nat
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] =>
    let r0 := slide [a0, a1, a2, a3]; let r1 := slide [a4, a5, a6, a7]
    let r2 := slide [a8, a9, a10, a11]; let r3 := slide [a12, a13, a14, a15]
    [g r0 0, g r0 1, g r0 2, g r0 3, g r1 0, g r1 1, g r1 2, g r1 3,
     g r2 0, g r2 1, g r2 2, g r2 3, g r3 0, g r3 1, g r3 2, g r3 3]
  | l => l

def mvR : List Nat → List Nat
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] =>
    let r0 := slide [a3, a2, a1, a0]; let r1 := slide [a7, a6, a5, a4]
    let r2 := slide [a11, a10, a9, a8]; let r3 := slide [a15, a14, a13, a12]
    [g r0 3, g r0 2, g r0 1, g r0 0, g r1 3, g r1 2, g r1 1, g r1 0,
     g r2 3, g r2 2, g r2 1, g r2 0, g r3 3, g r3 2, g r3 1, g r3 0]
  | l => l

def mvU : List Nat → List Nat
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] =>
    let c0' := slide [a0, a4, a8, a12]; let c1 := slide [a1, a5, a9, a13]
    let c2 := slide [a2, a6, a10, a14]; let c3 := slide [a3, a7, a11, a15]
    [g c0' 0, g c1 0, g c2 0, g c3 0, g c0' 1, g c1 1, g c2 1, g c3 1,
     g c0' 2, g c1 2, g c2 2, g c3 2, g c0' 3, g c1 3, g c2 3, g c3 3]
  | l => l

def mvD : List Nat → List Nat
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] =>
    let c0' := slide [a12, a8, a4, a0]; let c1 := slide [a13, a9, a5, a1]
    let c2 := slide [a14, a10, a6, a2]; let c3 := slide [a15, a11, a7, a3]
    [g c0' 3, g c1 3, g c2 3, g c3 3, g c0' 2, g c1 2, g c2 2, g c3 2,
     g c0' 1, g c1 1, g c2 1, g c3 1, g c0' 0, g c1 0, g c2 0, g c3 0]
  | l => l

/-- left, right, up, down -/
def mv : Nat → List Nat → List Nat
  | 0 => mvL
  | 1 => mvR
  | 2 => mvU
  | _ => mvD

-- the rule on one board: rows [2 2 4 0], [0 0 0 2], [4 0 4 4], [0 0 0 0]
#eval (mv 0 [2,2,4,0, 0,0,0,2, 4,0,4,4, 0,0,0,0], mv 2 [2,2,4,0, 0,0,0,2, 4,0,4,4, 0,0,0,0])

theorem mv_length (d : Nat) (b : List Nat) (hb : b.length = 16) : (mv d b).length = 16 := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    match d with
    | 0 => rfl
    | 1 => rfl
    | 2 => rfl
    | _ + 3 => rfl

theorem mvL_c0 (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) : c0 [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] ≤ c0 (mvL [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]) := by
  have h0 := slide4 a0 a1 a2 a3; have h1 := slide4 a4 a5 a6 a7
  have h2 := slide4 a8 a9 a10 a11; have h3 := slide4 a12 a13 a14 a15
  simp only [mvL, c0_cons, c0_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  have := Nat.add_le_add (Nat.add_le_add (Nat.add_le_add h0 h1) h2) h3
  omega

theorem mvR_c0 (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) : c0 [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] ≤ c0 (mvR [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]) := by
  have h0 := slide4 a3 a2 a1 a0; have h1 := slide4 a7 a6 a5 a4
  have h2 := slide4 a11 a10 a9 a8; have h3 := slide4 a15 a14 a13 a12
  simp only [mvR, c0_cons, c0_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  have := Nat.add_le_add (Nat.add_le_add (Nat.add_le_add h0 h1) h2) h3
  omega

theorem mvU_c0 (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) : c0 [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] ≤ c0 (mvU [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]) := by
  have h0 := slide4 a0 a4 a8 a12; have h1 := slide4 a1 a5 a9 a13
  have h2 := slide4 a2 a6 a10 a14; have h3 := slide4 a3 a7 a11 a15
  simp only [mvU, c0_cons, c0_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  have := Nat.add_le_add (Nat.add_le_add (Nat.add_le_add h0 h1) h2) h3
  omega

theorem mvD_c0 (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) : c0 [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] ≤ c0 (mvD [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]) := by
  have h0 := slide4 a12 a8 a4 a0; have h1 := slide4 a13 a9 a5 a1
  have h2 := slide4 a14 a10 a6 a2; have h3 := slide4 a15 a11 a7 a3
  simp only [mvD, c0_cons, c0_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  have := Nat.add_le_add (Nat.add_le_add (Nat.add_le_add h0 h1) h2) h3
  omega

/-- a move never lowers the number of empty cells -/
theorem mv_c0 (d : Nat) (b : List Nat) (hb : b.length = 16) : c0 b ≤ c0 (mv d b) := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    match d with
    | 0 => exact mvL_c0 a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15
    | 1 => exact mvR_c0 a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15
    | 2 => exact mvU_c0 a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15
    | _ + 3 => exact mvD_c0 a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15

/-! A board with an empty cell and a tile has a legal move. -/

/-- a line holds an empty cell and a tile -/
def Mixed (a b c d : Nat) : Prop := (a = 0 ∨ b = 0 ∨ c = 0 ∨ d = 0) ∧ (a ≠ 0 ∨ b ≠ 0 ∨ c ≠ 0 ∨ d ≠ 0)

/-- a mixed line changes under the move toward one of its two ends -/
theorem line_moves (l : List Nat) (h0 : 0 ∈ l) (a : Nat) (ha : a ≠ 0) (h1 : a ∈ l) :
    slide l ≠ l ∨ slide l.reverse ≠ l.reverse := by
  have hc := merge_pos (compress l) (compress_pos l)
  have hc' := merge_pos (compress l.reverse) (compress_pos l.reverse)
  rcases zero_before_tile l a ha h0 h1 with ⟨l1, l2, l3, b, hb, e⟩ | ⟨l1, l2, l3, b, hb, e⟩
  · left
    intro h
    have := move_changes _ (l.length - (merge (compress l)).length) hc l1 l2 l3 b hb
    apply this
    have hs : slide l = merge (compress l) ++ List.replicate (l.length - (merge (compress l)).length) 0 := rfl
    rw [← hs, h, e]
  · right
    intro h
    have hr : l.reverse = l3.reverse ++ 0 :: (l2.reverse ++ b :: l1.reverse) := by
      rw [e]; simp [List.reverse_append]
    have := move_changes _ (l.reverse.length - (merge (compress l.reverse)).length) hc' l3.reverse l2.reverse
      l1.reverse b hb
    apply this
    have hs : slide l.reverse = merge (compress l.reverse)
        ++ List.replicate (l.reverse.length - (merge (compress l.reverse)).length) 0 := rfl
    rw [← hs, h, hr]

theorem mixed_moves (a b c d : Nat) (h : Mixed a b c d) :
    slide [a, b, c, d] ≠ [a, b, c, d] ∨ slide [d, c, b, a] ≠ [d, c, b, a] := by
  obtain ⟨h0, h1⟩ := h
  have hz : 0 ∈ [a, b, c, d] := by
    rcases h0 with h | h | h | h <;> simp [h]
  have key : ∀ x, x ≠ 0 → x ∈ [a, b, c, d] →
      slide [a, b, c, d] ≠ [a, b, c, d] ∨ slide [d, c, b, a] ≠ [d, c, b, a] := by
    intro x hx hm
    have := line_moves [a, b, c, d] hz x hx hm
    rw [show [a, b, c, d].reverse = [d, c, b, a] from rfl] at this
    exact this
  rcases h1 with h | h | h | h
  · exact key a h (by simp)
  · exact key b h (by simp)
  · exact key c h (by simp)
  · exact key d h (by simp)

/-- a line that is not mixed is all empty or all tiles -/
theorem unmixed (a b c d : Nat) (h : ¬ Mixed a b c d) : z a = z b ∧ z b = z c ∧ z c = z d := by
  unfold Mixed at h
  by_cases ha : a = 0 <;> by_cases hb : b = 0 <;> by_cases hc : c = 0 <;> by_cases hd : d = 0 <;>
    simp_all [z]

theorem z_le (x : Nat) : z x ≤ 1 := by unfold z; split <;> omega

/-- if the moved line is the line, its four cells are the cells of the line -/
theorem fix4 (a b c d : Nat) (h0 : g (slide [a, b, c, d]) 0 = a) (h1 : g (slide [a, b, c, d]) 1 = b)
    (h2 : g (slide [a, b, c, d]) 2 = c) (h3 : g (slide [a, b, c, d]) 3 = d) : slide [a, b, c, d] = [a, b, c, d] := by
  rw [four (slide [a, b, c, d]) (by rw [slide_length]; rfl), h0, h1, h2, h3]

/-- A board with at least one empty cell and at least one tile has a legal move. -/
theorem has_move (b : List Nat) (hb : b.length = 16) (h1 : 1 ≤ c0 b) (h2 : c0 b ≤ 15) :
    ∃ d, d < 4 ∧ mv d b ≠ b := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    -- some row or column is mixed, else every cell is empty or every cell holds a tile
    have hmix : Mixed a0 a1 a2 a3 ∨ Mixed a4 a5 a6 a7 ∨ Mixed a8 a9 a10 a11 ∨ Mixed a12 a13 a14 a15 ∨
        Mixed a0 a4 a8 a12 ∨ Mixed a1 a5 a9 a13 ∨ Mixed a2 a6 a10 a14 ∨ Mixed a3 a7 a11 a15 := by
      apply Classical.byContradiction
      intro hn
      simp only [not_or] at hn
      obtain ⟨r0, r1, r2, r3, k0, k1, k2, k3⟩ := hn
      have e0 := unmixed _ _ _ _ r0; have e1 := unmixed _ _ _ _ r1
      have e2 := unmixed _ _ _ _ r2; have e3 := unmixed _ _ _ _ r3
      have f0 := unmixed _ _ _ _ k0; have f1 := unmixed _ _ _ _ k1
      have f2 := unmixed _ _ _ _ k2; have f3 := unmixed _ _ _ _ k3
      simp only [c0_cons, c0_nil] at h1 h2
      omega
    rcases hmix with h | h | h | h | h | h | h | h
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨0, by decide, fun e => m ?_⟩
        simp only [mv, mvL, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.1 e.2.1 e.2.2.1 e.2.2.2.1
      · refine ⟨1, by decide, fun e => m ?_⟩
        simp only [mv, mvR, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.1 e.2.2.1 e.2.1 e.1
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨0, by decide, fun e => m ?_⟩
        simp only [mv, mvL, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.1 e.2.2.2.2.2.1 e.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.1
      · refine ⟨1, by decide, fun e => m ?_⟩
        simp only [mv, mvR, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.1 e.2.2.2.2.2.1 e.2.2.2.2.1
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨0, by decide, fun e => m ?_⟩
        simp only [mv, mvL, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.1
          e.2.2.2.2.2.2.2.2.2.2.2.1
      · refine ⟨1, by decide, fun e => m ?_⟩
        simp only [mv, mvR, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.1
          e.2.2.2.2.2.2.2.2.1
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨0, by decide, fun e => m ?_⟩
        simp only [mv, mvL, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.2.1
          e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1
      · refine ⟨1, by decide, fun e => m ?_⟩
        simp only [mv, mvR, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1
          e.2.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.1
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨2, by decide, fun e => m ?_⟩
        simp only [mv, mvU, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.1 e.2.2.2.2.1 e.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.1
      · refine ⟨3, by decide, fun e => m ?_⟩
        simp only [mv, mvD, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.1 e.2.2.2.2.1 e.1
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨2, by decide, fun e => m ?_⟩
        simp only [mv, mvU, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.1 e.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.2.1
      · refine ⟨3, by decide, fun e => m ?_⟩
        simp only [mv, mvD, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.1 e.2.1
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨2, by decide, fun e => m ?_⟩
        simp only [mv, mvU, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.1 e.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1
      · refine ⟨3, by decide, fun e => m ?_⟩
        simp only [mv, mvD, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.1 e.2.2.1
    · rcases mixed_moves _ _ _ _ h with m | m
      · refine ⟨2, by decide, fun e => m ?_⟩
        simp only [mv, mvU, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.1 e.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1
      · refine ⟨3, by decide, fun e => m ?_⟩
        simp only [mv, mvD, List.cons.injEq] at e
        exact fix4 _ _ _ _ e.2.2.2.2.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.2.2.2.2.1 e.2.2.2.2.2.2.2.1 e.2.2.2.1

/-! A spawn takes exactly one empty cell. -/

theorem c0_le_length : ∀ l : List Nat, c0 l ≤ l.length
  | [] => Nat.le_refl 0
  | x :: l => by have := c0_le_length l; have := z_le x; simp only [c0_cons, List.length_cons]; omega

theorem c0_set : ∀ (l : List Nat) (j v : Nat), l.getD j 1 = 0 → v ≠ 0 → c0 (l.set j v) + 1 = c0 l
  | [], _, _, h, _ => by simp at h
  | x :: l, 0, v, h, hv => by
      simp at h; subst h
      simp only [List.set, c0_cons, z]; simp [hv]; omega
  | x :: l, j + 1, v, h, hv => by
      have ih := c0_set l j v (by simpa using h) hv
      simp only [List.set, c0_cons]; omega

/-! The survival value. -/

/-- the empty cells of a board, in reading order -/
def empties (a : List Nat) : List Nat := (List.range 16).filter (fun j => a.getD j 1 == 0)

def mx (x y : Rat) : Rat := if x ≤ y then y else x

/-- the best value over the legal moves of the board s (0 when no move is legal) -/
def best (f : List Nat → Rat) (s : List Nat) : Rat :=
  let v := fun d => if mv d s ≠ s then f (mv d s) else 0
  mx (mx (mx (v 0) (v 1)) (v 2)) (v 3)

def rsum : List Rat → Rat
  | [] => 0
  | x :: l => x + rsum l

/-- the largest probability of staying alive over the next n spawns after the afterstate a -/
def surv : Nat → List Nat → Rat
  | 0, _ => 1
  | n + 1, a =>
    if empties a = [] then 0 else
    rsum ((empties a).map (fun j => 9/10 * best (surv n) (a.set j 2) + 1/10 * best (surv n) (a.set j 4)))
      / (empties a).length

theorem best_bounds (f : List Nat → Rat) (hf : ∀ x, 0 ≤ f x ∧ f x ≤ 1) (s : List Nat) :
    0 ≤ best f s ∧ best f s ≤ 1 := by
  unfold best mx
  have h0 := hf (mv 0 s); have h1 := hf (mv 1 s); have h2 := hf (mv 2 s); have h3 := hf (mv 3 s)
  constructor <;> (repeat' split) <;> grind

/-- The early stop: once a legal move reaches 1, the best value is 1 (values never exceed 1). -/
theorem best_one (f : List Nat → Rat) (hf : ∀ x, 0 ≤ f x ∧ f x ≤ 1) (s : List Nat) (d : Nat) (hd : d < 4)
    (hl : mv d s ≠ s) (h1 : f (mv d s) = 1) : best f s = 1 := by
  have hb := (best_bounds f hf s).2
  have hv : ∀ e, 0 ≤ (if mv e s ≠ s then f (mv e s) else 0) := by
    intro e; split
    · exact (hf _).1
    · exact Rat.le_refl
  have hge : 1 ≤ best f s := by
    unfold best mx
    have : d = 0 ∨ d = 1 ∨ d = 2 ∨ d = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl <;> simp only [hl, h1, ne_eq, not_false_eq_true, ite_true] <;>
      (repeat' split) <;> grind
  grind

theorem rsum_bounds (l : List Rat) (h : ∀ x ∈ l, 0 ≤ x ∧ x ≤ 1) : 0 ≤ rsum l ∧ rsum l ≤ l.length := by
  induction l with
  | nil => simp [rsum]
  | cons x l ih =>
    have hx := h x (by simp)
    have ihl := ih (fun y hy => h y (by simp [hy]))
    simp only [rsum, List.length_cons]
    constructor
    · grind
    · have : ((l.length + 1 : Nat) : Rat) = (l.length : Rat) + 1 := by simp
      grind

theorem rsum_ones (l : List Nat) (f : Nat → Rat) (h : ∀ j ∈ l, f j = 1) : rsum (l.map f) = l.length := by
  induction l with
  | nil => simp [rsum]
  | cons x l ih =>
    simp only [List.map, rsum, List.length_cons]
    rw [h x (by simp), ih (fun j hj => h j (by simp [hj]))]
    simp; grind

/-- every survival value is a probability -/
theorem surv_bounds : ∀ (n : Nat) (a : List Nat), 0 ≤ surv n a ∧ surv n a ≤ 1
  | 0, _ => by simp [surv]; decide
  | n + 1, a => by
    have hf := surv_bounds n
    simp only [surv]
    split
    · constructor <;> decide
    · rename_i hne
      have hpos : (0 : Rat) < (empties a).length := by
        have : 0 < (empties a).length := List.length_pos_iff.mpr hne
        exact_mod_cast this
      have hs := rsum_bounds ((empties a).map (fun j => 9/10 * best (surv n) (a.set j 2)
          + 1/10 * best (surv n) (a.set j 4))) (by
        intro x hx
        simp only [List.mem_map] at hx
        obtain ⟨j, _, rfl⟩ := hx
        have b2 := best_bounds (surv n) hf (a.set j 2)
        have b4 := best_bounds (surv n) hf (a.set j 4)
        constructor <;> grind)
      rw [List.length_map] at hs
      generalize rsum _ = S at hs ⊢
      generalize ((empties a).length : Rat) = L at hpos hs ⊢
      constructor
      · apply Classical.byContradiction; intro hn
        have h' : S / L < 0 := by grind
        have := (Rat.div_lt_iff hpos).mp h'
        grind
      · apply Classical.byContradiction; intro hn
        have h' : 1 < S / L := by grind
        have := (Rat.lt_div_iff hpos).mp h'
        grind

theorem mem_empties (a : List Nat) (j : Nat) (h : j ∈ empties a) : j < 16 ∧ a.getD j 1 = 0 := by
  simp [empties] at h
  exact ⟨h.1, by simpa using h.2⟩

theorem empties_ne (a : List Nat) (hl : a.length = 16) (h : 1 ≤ c0 a) : empties a ≠ [] := by
  have h0 : 0 ∈ a := by
    apply Classical.byContradiction
    intro hn
    have : c0 a = 0 := List.count_eq_zero.mpr hn
    omega
  obtain ⟨j, hj, e⟩ := List.getElem_of_mem h0
  intro he
  have hm : j ∈ empties a := by
    simp only [empties, List.mem_filter, List.mem_range]
    refine ⟨by omega, ?_⟩
    simp [List.getD_eq_getElem?_getD, List.getElem?_eq_getElem hj, e]
  rw [he] at hm
  simp at hm

/-- The cut of src/survive.rs is exact: after an afterstate with more than n empty cells, the survival over the next
n spawns is exactly 1. -/
theorem survive_cut : ∀ (n : Nat) (a : List Nat), a.length = 16 → n < c0 a → surv n a = 1
  | 0, _, _, _ => rfl
  | n + 1, a, hl, hn => by
    have hne := empties_ne a hl (by omega)
    -- after a spawn of a tile v on an empty cell j, some legal move has value 1
    have hspawn : ∀ j ∈ empties a, ∀ v, v ≠ 0 → best (surv n) (a.set j v) = 1 := by
      intro j hj v hv
      have hm := mem_empties a j hj
      have hc := c0_set a j v hm.2 hv
      have hls : (a.set j v).length = 16 := by simp [hl]
      have hle := c0_le_length a
      obtain ⟨d, hd, hmv⟩ := has_move (a.set j v) hls (by omega) (by omega)
      have hup := mv_c0 d (a.set j v) hls
      have hv1 := survive_cut n (mv d (a.set j v)) (mv_length d _ hls) (by omega)
      exact best_one (surv n) (surv_bounds n) _ d hd hmv hv1
    simp only [surv, hne, ite_false]
    rw [rsum_ones (empties a) _ (fun j hj => by
      rw [hspawn j hj 2 (by decide), hspawn j hj 4 (by decide)]; grind)]
    have hpos : (0 : Rat) < (empties a).length := by
      have : 0 < (empties a).length := List.length_pos_iff.mpr hne
      exact_mod_cast this
    grind

#print axioms survive_cut
#print axioms surv_bounds
#print axioms best_one
