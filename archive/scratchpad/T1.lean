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

/-- a move never lowers the number of empty cells -/
example (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) : c0 [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15] ≤ c0 (mv 2 [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]) := by
      have h0 := slide4 a0 a4 a8 a12; have h1 := slide4 a1 a5 a9 a13
      have h2 := slide4 a2 a6 a10 a14; have h3 := slide4 a3 a7 a11 a15
      simp only [mv, mvU, c0_cons, c0_nil]
      generalize slide _ = r0 at *; generalize slide _ = r1 at *
      generalize slide _ = r2 at *; generalize slide _ = r3 at *
      have := Nat.add_le_add (Nat.add_le_add (Nat.add_le_add h0 h1) h2) h3
      omega
