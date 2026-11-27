import Envelope

/-! Splice.lean: what a change of play on a set of states is worth (MATH.md Proposition 136).

Check with `lean -o Cert.olean Cert.lean`, `LEAN_PATH=. lean -o Envelope.olean Envelope.lean`, then
`LEAN_PATH=. lean Splice.lean`.

Setting: the finite acyclic game `Game` of Cert.lean, a base player π (the network) and a changed player σ that
plays like π outside a set E of states (an envelope, a frame, a table). All values are real win probabilities of
the players (`Vpi`), not estimates.

Main theorems.
`gain_step`: the exact gain formula. At a state where σ plays m, the gain of σ over π is the advantage of m judged by
  the values of π, plus the mean gain over the outcomes of m. Unrolled, the gain is the sum of the advantages met
  along the play of σ.
`improve_on`: if on E the move of σ has a nonnegative advantage for the values of π, σ wins at least as often as π
  from every state.
`worsen_on`: if on E every move of σ has a nonpositive advantage, σ wins at most as often as π from every state.
`table_join`: a table T solved inside E with boundary values b at the exits. If b overstates the real win rate of
  π at the exits by at most ε, and at each entry into E the real win rate of π is at most T - ε, then σ wins at
  least T - ε inside E and at least what π wins outside E.
`transfer`, `transfer_nonneg`: if σ = π outside E, the gain at any state is between lo and hi times the probability
  that π reaches E from there, where lo and hi bound the gain on E.
`agree_closed`, `stack_later`: a change made on a later stage (a set closed under play) is judged against the
  values of the base, so its nonnegative advantage carries over on top of any change made on the earlier stage.
Core Lean only. -/

namespace Cert

variable {S : Type}

/-! ## Small facts -/

theorem wsum_sub (u v : S → Rat) : ∀ (m : List (Nat × S)), wsum (fun s => u s - v s) m = wsum u m - wsum v m
  | [] => by simp only [wsum]; grind
  | (w, s) :: t => by
    simp only [wsum]
    rw [wsum_sub u v t]
    grind

theorem wsum_smul (c : Rat) (v : S → Rat) : ∀ (m : List (Nat × S)), wsum (fun s => c * v s) m = c * wsum v m
  | [] => by simp only [wsum]; grind
  | (w, s) :: t => by
    simp only [wsum]
    rw [wsum_smul c v t]
    grind

theorem Vpi_goal (G : Game S) (π : Policy G) (s : S) (hg : G.goal s = true) : Vpi G π s = 1 := by
  have h := Vpi_eq G π s
  rw [hg] at h
  exact h

theorem Vpi_le_one (G : Game S) (π : Policy G) (s : S) : Vpi G π s ≤ 1 := V_le_one (G.follow π) s

theorem Vpi_nonneg (G : Game S) (π : Policy G) (s : S) : 0 ≤ Vpi G π s := V_nonneg (G.follow π) s

/-- the value of a policy times the weight of its move is the weighted sum over the outcomes -/
theorem Vpi_step_mul (G : Game S) (π : Policy G) (s : S) (hg : G.goal s = false)
    (m : List (Nat × S)) (hp : π.pick s = some m) : Vpi G π s * (tw m : Rat) = wsum (Vpi G π) m := by
  have hW := twR_pos G (π.legal s m hp)
  have h := Vpi_step G π s hg m hp
  rw [h]
  exact Rat.div_mul_cancel (Rat.ne_of_gt hW)

/-! ## The exact gain formula -/

/-- Gain formula. At a state that is not a goal where σ plays m, the gain of σ over π is the advantage of m for the
values of π (the mean of Vpi π over the outcomes of m, minus Vpi π s) plus the mean gain over the outcomes of m. -/
theorem gain_step (G : Game S) (π σ : Policy G) (s : S) (hg : G.goal s = false)
    (m : List (Nat × S)) (hp : σ.pick s = some m) :
    Vpi G σ s - Vpi G π s =
      (wsum (Vpi G π) m / (tw m : Rat) - Vpi G π s) +
      wsum (fun t => Vpi G σ t - Vpi G π t) m / (tw m : Rat) := by
  rw [Vpi_step G σ s hg m hp, wsum_sub]
  have hW := twR_pos G (σ.legal s m hp)
  have : (tw m : Rat) ≠ 0 := Rat.ne_of_gt hW
  grind

/-! ## Improvement and loss -/

/-- Policy improvement judged by real values. σ plays like π outside E. On E, at a state that is not a goal, either
π wins nothing there, or σ plays a move whose mean of Vpi π is at least Vpi π s. Then Vpi π ≤ Vpi σ everywhere. -/
theorem improve_on (G : Game S) (π σ : Policy G) (E : S → Bool)
    (hout : ∀ s, E s = false → σ.pick s = π.pick s)
    (hin : ∀ s, E s = true → G.goal s = false →
      Vpi G π s ≤ 0 ∨ ∃ m, σ.pick s = some m ∧ Vpi G π s * (tw m : Rat) ≤ wsum (Vpi G π) m) :
    ∀ s, Vpi G π s ≤ Vpi G σ s := by
  apply policy_cert G σ (Vpi G π)
  intro s
  cases hg : G.goal s with
  | true => exact Or.inr (Or.inl ⟨rfl, Vpi_le_one G π s⟩)
  | false =>
    cases hE : E s with
    | true =>
      rcases hin s hE hg with h | h
      · exact Or.inl h
      · exact Or.inr (Or.inr h)
    | false =>
      cases hp : π.pick s with
      | none => exact Or.inl (by rw [Vpi_stop G π s hg hp]; exact Rat.le_refl)
      | some m =>
        refine Or.inr (Or.inr ⟨m, by rw [hout s hE, hp], ?_⟩)
        rw [Vpi_step_mul G π s hg m hp]
        exact Rat.le_refl

/-- The converse. σ plays like π outside E, and on E every move of σ has a mean of Vpi π at most Vpi π s. Then
Vpi σ ≤ Vpi π everywhere: a table whose moves do not beat the continuation of the real player cannot gain. -/
theorem worsen_on (G : Game S) (π σ : Policy G) (E : S → Bool)
    (hout : ∀ s, E s = false → σ.pick s = π.pick s)
    (hin : ∀ s, E s = true → G.goal s = false →
      ∀ m, σ.pick s = some m → wsum (Vpi G π) m ≤ Vpi G π s * (tw m : Rat)) :
    ∀ s, Vpi G σ s ≤ Vpi G π s := by
  apply upper_cert (G.follow σ) (Vpi G π)
  · exact Vpi_nonneg G π
  · intro s hg
    rw [Vpi_goal G π s hg]
    exact Rat.le_refl
  · intro s hg m hm
    have hp : σ.pick s = some m := by simpa [Game.follow] using hm
    have hg' : G.goal s = false := hg
    cases hE : E s with
    | true => exact hin s hE hg' m hp
    | false =>
      have hp' : π.pick s = some m := by rw [← hout s hE]; exact hp
      rw [Vpi_step_mul G π s hg' m hp']
      exact Rat.le_refl

/-! ## A table joined to the real player -/

/-- Table joined to a player. T is a table on E with a move of σ at each state: at a state of E that is not a goal,
T s ≤ 0 or T s W is at most the weighted sum over the outcomes of σ's move of T (inside E) and b (outside E). At a
goal of E, T s ≤ 1. Outside E, σ plays like π, and the boundary value b is at most the real win rate of π plus ε.
At every entry into E (a successor in E of a state outside E, under the move of π), the real win rate of π is at most
T - ε. Then σ wins at least T - ε on E, and at least what π wins outside E. -/
theorem table_join (G : Game S) (π σ : Policy G) (E : S → Bool) (T b : S → Rat) (ε : Rat) (hε : 0 ≤ ε)
    (hout : ∀ s, E s = false → σ.pick s = π.pick s)
    (hgoal : ∀ s, E s = true → G.goal s = true → T s ≤ 1)
    (htab : ∀ s, E s = true → G.goal s = false →
      T s ≤ 0 ∨ ∃ m, σ.pick s = some m ∧
        T s * (tw m : Rat) ≤ wsum (fun t => if E t then T t else b t) m)
    (hexit : ∀ s, E s = false → b s ≤ Vpi G π s + ε)
    (hentry : ∀ s, E s = false → G.goal s = false → ∀ m, π.pick s = some m →
      ∀ p, p ∈ m → E p.2 = true → Vpi G π p.2 ≤ T p.2 - ε) :
    ∀ s, (if E s then T s - ε else Vpi G π s) ≤ Vpi G σ s := by
  apply policy_cert G σ (fun s => if E s then T s - ε else Vpi G π s)
  intro s
  cases hE : E s with
  | true =>
    simp only [↓reduceIte]
    cases hg : G.goal s with
    | true => exact Or.inr (Or.inl ⟨rfl, by have := hgoal s hE hg; grind⟩)
    | false =>
      rcases htab s hE hg with h | ⟨m, hp, h⟩
      · exact Or.inl (by grind)
      · refine Or.inr (Or.inr ⟨m, hp, ?_⟩)
        have hmono := wsum_mono (fun t => (if E t then T t else b t) - ε)
          (fun s => if E s then T s - ε else Vpi G π s) m (by
            intro p _
            cases hEp : E p.2 with
            | true => simp
            | false =>
              simp only [Bool.false_eq_true, ↓reduceIte]
              have := hexit p.2 hEp
              grind)
        rw [wsum_sub, wsum_const] at hmono
        have hc : (T s - ε) * (tw m : Rat) = T s * (tw m : Rat) - (tw m : Rat) * ε := by grind
        rw [hc]
        grind
  | false =>
    simp only [Bool.false_eq_true, ↓reduceIte]
    cases hg : G.goal s with
    | true => exact Or.inr (Or.inl ⟨rfl, Vpi_le_one G π s⟩)
    | false =>
      cases hp : π.pick s with
      | none => exact Or.inl (by rw [Vpi_stop G π s hg hp]; exact Rat.le_refl)
      | some m =>
        refine Or.inr (Or.inr ⟨m, by rw [hout s hE, hp], ?_⟩)
        rw [Vpi_step_mul G π s hg m hp]
        apply wsum_mono
        intro p hpm
        cases hEp : E p.2 with
        | true => simp only [ite_true]; exact hentry s hE hg m hp p hpm hEp
        | false => simp

/-- The gain of the joined table: nonnegative outside E, and at least T - ε - Vpi π at a state of E. -/
theorem table_join_gain (G : Game S) (π σ : Policy G) (E : S → Bool) (T b : S → Rat) (ε : Rat) (hε : 0 ≤ ε)
    (hout : ∀ s, E s = false → σ.pick s = π.pick s)
    (hgoal : ∀ s, E s = true → G.goal s = true → T s ≤ 1)
    (htab : ∀ s, E s = true → G.goal s = false →
      T s ≤ 0 ∨ ∃ m, σ.pick s = some m ∧
        T s * (tw m : Rat) ≤ wsum (fun t => if E t then T t else b t) m)
    (hexit : ∀ s, E s = false → b s ≤ Vpi G π s + ε)
    (hentry : ∀ s, E s = false → G.goal s = false → ∀ m, π.pick s = some m →
      ∀ p, p ∈ m → E p.2 = true → Vpi G π p.2 ≤ T p.2 - ε) :
    (∀ s, E s = false → Vpi G π s ≤ Vpi G σ s) ∧
    (∀ s, E s = true → T s - ε - Vpi G π s ≤ Vpi G σ s - Vpi G π s) := by
  have h := table_join G π σ E T b ε hε hout hgoal htab hexit hentry
  constructor
  · intro s hE
    have := h s
    simp only [hE] at this
    exact this
  · intro s hE
    have := h s
    simp only [hE, ite_true] at this
    grind

/-! ## Transfer of a gain measured on a pool -/

/-- Transfer. σ plays like π outside E. On E the gain Vpi σ - Vpi π is between lo and hi. Let A s be the probability
that the play of π from s reaches E (the escape probability from the complement of E). Then at every state the gain
is between lo A and hi A. -/
theorem transfer (G : Game S) (π σ : Policy G) (E : S → Bool) (lo hi : Rat)
    (hout : ∀ s, E s = false → σ.pick s = π.pick s)
    (hlo : ∀ s, E s = true → lo ≤ Vpi G σ s - Vpi G π s)
    (hhi : ∀ s, E s = true → Vpi G σ s - Vpi G π s ≤ hi) :
    ∀ s, lo * L G (fun t => !E t) π s ≤ Vpi G σ s - Vpi G π s ∧
         Vpi G σ s - Vpi G π s ≤ hi * L G (fun t => !E t) π s := by
  apply G.induct
  intro s ih
  have hL := L_eq G (fun t => !E t) π s
  cases hE : E s with
  | true =>
    simp only [hE, Bool.not_true] at hL
    rw [hL]
    exact ⟨by have := hlo s hE; grind, by have := hhi s hE; grind⟩
  | false =>
    simp only [hE, Bool.not_false, ite_true] at hL
    cases hg : G.goal s with
    | true =>
      rw [hL, hg, Vpi_goal G σ s hg, Vpi_goal G π s hg]
      exact ⟨by grind, by grind⟩
    | false =>
      simp only [hg] at hL
      cases hp : π.pick s with
      | none =>
        have hs : σ.pick s = none := by rw [hout s hE, hp]
        rw [hp] at hL
        rw [hL, Vpi_stop G σ s hg hs, Vpi_stop G π s hg hp]
        exact ⟨by grind, by grind⟩
      | some m =>
        rw [hp] at hL
        have hs : σ.pick s = some m := by rw [hout s hE, hp]
        have hm : m ∈ G.moves s := π.legal s m hp
        have hW := twR_pos G hm
        have hne : (tw m : Rat) ≠ 0 := Rat.ne_of_gt hW
        have e1 := Vpi_step_mul G σ s hg m hs
        have e2 := Vpi_step_mul G π s hg m hp
        have eL : L G (fun t => !E t) π s * (tw m : Rat) = wsum (L G (fun t => !E t) π) m := by
          rw [hL]; exact Rat.div_mul_cancel hne
        have h1 := wsum_mono (fun t => lo * L G (fun t => !E t) π t) (fun t => Vpi G σ t - Vpi G π t) m
          (fun p hpm => (ih m hm p hpm).1)
        have h2 := wsum_mono (fun t => Vpi G σ t - Vpi G π t) (fun t => hi * L G (fun t => !E t) π t) m
          (fun p hpm => (ih m hm p hpm).2)
        rw [wsum_smul, wsum_sub] at h1 h2
        rw [← e1, ← e2, ← eL] at h1 h2
        constructor
        · have : lo * L G (fun t => !E t) π s * (tw m : Rat) ≤ (Vpi G σ s - Vpi G π s) * (tw m : Rat) := by
            grind
          exact Rat.le_of_mul_le_mul_right this hW
        · have : (Vpi G σ s - Vpi G π s) * (tw m : Rat) ≤ hi * L G (fun t => !E t) π s * (tw m : Rat) := by
            grind
          exact Rat.le_of_mul_le_mul_right this hW

/-- A change that does not lose on E does not lose anywhere, and gains at most hi times the arrival probability. -/
theorem transfer_nonneg (G : Game S) (π σ : Policy G) (E : S → Bool) (hi : Rat)
    (hout : ∀ s, E s = false → σ.pick s = π.pick s)
    (hlo : ∀ s, E s = true → Vpi G π s ≤ Vpi G σ s)
    (hhi : ∀ s, E s = true → Vpi G σ s - Vpi G π s ≤ hi) :
    ∀ s, Vpi G π s ≤ Vpi G σ s ∧ Vpi G σ s - Vpi G π s ≤ hi * L G (fun t => !E t) π s := by
  intro s
  have h := transfer G π σ E 0 hi hout (fun t ht => by have := hlo t ht; grind) hhi s
  exact ⟨by have := h.1; grind, h.2⟩

/-! ## Stacking changes made at different stages -/

/-- Two players that agree on a set F closed under every legal move have the same value on F. -/
theorem agree_closed (G : Game S) (π σ : Policy G) (F : S → Bool)
    (hF : ∀ s, F s = true → ∀ m, m ∈ G.moves s → ∀ p, p ∈ m → F p.2 = true)
    (hag : ∀ s, F s = true → σ.pick s = π.pick s) :
    ∀ s, F s = true → Vpi G σ s = Vpi G π s := by
  apply G.induct
  intro s ih hFs
  rw [Vpi_eq G σ s, Vpi_eq G π s, hag s hFs]
  cases G.goal s with
  | true => rfl
  | false =>
    cases hp : π.pick s with
    | none => rfl
    | some m =>
      have hm := π.legal s m hp
      show wsum (Vpi G σ) m / (tw m : Rat) = wsum (Vpi G π) m / (tw m : Rat)
      rw [wsum_congr (Vpi G σ) (Vpi G π) m (fun p hpm => ih m hm p hpm (hF s hFs m hm p hpm))]

/-- Stacking at two stages. F is a later stage (closed under every legal move). σ1 changes π only on E1, which does
not meet F. σ12 changes σ1 only on E2, inside F. If on E2 the move of σ12 has a nonnegative advantage for the values
of the base π, then the stack σ12 wins at least as often as σ1 from every state. -/
theorem stack_later (G : Game S) (π σ1 σ12 : Policy G) (E1 E2 F : S → Bool)
    (hF : ∀ s, F s = true → ∀ m, m ∈ G.moves s → ∀ p, p ∈ m → F p.2 = true)
    (h1F : ∀ s, F s = true → E1 s = false)
    (h2F : ∀ s, E2 s = true → F s = true)
    (hout1 : ∀ s, E1 s = false → σ1.pick s = π.pick s)
    (hout2 : ∀ s, E2 s = false → σ12.pick s = σ1.pick s)
    (hin2 : ∀ s, E2 s = true → G.goal s = false →
      Vpi G π s ≤ 0 ∨ ∃ m, σ12.pick s = some m ∧ Vpi G π s * (tw m : Rat) ≤ wsum (Vpi G π) m) :
    ∀ s, Vpi G σ1 s ≤ Vpi G σ12 s := by
  have heq := agree_closed G π σ1 F hF (fun s hs => hout1 s (h1F s hs))
  apply improve_on G σ1 σ12 E2 hout2
  intro s hE hg
  rw [heq s (h2F s hE)]
  rcases hin2 s hE hg with h | ⟨m, hp, h⟩
  · exact Or.inl h
  · refine Or.inr ⟨m, hp, ?_⟩
    have hm := σ12.legal s m hp
    rw [wsum_congr (Vpi G σ1) (Vpi G π) m (fun p hpm => heq p.2 (hF s (h2F s hE) m hm p hpm))]
    exact h

/-- Stacking on disjoint sets, both judged against the base. If σ changes π only on E1 or E2, and on both its moves
have a nonnegative advantage for the values of π, then σ wins at least as often as π. -/
theorem stack_base (G : Game S) (π σ : Policy G) (E1 E2 : S → Bool)
    (hout : ∀ s, E1 s = false → E2 s = false → σ.pick s = π.pick s)
    (hin : ∀ s, (E1 s || E2 s) = true → G.goal s = false →
      Vpi G π s ≤ 0 ∨ ∃ m, σ.pick s = some m ∧ Vpi G π s * (tw m : Rat) ≤ wsum (Vpi G π) m) :
    ∀ s, Vpi G π s ≤ Vpi G σ s :=
  improve_on G π σ (fun s => E1 s || E2 s)
    (fun s h => by
      have h1 : E1 s = false := by cases h1 : E1 s <;> simp_all
      have h2 : E2 s = false := by cases h2 : E2 s <;> simp_all
      exact hout s h1 h2) hin

end Cert

#print axioms Cert.gain_step
#print axioms Cert.improve_on
#print axioms Cert.worsen_on
#print axioms Cert.table_join
#print axioms Cert.table_join_gain
#print axioms Cert.transfer
#print axioms Cert.transfer_nonneg
#print axioms Cert.agree_closed
#print axioms Cert.stack_later
#print axioms Cert.stack_base
