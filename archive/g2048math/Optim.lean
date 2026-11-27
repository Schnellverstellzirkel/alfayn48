/-
Optimism and greedy play (MATH.md Lemmas 59 to 61). Core Lean only.

A game without chance, as a tree: `leaf` is a board with no move, `one r t` has one move with reward r,
`two r1 t1 r2 t2` has two moves. A subtree stands for the afterstate of the move that leads to it.
`opt` is the best total reward. `V` is any value estimate of the afterstates. `pol V` is the total reward of
greedy play by r + V (the first move wins ties).
-/
inductive T where
  | leaf : T
  | one : Int → T → T
  | two : Int → T → Int → T → T

def opt : T → Int
  | .leaf => 0
  | .one r t => r + opt t
  | .two r1 t1 r2 t2 => max (r1 + opt t1) (r2 + opt t2)

def pol (V : T → Int) : T → Int
  | .leaf => 0
  | .one r t => r + pol V t
  | .two r1 t1 r2 t2 => if r1 + V t1 ≥ r2 + V t2 then r1 + pol V t1 else r2 + pol V t2

/-- Greedy play never beats the best play. -/
theorem pol_le_opt (V : T → Int) : ∀ t, pol V t ≤ opt t
  | .leaf => by simp [pol, opt]
  | .one r t => by have := pol_le_opt V t; simp [pol, opt]; omega
  | .two r1 t1 r2 t2 => by
      have h1 := pol_le_opt V t1; have h2 := pol_le_opt V t2
      simp only [pol, opt]; split <;> omega

/-- `OK V t`: along the greedy path from t, the value of the taken afterstate is the reward greedy play really
makes from it (what TD(0) converges to on visited afterstates), and the value of every rejected afterstate is
at least its best total reward (optimism). Nothing is asked of V anywhere else. -/
def OK (V : T → Int) : T → Prop
  | .leaf => True
  | .one _ t => OK V t
  | .two r1 t1 r2 t2 =>
      if r1 + V t1 ≥ r2 + V t2 then V t1 = pol V t1 ∧ OK V t1 ∧ V t2 ≥ opt t2
      else V t2 = pol V t2 ∧ OK V t2 ∧ V t1 ≥ opt t1

/-- Lemma 60. Exact values on the greedy path and optimistic values on the rejected moves make greedy play optimal. -/
theorem optimism (V : T → Int) : ∀ t, OK V t → pol V t = opt t
  | .leaf, _ => by simp [pol, opt]
  | .one r t, h => by have := optimism V t h; simp [pol, opt]; omega
  | .two r1 t1 r2 t2, h => by
      simp only [OK] at h
      simp only [pol, opt]
      split
      · rename_i c; simp only [c, ite_true] at h
        have e := optimism V t1 h.2.1
        have := h.1; have := h.2.2; omega
      · rename_i c; simp only [c, ite_false] at h
        have e := optimism V t2 h.2.1
        have := h.1; have := h.2.2; omega

/-- `Cons V t`: the same as `OK` without the optimism. The values are exact on the greedy path only. -/
def Cons (V : T → Int) : T → Prop
  | .leaf => True
  | .one _ t => Cons V t
  | .two r1 t1 r2 t2 =>
      if r1 + V t1 ≥ r2 + V t2 then V t1 = pol V t1 ∧ Cons V t1 else V t2 = pol V t2 ∧ Cons V t2

/-- The loss of greedy play at one board is at most the amount by which V is below the best total reward on the
rejected move, when the play is optimal below. One-step form of Lemma 61. -/
theorem hole_bound (V : T → Int) (r1 r2 : Int) (t1 t2 : T)
    (c : r1 + V t1 ≥ r2 + V t2) (e : V t1 = pol V t1) (o : pol V t1 = opt t1) :
    opt (.two r1 t1 r2 t2) - pol V (.two r1 t1 r2 t2) ≤ max 0 (opt t2 - V t2) := by
  simp only [pol, opt, c, ite_true]; omega

/-- Lemma 59. Exact values on the greedy path do not make greedy play optimal: the value of a rejected move can sit
below its true value for ever, because plain TD never updates it. Here the left move pays 1, the right move pays 2,
V is exact on the left afterstate and 0 on the right one. Greedy play takes the left move and V is consistent. -/
def trapT : T := .two 0 (.one 1 .leaf) 0 (.one 2 .leaf)
def trapV : T → Int
  | .one 1 .leaf => 1
  | _ => 0
theorem trap : Cons trapV trapT ∧ pol trapV trapT = 1 ∧ opt trapT = 2 := by
  refine ⟨?_, ?_, ?_⟩
  · simp [Cons, trapT, trapV, pol]
  · simp [trapT, trapV, pol]
  · simp [trapT, opt]; decide

/-- The holes on the greedy path: at every board with two moves, the amount by which V is below the best total
reward of the rejected move (0 if V is not below), summed along the greedy path. -/
def holes (V : T → Int) : T → Int
  | .leaf => 0
  | .one _ t => holes V t
  | .two r1 t1 r2 t2 =>
      if r1 + V t1 ≥ r2 + V t2 then max 0 (opt t2 - V t2) + holes V t1 else max 0 (opt t1 - V t1) + holes V t2

/-- Lemma 61. With exact values on the greedy path, greedy play loses at most the sum of the holes on its path. -/
theorem loss_le_holes (V : T → Int) : ∀ t, Cons V t → opt t - pol V t ≤ holes V t
  | .leaf, _ => by simp [pol, opt, holes]
  | .one r t, h => by have := loss_le_holes V t h; simp only [pol, opt, holes]; omega
  | .two r1 t1 r2 t2, h => by
      simp only [Cons] at h
      simp only [pol, opt, holes]
      split
      · rename_i c; simp only [c, ite_true] at h
        have := loss_le_holes V t1 h.2; have := pol_le_opt V t1; have := h.1; omega
      · rename_i c; simp only [c, ite_false] at h
        have := loss_le_holes V t2 h.2; have := pol_le_opt V t2; have := h.1; omega
