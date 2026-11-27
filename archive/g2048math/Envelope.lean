import Cert

/-! Envelope.lean: what the solution of a stored set of states (an "envelope") says about the full game.

Check with `lean -o Cert.olean Cert.lean` once, then `LEAN_PATH=. lean Envelope.lean`.

`G.restrict E` is the game G in which a state outside E is lost: it is not a goal and it has no legal move.
`VE G E` is its value: the value of the exact solution inside E with every state outside E worth 0.
`G.escape E π` follows the policy π and wins when the play is at a state outside E.
`L G E π` is its value: the probability that the play under π leaves E before the game ends.

Main theorems.
`VE_le_V`: VE G E ≤ V G.
`VE_mono`: E ⊆ E' gives VE G E ≤ VE G E'.
`Vpi_le_VE_add_L`: Vpi G π ≤ VE G E + L G E π, and `V_le_VE_add_L` for a policy with Vpi G π = V G.
`VE_le_Vpi`: a policy that plays inside E a move that attains VE wins at least VE, whatever it plays outside E.
The versions with natural-number tables are at the end. Core Lean only. -/

namespace Cert

variable {S : Type}

/-! ## Small facts -/

/-- the maximum of a list that is not empty is one of its elements -/
theorem lmax_mem : ∀ (l : List Rat), l ≠ [] → lmax l ∈ l
  | [], h => absurd rfl h
  | [a], _ => by simp [lmax]
  | a :: b :: t, _ => by
    have ih := lmax_mem (b :: t) (by simp)
    simp only [lmax, Rat.max_def]
    split
    · exact List.mem_cons_of_mem _ ih
    · exact List.mem_cons_self ..

/-- At a state that is not a goal, the value is 0 or some legal move attains it. -/
theorem V_attain (G : Game S) (s : S) (hg : G.goal s = false) :
    V G s ≤ 0 ∨ ∃ m, m ∈ G.moves s ∧ V G s * (tw m : Rat) ≤ wsum (V G) m := by
  rw [V_not_goal G s hg]
  cases hm : G.moves s with
  | nil => left; exact Rat.le_refl
  | cons a t =>
    right
    have hmem := lmax_mem (((a :: t)).map fun m => wsum (V G) m / (tw m : Rat)) (by simp)
    obtain ⟨m, hm', e⟩ := List.mem_map.mp hmem
    refine ⟨m, hm', ?_⟩
    have hW : (0 : Rat) < (tw m : Rat) := twR_pos G (by rw [hm]; exact hm')
    rw [← e, Rat.div_mul_cancel (Rat.ne_of_lt hW).symm]
    exact Rat.le_refl

/-- the weighted sum of a sum of two tables -/
theorem wsum_add (u v : S → Rat) : ∀ (m : List (Nat × S)), wsum (fun s => u s + v s) m = wsum u m + wsum v m
  | [] => by simp only [wsum]; exact (Rat.add_zero 0).symm
  | (w, s) :: t => by
    simp only [wsum]
    rw [wsum_add u v t, Rat.mul_add]
    simp only [Rat.add_assoc]
    rw [Rat.add_left_comm ((w : Rat) * v s)]

/-! ## The restricted game -/

/-- The game G in which every state outside E is lost: it is not a goal and it has no legal move. A state inside E
keeps its goal flag and its moves. -/
def Game.restrict (G : Game S) (E : S → Bool) : Game S where
  rk := G.rk
  goal s := E s && G.goal s
  moves s := if E s = true then G.moves s else []
  wpos s m hm := by
    cases hE : E s <;> simp [hE] at hm
    exact G.wpos s m hm
  desc s m hm := by
    cases hE : E s <;> simp [hE] at hm
    exact G.desc s m hm

/-- the value of the exact solution inside E, with every state outside E worth 0 -/
def VE (G : Game S) (E : S → Bool) (s : S) : Rat := V (G.restrict E) s

theorem restrict_moves_in (G : Game S) (E : S → Bool) (s : S) (hE : E s = true) :
    (G.restrict E).moves s = G.moves s := by
  simp [Game.restrict, hE]

theorem restrict_moves_out (G : Game S) (E : S → Bool) (s : S) (hE : E s = false) :
    (G.restrict E).moves s = [] := by
  simp [Game.restrict, hE]

theorem restrict_goal (G : Game S) (E : S → Bool) (s : S) : (G.restrict E).goal s = (E s && G.goal s) := rfl

/-- The equation of VE: 0 outside E. Inside E it is 1 at a goal state, else the maximum over the legal moves of the
weighted mean of VE over the successors. -/
theorem VE_eq (G : Game S) (E : S → Bool) (s : S) :
    VE G E s = if E s then (if G.goal s then 1 else lmax ((G.moves s).map fun m => wsum (VE G E) m / (tw m : Rat)))
      else 0 := by
  show V (G.restrict E) s = _
  rw [V_eq, restrict_goal]
  cases hE : E s with
  | false => rw [restrict_moves_out G E s hE]; rfl
  | true => rw [restrict_moves_in G E s hE]; rfl

theorem VE_out (G : Game S) (E : S → Bool) (s : S) (hE : E s = false) : VE G E s = 0 := by
  rw [VE_eq, hE]; rfl

theorem VE_goal (G : Game S) (E : S → Bool) (s : S) (hE : E s = true) (hg : G.goal s = true) : VE G E s = 1 := by
  rw [VE_eq, hE, hg]; rfl

theorem VE_nonneg (G : Game S) (E : S → Bool) (s : S) : 0 ≤ VE G E s := V_nonneg (G.restrict E) s

theorem VE_le_one (G : Game S) (E : S → Bool) (s : S) : VE G E s ≤ 1 := V_le_one (G.restrict E) s

/-- inside E, at a state that is not a goal, VE is at least the mean of every legal move -/
theorem mean_le_VE (G : Game S) (E : S → Bool) (s : S) (hE : E s = true) (hg : G.goal s = false)
    (m : List (Nat × S)) (hm : m ∈ G.moves s) : wsum (VE G E) m / (tw m : Rat) ≤ VE G E s :=
  mean_le_V (G.restrict E) s (by rw [restrict_goal, hE, hg]; rfl) m (by rw [restrict_moves_in G E s hE]; exact hm)

/-- The three cases of VE at a state: it is 0, or the state is a goal inside E, or the state is inside E, is not a
goal, and some legal move of G attains VE. -/
theorem VE_cases (G : Game S) (E : S → Bool) (s : S) :
    VE G E s ≤ 0 ∨ (E s = true ∧ G.goal s = true ∧ VE G E s ≤ 1) ∨
      (E s = true ∧ G.goal s = false ∧ ∃ m, m ∈ G.moves s ∧ VE G E s * (tw m : Rat) ≤ wsum (VE G E) m) := by
  cases hE : E s with
  | false => left; rw [VE_out G E s hE]; exact Rat.le_refl
  | true =>
    cases hg : G.goal s with
    | true => right; left; exact ⟨rfl, rfl, VE_le_one G E s⟩
    | false =>
      rcases V_attain (G.restrict E) s (by rw [restrict_goal, hE, hg]; rfl) with h | ⟨m, hm, h⟩
      · left; exact h
      · right; right
        rw [restrict_moves_in G E s hE] at hm
        exact ⟨rfl, rfl, m, hm, h⟩

/-! ## Theorem 1: the envelope value is a lower bound -/

/-- Lower bound. The exact solution inside any set of states, with the outside worth 0, is at most the optimal
value of the full game. -/
theorem VE_le_V (G : Game S) (E : S → Bool) : ∀ s, VE G E s ≤ V G s := by
  apply lower_cert G (VE G E)
  intro s
  rcases VE_cases G E s with h | ⟨_, hg, h⟩ | ⟨_, _, m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl ⟨hg, h⟩)
  · exact Or.inr (Or.inr ⟨m, hm, h⟩)

/-! ## Theorem 2: a larger envelope has a larger value -/

/-- Monotone in the set. If every state of E is in E', then VE G E ≤ VE G E'. -/
theorem VE_mono (G : Game S) (E E' : S → Bool) (hsub : ∀ s, E s = true → E' s = true) :
    ∀ s, VE G E s ≤ VE G E' s := by
  apply lower_cert (G.restrict E') (VE G E)
  intro s
  rcases VE_cases G E s with h | ⟨hE, hg, h⟩ | ⟨hE, _, m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl ⟨by rw [restrict_goal, hsub s hE, hg]; rfl, h⟩)
  · exact Or.inr (Or.inr ⟨m, by rw [restrict_moves_in G E' s (hsub s hE)]; exact hm, h⟩)

/-! ## Theorem 4: the player that reads the table inside the envelope -/

/-- Fallback player. Let σ be a policy of G. Suppose that at every state inside E that is not a goal and has
VE > 0, σ picks a move m with VE s W ≤ the weighted sum of VE over the outcomes of m (a move that attains VE).
Outside E, and where VE = 0, σ plays anything or stops. Then σ wins at least VE from every state. -/
theorem VE_le_Vpi (G : Game S) (E : S → Bool) (σ : Policy G)
    (hσ : ∀ s, E s = true → G.goal s = false → 0 < VE G E s →
      ∃ m, σ.pick s = some m ∧ VE G E s * (tw m : Rat) ≤ wsum (VE G E) m) :
    ∀ s, VE G E s ≤ Vpi G σ s := by
  apply policy_cert G σ (VE G E)
  intro s
  cases hE : E s with
  | false => left; rw [VE_out G E s hE]; exact Rat.le_refl
  | true =>
    cases hg : G.goal s with
    | true => right; left; exact ⟨rfl, VE_le_one G E s⟩
    | false =>
      by_cases h : 0 < VE G E s
      · exact Or.inr (Or.inr (hσ s hE hg h))
      · exact Or.inl (Rat.not_lt.mp h)

/-! ## The escape game -/

/-- The process that follows the policy π and wins when the play is at a state outside E. A state inside E that is
a goal of G has no move, so its value is 0. A state inside E that is not a goal of G continues with the move of π,
and has no move when π stops. -/
def Game.escape (G : Game S) (E : S → Bool) (π : Policy G) : Game S where
  rk := G.rk
  goal s := !E s
  moves s := if (E s && !G.goal s) = true then (π.pick s).toList else []
  wpos s m hm := by
    cases hc : (E s && !G.goal s) <;> simp [hc] at hm
    exact G.wpos s m (π.legal s m hm)
  desc s m hm := by
    cases hc : (E s && !G.goal s) <;> simp [hc] at hm
    exact G.desc s m (π.legal s m hm)

/-- the probability that the play under π from s reaches a state outside E before the game ends -/
def L (G : Game S) (E : S → Bool) (π : Policy G) (s : S) : Rat := V (G.escape E π) s

/-- The equation of L: 1 outside E. Inside E it is 0 at a goal state of G and where π stops, else the weighted
mean of L over the outcomes of the move of π. -/
theorem L_eq (G : Game S) (E : S → Bool) (π : Policy G) (s : S) :
    L G E π s = if E s then (if G.goal s then 0 else
      match π.pick s with
      | none => 0
      | some m => wsum (L G E π) m / (tw m : Rat)) else 1 := by
  show V (G.escape E π) s = _
  rw [V_eq]
  show (if (!E s) = true then (1 : Rat) else
    lmax ((if (E s && !G.goal s) = true then (π.pick s).toList else []).map
      fun m => wsum (V (G.escape E π)) m / (tw m : Rat))) = _
  cases E s with
  | false => rfl
  | true =>
    cases G.goal s with
    | true => rfl
    | false =>
      cases π.pick s with
      | none => rfl
      | some m => rfl

theorem L_out (G : Game S) (E : S → Bool) (π : Policy G) (s : S) (hE : E s = false) : L G E π s = 1 := by
  rw [L_eq, hE]; rfl

theorem L_nonneg (G : Game S) (E : S → Bool) (π : Policy G) (s : S) : 0 ≤ L G E π s := V_nonneg (G.escape E π) s

theorem L_le_one (G : Game S) (E : S → Bool) (π : Policy G) (s : S) : L G E π s ≤ 1 := V_le_one (G.escape E π) s

theorem L_step (G : Game S) (E : S → Bool) (π : Policy G) (s : S) (hE : E s = true) (hg : G.goal s = false)
    (m : List (Nat × S)) (hp : π.pick s = some m) : L G E π s = wsum (L G E π) m / (tw m : Rat) := by
  have h := L_eq G E π s
  rw [hE, hg, hp] at h
  exact h

theorem Vpi_stop (G : Game S) (π : Policy G) (s : S) (hg : G.goal s = false) (hp : π.pick s = none) :
    Vpi G π s = 0 := by
  have h := Vpi_eq G π s
  rw [hg, hp] at h
  exact h

theorem Vpi_step (G : Game S) (π : Policy G) (s : S) (hg : G.goal s = false)
    (m : List (Nat × S)) (hp : π.pick s = some m) : Vpi G π s = wsum (Vpi G π) m / (tw m : Rat) := by
  have h := Vpi_eq G π s
  rw [hg, hp] at h
  exact h

/-! ## Theorem 3: the loss is at most the escape probability -/

/-- Loss bound. For every policy π of G and every state s (inside E or not), the value of π is at most the
envelope value plus the probability that π leaves the envelope. -/
theorem Vpi_le_VE_add_L (G : Game S) (E : S → Bool) (π : Policy G) :
    ∀ s, Vpi G π s ≤ VE G E s + L G E π s := by
  apply G.induct
  intro s ih
  have hV1 : Vpi G π s ≤ 1 := V_le_one (G.follow π) s
  cases hE : E s with
  | false =>
    rw [VE_out G E s hE, L_out G E π s hE, Rat.zero_add]
    exact hV1
  | true =>
    cases hg : G.goal s with
    | true =>
      rw [VE_goal G E s hE hg]
      have h2 := add_le_add' (Rat.le_refl (a := (1 : Rat))) (L_nonneg G E π s)
      rw [Rat.add_zero] at h2
      exact Rat.le_trans hV1 h2
    | false =>
      cases hp : π.pick s with
      | none =>
        rw [Vpi_stop G π s hg hp]
        have h2 := add_le_add' (VE_nonneg G E s) (L_nonneg G E π s)
        rw [Rat.add_zero] at h2
        exact h2
      | some m =>
        have hm : m ∈ G.moves s := π.legal s m hp
        have hW := twR_pos G hm
        rw [Vpi_step G π s hg m hp]
        apply div_le hW
        have h1 := wsum_mono (Vpi G π) (fun t => VE G E t + L G E π t) m (ih m hm)
        rw [wsum_add] at h1
        have h2 := le_mul_of_div_le hW (mean_le_VE G E s hE hg m hm)
        have h3 : wsum (L G E π) m ≤ L G E π s * (tw m : Rat) :=
          le_mul_of_div_le hW (by rw [L_step G E π s hE hg m hp]; exact Rat.le_refl)
        rw [Rat.add_mul]
        exact Rat.le_trans h1 (add_le_add' h2 h3)

/-- the statement of the task: the same bound at a state inside E -/
theorem Vpi_le_VE_add_L_in (G : Game S) (E : S → Bool) (π : Policy G) (s : S) (_hE : E s = true) :
    Vpi G π s ≤ VE G E s + L G E π s := Vpi_le_VE_add_L G E π s

/-- Corollary. If π is optimal (its value is V at every state), then the optimal value of the full game is at
most the envelope value plus the probability that π leaves the envelope. -/
theorem V_le_VE_add_L (G : Game S) (E : S → Bool) (π : Policy G) (hπ : ∀ s, Vpi G π s = V G s) :
    ∀ s, V G s ≤ VE G E s + L G E π s := by
  intro s
  rw [← hπ s]
  exact Vpi_le_VE_add_L G E π s

/-- With an optimal π the envelope value is squeezed: VE ≤ V ≤ VE + L. -/
theorem VE_squeeze (G : Game S) (E : S → Bool) (π : Policy G) (hπ : ∀ s, Vpi G π s = V G s) (s : S) :
    VE G E s ≤ V G s ∧ V G s ≤ VE G E s + L G E π s :=
  ⟨VE_le_V G E s, V_le_VE_add_L G E π hπ s⟩

/-! ## The player that reads the exact table exists -/

/-- The player that reads the table VE: inside E it plays the first legal move m with VE s W ≤ the weighted sum of
VE over the outcomes of m, and it stops when no legal move passes. Outside E it follows the policy τ. -/
def Policy.envelope (G : Game S) (E : S → Bool) (τ : Policy G) : Policy G where
  pick s := if E s = true then
      (G.moves s).find? (fun m => decide (VE G E s * (tw m : Rat) ≤ wsum (VE G E) m))
    else τ.pick s
  legal s m h := by
    cases hE : E s with
    | false =>
      rw [ite_eq_right (by rw [hE]; decide)] at h
      exact τ.legal s m h
    | true =>
      rw [ite_eq_left hE] at h
      exact List.mem_of_find?_eq_some h

/-- The player that reads the table inside the envelope and follows any policy τ outside wins at least VE. -/
theorem VE_le_Vpi_envelope (G : Game S) (E : S → Bool) (τ : Policy G) :
    ∀ s, VE G E s ≤ Vpi G (Policy.envelope G E τ) s := by
  apply VE_le_Vpi
  intro s hE hg hpos
  rcases VE_cases G E s with h | ⟨_, hg', _⟩ | ⟨_, _, m, hm, h⟩
  · exact absurd hpos (Rat.not_lt.mpr h)
  · rw [hg] at hg'; cases hg'
  · cases hf : (G.moves s).find? (fun m => decide (VE G E s * (tw m : Rat) ≤ wsum (VE G E) m)) with
    | none =>
      have h0 := List.find?_eq_none.mp hf m hm
      exact absurd (decide_eq_true h) h0
    | some m' =>
      refine ⟨m', ?_, ?_⟩
      · show (if E s = true then _ else _) = some m'
        rw [ite_eq_left hE]
        exact hf
      · have hp := List.find?_some (p := fun m => decide (VE G E s * (tw m : Rat) ≤ wsum (VE G E) m)) hf
        exact of_decide_eq_true hp

/-- Some policy of G wins at least VE from every state. -/
theorem exists_policy_ge_VE (G : Game S) (E : S → Bool) : ∃ σ : Policy G, ∀ s, VE G E s ≤ Vpi G σ s :=
  ⟨Policy.envelope G E ⟨fun _ => none, fun _ _ h => by cases h⟩, VE_le_Vpi_envelope G E _⟩

/-! ## Theorem 5: tables of natural numbers, rounded down -/

/-- Rounded-down table of the envelope. The stored value q s stands for q s / D. The check at every state: q s = 0,
or s is a goal inside E and q s ≤ D, or s is inside E and q s is at most the floor of the backup of some legal move
over the stored values. A table that is 0 outside E passes at every state outside E. Then q / D ≤ VE. -/
theorem VE_floor (G : Game S) (E : S → Bool) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (E s = true ∧ G.goal s = true ∧ q s ≤ D) ∨
      (E s = true ∧ ∃ m, m ∈ G.moves s ∧ q s ≤ wsumN q m / tw m)) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ VE G E s := by
  apply lower_cert_floor (G.restrict E) q D hD
  intro s
  rcases h s with h | ⟨hE, hg, h⟩ | ⟨hE, m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl ⟨by rw [restrict_goal, hE, hg]; rfl, h⟩)
  · exact Or.inr (Or.inr ⟨m, by rw [restrict_moves_in G E s hE]; exact hm, h⟩)

/-- Theorem 1 for a rounded-down table: the table of the envelope is a lower bound of the optimal value of G. -/
theorem V_floor_envelope (G : Game S) (E : S → Bool) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (E s = true ∧ G.goal s = true ∧ q s ≤ D) ∨
      (E s = true ∧ ∃ m, m ∈ G.moves s ∧ q s ≤ wsumN q m / tw m)) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ V G s :=
  fun s => Rat.le_trans (VE_floor G E q D hD h s) (VE_le_V G E s)

/-- Theorem 2 for a rounded-down table: the table of E is a lower bound of the value of every larger envelope. -/
theorem VE_floor_mono (G : Game S) (E E' : S → Bool) (hsub : ∀ s, E s = true → E' s = true)
    (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (E s = true ∧ G.goal s = true ∧ q s ≤ D) ∨
      (E s = true ∧ ∃ m, m ∈ G.moves s ∧ q s ≤ wsumN q m / tw m)) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ VE G E' s :=
  fun s => Rat.le_trans (VE_floor G E q D hD h s) (VE_mono G E E' hsub s)

/-- Theorem 4 for a rounded-down table. Let σ be a policy of G. The check at every state: q s = 0, or s is a goal
inside E and q s ≤ D, or s is inside E and q s is at most the floor of the backup of the move of σ over the stored
values. Where q s = 0 (outside E for example) σ plays anything. Then σ wins at least q / D. -/
theorem Vpi_floor (G : Game S) (E : S → Bool) (σ : Policy G) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (E s = true ∧ G.goal s = true ∧ q s ≤ D) ∨
      (E s = true ∧ ∃ m, σ.pick s = some m ∧ q s ≤ wsumN q m / tw m)) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ Vpi G σ s := by
  apply lower_cert_floor (G.follow σ) q D hD
  intro s
  rcases h s with h | ⟨_, hg, h⟩ | ⟨_, m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl ⟨hg, h⟩)
  · exact Or.inr (Or.inr ⟨m, by simp [Game.follow, hm], h⟩)

/-- The table of `Vpi_floor` is also a lower bound of the envelope value: q / D ≤ VE ≤ V and q / D ≤ Vpi σ ≤ V. -/
theorem VE_floor_of_policy (G : Game S) (E : S → Bool) (σ : Policy G) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (E s = true ∧ G.goal s = true ∧ q s ≤ D) ∨
      (E s = true ∧ ∃ m, σ.pick s = some m ∧ q s ≤ wsumN q m / tw m)) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ VE G E s := by
  apply VE_floor G E q D hD
  intro s
  rcases h s with h | h | ⟨hE, m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl h)
  · exact Or.inr (Or.inr ⟨hE, m, σ.legal s m hm, h⟩)

/-! ## Theorem 5, loss bound: tables rounded up

A rounded-down table of VE cannot bound the loss from above. The loss bound needs upper tables, in the style of
`upper_cert_ceil`: one for VE and one for the escape probability. -/

/-- Rounded-up table of the envelope value. The check runs only inside E: q s ≥ D at a goal state, and at a state
that is not a goal q s is at least the ceiling of the backup of every legal move. Then VE ≤ q / D. -/
theorem VE_ceil (G : Game S) (E : S → Bool) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h1 : ∀ s, E s = true → G.goal s = true → D ≤ q s)
    (h2 : ∀ s, E s = true → G.goal s = false → ∀ m, m ∈ G.moves s → (wsumN q m + (tw m - 1)) / tw m ≤ q s) :
    ∀ s, VE G E s ≤ (q s : Rat) / (D : Rat) := by
  apply upper_cert_ceil (G.restrict E) q D hD
  · intro s hg
    rw [restrict_goal] at hg
    cases hE : E s <;> cases hg' : G.goal s <;> simp [hE, hg'] at hg
    exact h1 s hE hg'
  · intro s hg m hm
    rw [restrict_goal] at hg
    cases hE : E s with
    | false => rw [restrict_moves_out G E s hE] at hm; cases hm
    | true =>
      rw [restrict_moves_in G E s hE] at hm
      cases hg' : G.goal s with
      | true => simp [hE, hg'] at hg
      | false => exact h2 s hE hg' m hm

/-- Rounded-up table of the escape probability of π. The check: q s ≥ D outside E, and at a state inside E that is
not a goal of G, q s is at least the ceiling of the backup of the move of π. Then L ≤ q / D. -/
theorem L_ceil (G : Game S) (E : S → Bool) (π : Policy G) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h1 : ∀ s, E s = false → D ≤ q s)
    (h2 : ∀ s, E s = true → G.goal s = false → ∀ m, π.pick s = some m → (wsumN q m + (tw m - 1)) / tw m ≤ q s) :
    ∀ s, L G E π s ≤ (q s : Rat) / (D : Rat) := by
  apply upper_cert_ceil (G.escape E π) q D hD
  · intro s hg
    have hg' : (!E s) = true := hg
    exact h1 s (by cases hE : E s <;> simp [hE] at hg' ⊢)
  · intro s hg m hm
    have hg' : (!E s) = false := hg
    have hm' : m ∈ (if (E s && !G.goal s) = true then (π.pick s).toList else []) := hm
    have hE : E s = true := by cases hE : E s <;> simp [hE] at hg' ⊢
    cases hgG : G.goal s with
    | true => simp [hE, hgG] at hm'
    | false =>
      simp [hE, hgG] at hm'
      exact h2 s hE hgG m hm'

/-- Theorem 3 with tables: the value of π is at most the upper table of VE plus the upper table of L. -/
theorem Vpi_le_ceil (G : Game S) (E : S → Bool) (π : Policy G) (qE qL : S → Nat) (D : Nat) (hD : 0 < D)
    (hE1 : ∀ s, E s = true → G.goal s = true → D ≤ qE s)
    (hE2 : ∀ s, E s = true → G.goal s = false → ∀ m, m ∈ G.moves s → (wsumN qE m + (tw m - 1)) / tw m ≤ qE s)
    (hL1 : ∀ s, E s = false → D ≤ qL s)
    (hL2 : ∀ s, E s = true → G.goal s = false → ∀ m, π.pick s = some m →
      (wsumN qL m + (tw m - 1)) / tw m ≤ qL s) :
    ∀ s, Vpi G π s ≤ (qE s : Rat) / (D : Rat) + (qL s : Rat) / (D : Rat) :=
  fun s => Rat.le_trans (Vpi_le_VE_add_L G E π s)
    (add_le_add' (VE_ceil G E qE D hD hE1 hE2 s) (L_ceil G E π qL D hD hL1 hL2 s))

/-- The corollary for an optimal π: V is at most the upper table of VE plus the upper table of L. -/
theorem V_le_ceil (G : Game S) (E : S → Bool) (π : Policy G) (hπ : ∀ s, Vpi G π s = V G s)
    (qE qL : S → Nat) (D : Nat) (hD : 0 < D)
    (hE1 : ∀ s, E s = true → G.goal s = true → D ≤ qE s)
    (hE2 : ∀ s, E s = true → G.goal s = false → ∀ m, m ∈ G.moves s → (wsumN qE m + (tw m - 1)) / tw m ≤ qE s)
    (hL1 : ∀ s, E s = false → D ≤ qL s)
    (hL2 : ∀ s, E s = true → G.goal s = false → ∀ m, π.pick s = some m →
      (wsumN qL m + (tw m - 1)) / tw m ≤ qL s) :
    ∀ s, V G s ≤ (qE s : Rat) / (D : Rat) + (qL s : Rat) / (D : Rat) := by
  intro s
  rw [← hπ s]
  exact Vpi_le_ceil G E π qE qL D hD hE1 hE2 hL1 hL2 s

/-! ## Checks of the definitions: the full envelope, and an optimal policy exists -/

/-- with every state inside the envelope, the envelope value is the optimal value -/
theorem VE_univ (G : Game S) : ∀ s, VE G (fun _ => true) s = V G s := by
  apply V_unique G (VE G (fun _ => true))
  intro s
  rw [VE_eq]
  rfl

/-- with every state inside the envelope, the escape probability is 0 -/
theorem L_univ (G : Game S) (π : Policy G) (s : S) : L G (fun _ => true) π s = 0 := by
  have h : ∀ s, V (G.escape (fun _ => true) π) s ≤ (fun _ => (0 : Rat)) s := by
    apply upper_cert (G.escape (fun _ => true) π) (fun _ => 0)
    · intro _; exact Rat.le_refl
    · intro s hg; cases hg
    · intro s _ m _
      rw [wsum_const, Rat.mul_zero, Rat.zero_mul]
      exact Rat.le_refl
  exact Rat.le_antisymm (h s) (L_nonneg G (fun _ => true) π s)

/-- An optimal policy exists, so the hypothesis of `V_le_VE_add_L` can be met. -/
theorem exists_optimal_policy (G : Game S) : ∃ π : Policy G, ∀ s, Vpi G π s = V G s := by
  obtain ⟨σ, hσ⟩ := exists_policy_ge_VE G (fun _ => true)
  refine ⟨σ, fun s => Rat.le_antisymm (Vpi_le_V G σ s) ?_⟩
  rw [← VE_univ G s]
  exact hσ s

end Cert

#print axioms Cert.VE_eq
#print axioms Cert.L_eq
#print axioms Cert.VE_le_V
#print axioms Cert.VE_mono
#print axioms Cert.Vpi_le_VE_add_L
#print axioms Cert.Vpi_le_VE_add_L_in
#print axioms Cert.V_le_VE_add_L
#print axioms Cert.VE_le_Vpi
#print axioms Cert.VE_le_Vpi_envelope
#print axioms Cert.VE_floor
#print axioms Cert.V_floor_envelope
#print axioms Cert.VE_floor_mono
#print axioms Cert.Vpi_floor
#print axioms Cert.VE_ceil
#print axioms Cert.L_ceil
#print axioms Cert.Vpi_le_ceil
#print axioms Cert.V_le_ceil
#print axioms Cert.VE_univ
#print axioms Cert.L_univ
#print axioms Cert.exists_optimal_policy
