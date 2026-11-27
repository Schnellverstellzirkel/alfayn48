/-
Distillation of a search into the values (MATH.md Lemmas 72 to 74). Core Lean only.

The game tree of Leaves.lean: no chance, `leaf` is a board with no move, a subtree stands for the afterstate of the
move that leads to it. `look V` is the one-step backup of V (B1 in the journal). `pol V` is the total reward of the
1-ply player with the values V, `pol2 V` the total reward of the 2-ply player.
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

/-- Lemma 72. A student that holds the backup of the teacher on every afterstate plays at 1-ply exactly as the
teacher plays at 2-ply. -/
theorem distill_exact (V : T → Int) : ∀ t, pol (look V) t = pol2 V t
  | .leaf => rfl
  | .one r t => by simp [pol, pol2, distill_exact V t]
  | .two r1 t1 r2 t2 => by simp [pol, pol2, distill_exact V t1, distill_exact V t2]

/-- k sweeps of exact distillation. -/
def iter : Nat → (T → Int) → T → Int
  | 0, V => V
  | k + 1, V => look (iter k V)

def height : T → Nat
  | .leaf => 0
  | .one _ t => height t + 1
  | .two _ t1 _ t2 => max (height t1) (height t2) + 1

/-- After k sweeps the values are exact on every tree lower than k, whatever the start. -/
theorem iter_opt (V : T → Int) : ∀ k t, height t < k → iter k V t = opt t
  | 0, _, h => by omega
  | k + 1, .leaf, _ => rfl
  | k + 1, .one r t, h => by
      simp only [height] at h
      have := iter_opt V k t (by omega)
      simp only [iter, look, opt] at *; omega
  | k + 1, .two r1 t1 r2 t2, h => by
      simp only [height] at h
      have := iter_opt V k t1 (by omega)
      have := iter_opt V k t2 (by omega)
      simp only [iter, look, opt] at *; omega

/-- A 1-ply player whose values are exact below a tree is optimal on it. -/
theorem pol_exact (W : T → Int) : ∀ t, (∀ u, height u < height t → W u = opt u) → pol W t = opt t
  | .leaf, _ => rfl
  | .one r t, h => by
      have := pol_exact W t (fun u hu => h u (by simp only [height]; omega))
      simp only [pol, opt]; omega
  | .two r1 t1 r2 t2, h => by
      have e1 := pol_exact W t1 (fun u hu => h u (by simp only [height]; omega))
      have e2 := pol_exact W t2 (fun u hu => h u (by simp only [height]; omega))
      have w1 := h t1 (by simp only [height]; omega)
      have w2 := h t2 (by simp only [height]; omega)
      simp only [pol, opt]; split <;> omega

/-- So k sweeps make the 1-ply player optimal on every tree of height k or less. -/
theorem sweeps_optimal (V : T → Int) (k : Nat) (t : T) (h : height t ≤ k) : pol (iter k V) t = opt t :=
  pol_exact (iter k V) t (fun u hu => iter_opt V k u (by omega))

/-- `TDfix V t`: on the path of the 1-ply player from the afterstate t, the value of every afterstate is the reward
of the next move it takes plus the value of the next afterstate. This is the fixed point of TD(0) on that path. -/
def TDfix (V : T → Int) : T → Prop
  | .leaf => V .leaf = 0
  | .one r t => V (.one r t) = r + V t ∧ TDfix V t
  | .two r1 t1 r2 t2 =>
      if r1 + V t1 ≥ r2 + V t2 then V (.two r1 t1 r2 t2) = r1 + V t1 ∧ TDfix V t1
      else V (.two r1 t1 r2 t2) = r2 + V t2 ∧ TDfix V t2

/-- `Same V t`: on the same path, the backup of every afterstate equals its value. -/
def Same (V : T → Int) : T → Prop
  | .leaf => look V .leaf = V .leaf
  | .one r t => look V (.one r t) = V (.one r t) ∧ Same V t
  | .two r1 t1 r2 t2 =>
      look V (.two r1 t1 r2 t2) = V (.two r1 t1 r2 t2) ∧ (if r1 + V t1 ≥ r2 + V t2 then Same V t1 else Same V t2)

/-- Lemma 73. At the fixed point of TD the backup of an afterstate of the path is its value. A student that is
fitted to the backup of the teacher on the afterstates the teacher takes is the teacher. -/
theorem onpath_noop (V : T → Int) : ∀ t, TDfix V t → Same V t
  | .leaf, h => by simp only [TDfix] at h; simp only [Same, look]; omega
  | .one r t, h => by
      simp only [TDfix] at h
      exact ⟨by simp only [look]; omega, onpath_noop V t h.2⟩
  | .two r1 t1 r2 t2, h => by
      simp only [TDfix] at h
      simp only [Same, look]
      split
      · rename_i c; simp only [c, ite_true] at h
        exact ⟨by omega, onpath_noop V t1 h.2⟩
      · rename_i c; simp only [c, ite_false] at h
        exact ⟨by omega, onpath_noop V t2 h.2⟩

/-- At that fixed point the value of an afterstate of the path is what the 1-ply player makes from it. -/
theorem tdfix_pol (V : T → Int) : ∀ t, TDfix V t → V t = pol V t
  | .leaf, h => by simp only [TDfix] at h; simp only [pol]; omega
  | .one r t, h => by
      simp only [TDfix] at h
      have := tdfix_pol V t h.2
      simp only [pol]; omega
  | .two r1 t1 r2 t2, h => by
      simp only [TDfix] at h
      simp only [pol]
      split
      · rename_i c; simp only [c, ite_true] at h
        have := tdfix_pol V t1 h.2; omega
      · rename_i c; simp only [c, ite_false] at h
        have := tdfix_pol V t2 h.2; omega

/-! Lemma 74: a weight w that every learner shares. Each of the learners computes its error from the same old w and
all of them add rate * error to w. -/

/-- Regression on targets: learner i wants w = c_i. One round moves w by rate * (sum of the c_i - n w). -/
theorem reg_round (rate w : Int) : ∀ c : List Int, (c.map (fun x => rate * (x - w))).sum = rate * (c.sum - c.length * w)
  | [] => by simp
  | x :: c => by
      simp only [List.map_cons, List.sum_cons, List.length_cons, reg_round rate w c]
      grind

/-- So the distance of n w to the sum of the targets is multiplied by 1 - rate n in every round. -/
theorem reg_gain (rate w : Int) (c : List Int) :
    c.length * (w + (c.map (fun x => rate * (x - w))).sum) - c.sum = (1 - rate * c.length) * (c.length * w - c.sum) := by
  rw [reg_round]; grind

/-- TD: learner i has the error r + (v' + w) - (v + w). It does not depend on w, so a round moves w by an amount
that does not depend on w. The gain along the shared weight is 0 for any number of learners. -/
theorem td_round (rate w : Int) (c : List (Int × Int × Int)) :
    (c.map (fun x => rate * (x.1 + (x.2.1 + w) - (x.2.2 + w)))).sum = (c.map (fun x => rate * (x.1 + x.2.1 - x.2.2))).sum := by
  congr 1; apply List.map_congr_left; intro x _; congr 1; omega

/-- With rate * n = 3 the regression error doubles in size and changes sign in every round. -/
example : (1 - 3 : Int) * 7 = -14 := by decide
