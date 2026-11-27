/-
What the 1-ply player reads, what a search reads, and the average of networks (MATH.md Lemmas 76, 77 and 79).
Core Lean only. The tree is the one of Distill.lean: no chance, `leaf` is a board with no move, a subtree stands for
the afterstate of the move that leads to it.
-/
inductive T where
  | leaf : T
  | one : Int → T → T
  | two : Int → T → Int → T → T
  deriving DecidableEq

def opt : T → Int
  | .leaf => 0
  | .one r t => r + opt t
  | .two r1 t1 r2 t2 => max (r1 + opt t1) (r2 + opt t2)

def look (V : T → Int) : T → Int
  | .leaf => 0
  | .one r t => r + V t
  | .two r1 t1 r2 t2 => max (r1 + V t1) (r2 + V t2)

def pol (V : T → Int) : T → Int
  | .leaf => 0
  | .one r t => r + pol V t
  | .two r1 t1 r2 t2 => if r1 + V t1 ≥ r2 + V t2 then r1 + pol V t1 else r2 + pol V t2

def pol2 (V : T → Int) : T → Int
  | .leaf => 0
  | .one r t => r + pol2 V t
  | .two r1 t1 r2 t2 => if r1 + look V t1 ≥ r2 + look V t2 then r1 + pol2 V t1 else r2 + pol2 V t2

def TDfix (V : T → Int) : T → Prop
  | .leaf => V .leaf = 0
  | .one r t => V (.one r t) = r + V t ∧ TDfix V t
  | .two r1 t1 r2 t2 =>
      if r1 + V t1 ≥ r2 + V t2 then V (.two r1 t1 r2 t2) = r1 + V t1 ∧ TDfix V t1
      else V (.two r1 t1 r2 t2) = r2 + V t2 ∧ TDfix V t2

/-- `Lower V W t`: along the path of the 1-ply player with the values V, W equals V on the afterstate it takes and
W is at most V on the afterstate it rejects. Nothing is asked of W anywhere else. -/
def Lower (V W : T → Int) : T → Prop
  | .leaf => True
  | .one _ t => Lower V W t
  | .two r1 t1 r2 t2 =>
      if r1 + V t1 ≥ r2 + V t2 then W t1 = V t1 ∧ W t2 ≤ V t2 ∧ Lower V W t1
      else W t2 = V t2 ∧ W t1 ≤ V t1 ∧ Lower V W t2

/-- Lemma 76. Lowering the values of rejected afterstates, and changing any value the 1-ply player does not read,
leaves the game of the 1-ply player unchanged. -/
theorem lower_same (V W : T → Int) : ∀ t, Lower V W t → pol W t = pol V t
  | .leaf, _ => rfl
  | .one r t, h => by
      simp only [Lower] at h
      have := lower_same V W t h
      simp only [pol]; omega
  | .two r1 t1 r2 t2, h => by
      simp only [Lower] at h
      simp only [pol]
      by_cases c : r1 + V t1 ≥ r2 + V t2
      · simp only [c, ite_true] at h
        have c' : r1 + W t1 ≥ r2 + W t2 := by omega
        simp only [c, c', ite_true]
        have := lower_same V W t1 h.2.2; omega
      · simp only [c, ite_false] at h
        have c' : ¬ (r1 + W t1 ≥ r2 + W t2) := by omega
        simp only [c, c', ite_false]
        have := lower_same V W t2 h.2.2; omega

/-! Lemma 77: a search reads values two steps off the path, which the fixed point of TD does not constrain. -/
def A : T := .one 5 .leaf
def C : T := .one 1 .leaf
def D : T := .one 2 .leaf
def B : T := .two 0 C 0 D
def t0 : T := .two 0 A 0 B

/-- Exact on the path of the 1-ply player (t0, A, leaf). B is worth 2 and holds 3. C is worth 1 and holds an
optimistic 100: the 1-ply player never reads C. -/
def V0 (u : T) : Int := if u = t0 then 5 else if u = A then 5 else if u = B then 3 else if u = C then 100 else 0

/-- The same values with the optimistic one replaced by 0. -/
def W0 (u : T) : Int := if u = C then 0 else V0 u

/-- The values are a fixed point of TD, the 1-ply player is optimal, and the 2-ply player with the same values is
worse than the 1-ply player. -/
theorem search_misled : TDfix V0 t0 ∧ pol V0 t0 = opt t0 ∧ pol2 V0 t0 < pol V0 t0 := by
  refine ⟨?_, by decide, by decide⟩
  simp only [t0, A, B, C, D, TDfix]; decide

/-- Replacing the optimistic value by a low one leaves the 1-ply player unchanged and makes the 2-ply player optimal. -/
theorem pess_repairs : Lower V0 W0 t0 ∧ pol W0 t0 = pol V0 t0 ∧ pol2 W0 t0 = opt t0 := by
  refine ⟨?_, by decide, by decide⟩
  simp only [t0, A, B, C, D, Lower]; decide

/-! Lemma 79: the average of K networks. The errors of the K networks at one weight (or at one board, the value is
linear in the weights) are the list c, around the same point. -/
def sq (c : List Int) : Int := (c.map (fun e => e * e)).sum

theorem dev_sum (x : Int) : ∀ c : List Int,
    (c.map (fun e => (x - e) * (x - e))).sum = c.length * (x * x) - 2 * x * c.sum + sq c
  | [] => by simp [sq]
  | e :: c => by
      have := dev_sum x c
      simp only [List.map_cons, List.sum_cons, List.length_cons, sq] at *
      grind

theorem dev_nonneg (x : Int) : ∀ c : List Int, 0 ≤ (c.map (fun e => (x - e) * (x - e))).sum
  | [] => by simp
  | e :: c => by
      have := dev_nonneg x c
      have : 0 ≤ (x - e) * (x - e) := by
        rcases Int.le_total 0 (x - e) with h | h
        · exact Int.mul_nonneg h h
        · exact Int.mul_nonneg_of_nonpos_of_nonpos h h
      simp only [List.map_cons, List.sum_cons]; omega

/-- The squared error of the sum is at most K times the sum of the squared errors: the squared error of the average
is at most the mean squared error of the K networks. Averaging never loses. -/
theorem avg_err : ∀ c : List Int, c.sum * c.sum ≤ c.length * sq c
  | [] => by simp [sq]
  | x :: c => by
      have h1 := avg_err c
      have h2 := dev_sum x c
      have h3 := dev_nonneg x c
      simp only [List.sum_cons, List.length_cons, sq, List.map_cons] at *
      grind

/-- Two networks with uncorrelated errors: the squared error of the sum is the sum of the squared errors, so the
squared error of the average is half the mean squared error. K uncorrelated networks give 1/K. -/
theorem avg2_uncorr (a b : Int) (h : a * b = 0) : (a + b) * (a + b) = a * a + b * b := by grind
