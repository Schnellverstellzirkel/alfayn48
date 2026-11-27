/-
A search player and the leaves it never visits (MATH.md Lemmas 67 and 68). Core Lean only.

The game tree of Optim.lean: no chance, `leaf` is a board with no move, a subtree stands for the afterstate of the
move that leads to it. `look V t` is the one-step backup of the afterstate t (B1 in the journal): the best reward +
V after one more move. The 1-ply player `pol` scores a move by r + V. The 2-ply player `pol2` scores it by r + look V.
-/
inductive T where
  | leaf : T
  | one : Int → T → T
  | two : Int → T → Int → T → T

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

theorem pol2_le_opt (V : T → Int) : ∀ t, pol2 V t ≤ opt t
  | .leaf => by simp [pol2, opt]
  | .one r t => by have := pol2_le_opt V t; simp [pol2, opt]; omega
  | .two r1 t1 r2 t2 => by
      have h1 := pol2_le_opt V t1; have h2 := pol2_le_opt V t2
      simp only [pol2, opt]; split <;> omega

/-- The backup of optimistic values is optimistic, the backup of pessimistic values is pessimistic. -/
theorem look_ge (V : T → Int) (h : ∀ t, V t ≥ opt t) : ∀ t, look V t ≥ opt t
  | .leaf => by simp [look, opt]
  | .one r t => by have := h t; simp only [look, opt]; omega
  | .two r1 t1 r2 t2 => by have := h t1; have := h t2; simp only [look, opt]; omega

/-- `OK2 V t`: along the path of the 2-ply player, the backup of the taken afterstate is not above its best total
reward, and the backup of the rejected afterstate is not below its best total reward. -/
def OK2 (V : T → Int) : T → Prop
  | .leaf => True
  | .one _ t => OK2 V t
  | .two r1 t1 r2 t2 =>
      if r1 + look V t1 ≥ r2 + look V t2 then look V t1 ≤ opt t1 ∧ OK2 V t1 ∧ look V t2 ≥ opt t2
      else look V t2 ≤ opt t2 ∧ OK2 V t2 ∧ look V t1 ≥ opt t1

/-- Lemma 67. Under `OK2` the 2-ply player is optimal. -/
theorem optimism2 (V : T → Int) : ∀ t, OK2 V t → pol2 V t = opt t
  | .leaf, _ => by simp [pol2, opt]
  | .one r t, h => by have := optimism2 V t h; simp [pol2, opt]; omega
  | .two r1 t1 r2 t2, h => by
      simp only [OK2] at h
      simp only [pol2, opt]
      split
      · rename_i c; simp only [c, ite_true] at h
        have e := optimism2 V t1 h.2.1
        have := h.1; have := h.2.2; omega
      · rename_i c; simp only [c, ite_false] at h
        have e := optimism2 V t2 h.2.1
        have := h.1; have := h.2.2; omega

/-- The taken backup is not an overestimate when no value under the taken afterstate is an overestimate. -/
theorem look_le (V : T → Int) : ∀ t, (∀ u, V u ≤ opt u) → look V t ≤ opt t
  | .leaf, _ => by simp [look, opt]
  | .one r t, h => by have := h t; simp only [look, opt]; omega
  | .two r1 t1 r2 t2, h => by have := h t1; have := h t2; simp only [look, opt]; omega

/-! Lemma 68: the example. The first move goes to A or to B. B pays 5 and ends. From A the moves go to A1 (pays 0
and ends) or A2 (pays 3 and ends). V is the real value everywhere except on A1, where it says 10. -/
def A1 : T := .one 0 .leaf
def A2 : T := .one 3 .leaf
def A : T := .two 0 A1 0 A2
def B : T := .one 5 .leaf
def ex : T := .two 0 A 0 B

def V : T → Int
  | .leaf => 0
  | .one r _ => if r = 0 then 10 else r
  | .two _ _ _ _ => 3

/-- V is optimistic on every afterstate of the example. -/
theorem ex_optimistic : V A1 ≥ opt A1 ∧ V A2 ≥ opt A2 ∧ V A ≥ opt A ∧ V B ≥ opt B := by decide
/-- The 2-ply player goes to A (it sees 10 behind it), then to A2 (it now sees that A1 pays 0). It makes 3 of 5. -/
theorem ex_pol2 : pol2 V ex = 3 ∧ opt ex = 5 := by decide
/-- V is exact on the path of the 2-ply player: the afterstates A and A2 hold what the player really makes. -/
theorem ex_exact : V A = pol2 V A ∧ V A2 = pol2 V A2 := by decide
/-- No TD update on that path changes V. Target B (reward + V of the next taken afterstate): V A = 0 + V A2 and
V A2 = 3 + V leaf. Target A (the search value of the next board): V A = max (0 + look V A1) (0 + look V A2). -/
theorem ex_td_fixed : V A = 0 + V A2 ∧ V A2 = 3 + V .leaf ∧ V A = max (0 + look V A1) (0 + look V A2) := by decide
/-- The 1-ply player with the same V takes B and is optimal. -/
theorem ex_pol1 : pol V ex = 5 := by decide
