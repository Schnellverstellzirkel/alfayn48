/-! Roll.lean: the rollout player is one step of policy improvement, and k steps are exact for k decisions.
    Core Lean only. A game is a finite tree: leaves with a payoff, chance nodes with weights, choice nodes.
    The base player takes child 0 at every choice node. -/

inductive G where
  | leaf (v : Int) : G
  | chance (n : Nat) (w : Fin n → Nat) (kids : Fin n → G) : G
  | choice (n : Nat) (kids : Fin (n + 1) → G) : G

def sumF : (n : Nat) → (Fin n → Int) → Int
  | 0, _ => 0
  | n + 1, f => f 0 + sumF n (fun i => f i.succ)

theorem sumF_mono : ∀ (n : Nat) (f g : Fin n → Int), (∀ i, f i ≤ g i) → sumF n f ≤ sumF n g
  | 0, _, _, _ => Int.le_refl 0
  | n + 1, _, _, h => Int.add_le_add (h 0) (sumF_mono n _ _ (fun i => h i.succ))

/-- index of the first largest entry -/
def best : (n : Nat) → (Fin (n + 1) → Int) → Fin (n + 1)
  | 0, _ => 0
  | n + 1, f => if f (best n (fun i => f i.succ)).succ ≤ f 0 then 0 else (best n (fun i => f i.succ)).succ

theorem best_ge : ∀ (n : Nat) (f : Fin (n + 1) → Int) (i : Fin (n + 1)), f i ≤ f (best n f)
  | 0, f, i => by
      have h : i = 0 := Fin.fin_one_eq_zero i
      subst h; exact Int.le_refl _
  | n + 1, f, i => by
      have ih := best_ge n (fun i => f i.succ)
      simp only [best]
      split
      · rename_i h
        induction i using Fin.cases with
        | zero => exact Int.le_refl _
        | succ k => exact Int.le_trans (ih k) h
      · rename_i h
        induction i using Fin.cases with
        | zero => omega
        | succ k => exact ih k

/-- value of the base player: child 0 at every choice -/
def vbase : G → Int
  | .leaf v => v
  | .chance n w kids => sumF n (fun i => (w i : Int) * vbase (kids i))
  | .choice _ kids => vbase (kids 0)

/-- value of the player that picks, at every choice, the child that `sel` names from the base values of the children -/
def vsel (sel : (n : Nat) → (Fin (n + 1) → Int) → Fin (n + 1)) : G → Int
  | .leaf v => v
  | .chance n w kids => sumF n (fun i => (w i : Int) * vsel sel (kids i))
  | .choice n kids => vsel sel (kids (sel n (fun i => vbase (kids i))))

/-- best play -/
def vopt : G → Int
  | .leaf v => v
  | .chance n w kids => sumF n (fun i => (w i : Int) * vopt (kids i))
  | .choice n kids => vopt (kids (best n (fun i => vopt (kids i))))

/-- Policy improvement. A player that only ever leaves the base move for a move whose base value is at least as
    high is at least as good as the base player, from every position. -/
theorem improve_sel (sel : (n : Nat) → (Fin (n + 1) → Int) → Fin (n + 1))
    (hs : ∀ (n : Nat) (f : Fin (n + 1) → Int), f 0 ≤ f (sel n f)) : ∀ g, vbase g ≤ vsel sel g := by
  intro g
  induction g with
  | leaf v => exact Int.le_refl _
  | chance n w kids ih =>
      simp only [vbase, vsel]
      exact sumF_mono _ _ _ (fun i => Int.mul_le_mul_of_nonneg_left (ih i) (Int.natCast_nonneg _))
  | choice n kids ih =>
      simp only [vbase, vsel]
      exact Int.le_trans (hs n (fun i => vbase (kids i))) (ih _)

/-- The rollout player (the move with the best base value) is at least as good as the base player. -/
theorem improve : ∀ g, vbase g ≤ vsel best g :=
  improve_sel best (fun n f => best_ge n f 0)

/-- At a choice, the rollout player is at least as good as any first move followed by the base player. -/
theorem rollout_ge_all (n : Nat) (kids : Fin (n + 1) → G) (i : Fin (n + 1)) :
    vbase (kids i) ≤ vsel best (.choice n kids) := by
  simp only [vsel]
  exact Int.le_trans (best_ge n (fun i => vbase (kids i)) i) (improve _)

/-- The gain at the root is at least the base-value gap of the chosen move. -/
theorem improve_gap (n : Nat) (kids : Fin (n + 1) → G) (i : Fin (n + 1)) :
    vbase (kids i) - vbase (.choice n kids) ≤ vsel best (.choice n kids) - vbase (.choice n kids) := by
  have := rollout_ge_all n kids i
  omega

/-- the rule with a threshold: leave the base move only for a gain of d or more -/
def thr (d : Int) (n : Nat) (f : Fin (n + 1) → Int) : Fin (n + 1) :=
  if f 0 + d ≤ f (best n f) then best n f else 0

theorem thr_ok (d : Int) (hd : 0 ≤ d) (n : Nat) (f : Fin (n + 1) → Int) : f 0 ≤ f (thr d n f) := by
  unfold thr
  split
  · rename_i h; omega
  · exact Int.le_refl _

/-- The rollout player with a threshold is still at least as good as the base player. -/
theorem improve_thr (d : Int) (hd : 0 ≤ d) : ∀ g, vbase g ≤ vsel (thr d) g :=
  improve_sel (thr d) (thr_ok d hd)

/-- No selector player beats best play. -/
theorem vsel_le_opt (sel : (n : Nat) → (Fin (n + 1) → Int) → Fin (n + 1)) : ∀ g, vsel sel g ≤ vopt g := by
  intro g
  induction g with
  | leaf v => exact Int.le_refl _
  | chance n w kids ih =>
      simp only [vsel, vopt]
      exact sumF_mono _ _ _ (fun i => Int.mul_le_mul_of_nonneg_left (ih i) (Int.natCast_nonneg _))
  | choice n kids ih =>
      simp only [vsel, vopt]
      exact Int.le_trans (ih _) (best_ge n (fun i => vopt (kids i)) _)

/-- one more step of improvement on a player with values v: pick the child with the best v, at every choice -/
def step (v : G → Int) : G → Int
  | .leaf x => x
  | .chance n w kids => sumF n (fun i => (w i : Int) * step v (kids i))
  | .choice n kids => step v (kids (best n (fun i => v (kids i))))

def iter : Nat → G → Int
  | 0 => vbase
  | k + 1 => step (iter k)

/-- at most k choice nodes on every path -/
def hle : G → Nat → Prop
  | .leaf _, _ => True
  | .chance _ _ kids, k => ∀ i, hle (kids i) k
  | .choice _ kids, k => ∃ j, k = j + 1 ∧ ∀ i, hle (kids i) j

theorem hle_mono : ∀ g k, hle g k → hle g (k + 1) := by
  intro g
  induction g with
  | leaf v => intro k _; trivial
  | chance n w kids ih => intro k h i; exact ih i k (h i)
  | choice n kids ih =>
      intro k h
      obtain ⟨j, hj, hk⟩ := h
      exact ⟨j + 1, by omega, fun i => ih i j (hk i)⟩

theorem step_opt (v : G → Int) (k : Nat) (hv : ∀ g, hle g k → v g = vopt g) :
    ∀ g, hle g (k + 1) → step v g = vopt g := by
  intro g
  induction g with
  | leaf x => intro _; rfl
  | chance n w kids ih =>
      intro h
      simp only [step, vopt]
      have e : (fun i => (w i : Int) * step v (kids i)) = (fun i => (w i : Int) * vopt (kids i)) :=
        funext (fun i => by rw [ih i (h i)])
      rw [e]
  | choice n kids ih =>
      intro h
      obtain ⟨j, hj, hk⟩ := h
      have hjk : j = k := by omega
      subst hjk
      simp only [step, vopt]
      have e : (fun i => v (kids i)) = (fun i => vopt (kids i)) := funext (fun i => hv _ (hk i))
      rw [e]
      exact ih _ (hle_mono _ _ (hk _))

theorem base_opt : ∀ g, hle g 0 → vbase g = vopt g := by
  intro g
  induction g with
  | leaf x => intro _; rfl
  | chance n w kids ih =>
      intro h
      simp only [vbase, vopt]
      have e : (fun i => (w i : Int) * vbase (kids i)) = (fun i => (w i : Int) * vopt (kids i)) :=
        funext (fun i => by rw [ih i (h i)])
      rw [e]
  | choice n kids ih =>
      intro h
      obtain ⟨j, hj, _⟩ := h
      omega

/-- k steps of improvement give best play in every position with at most k choices left on every path. -/
theorem iter_opt : ∀ k g, hle g k → iter k g = vopt g
  | 0 => base_opt
  | k + 1 => step_opt (iter k) k (iter_opt k)

/-- one step of improvement on the base player is the rollout player -/
theorem iter_one : ∀ g, iter 1 g = vsel best g := by
  intro g
  induction g with
  | leaf x => rfl
  | chance n w kids ih =>
      simp only [iter, step, vsel]
      have e : (fun i => (w i : Int) * step vbase (kids i)) = (fun i => (w i : Int) * vsel best (kids i)) :=
        funext (fun i => by have := ih i; simp only [iter] at this; rw [this])
      rw [e]
  | choice n kids ih =>
      simp only [iter, step, vsel]
      have := ih (best n (fun i => vbase (kids i)))
      simp only [iter] at this
      exact this

/-- The rollout player plays the last decision of every game exactly. -/
theorem rollout_last_exact (g : G) (h : hle g 1) : vsel best g = vopt g := by
  rw [← iter_one]; exact iter_opt 1 g h

/-- An example where the rollout player is strictly better than the base player and strictly below best play:
    two decisions in a row. Base takes child 0 twice (0). The rollout player sees only the base values of the
    first moves: (0 after move 0) and (1 after move 1), and takes 1. Best play is 5 (move 0, then move 1). -/
def ex : G := .choice 1 (fun i => if i = 0 then .choice 1 (fun j => if j = 0 then .leaf 0 else .leaf 5) else .leaf 1)
theorem ex_values : vbase ex = 0 ∧ vsel best ex = 1 ∧ vopt ex = 5 := by decide
