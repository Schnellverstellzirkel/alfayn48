/-!
# Conditional changes of a policy are safe when they help one step ahead under the base policy

The setting is a finite-horizon game with a rank that strictly increases along every transition (in 2048 the tile
sum). `E s a f` is the value of playing `a` in `s` when the states after it are worth `f`. It may only look at
states of higher rank, and it is monotone there. This is true of an expectation over spawns with nonnegative
probabilities. Values live in any type with a transitive order, so no real numbers are needed.

* `improve`: if `V ≤ E (π') V` at every state, then `V ≤ V'`, where `V'` is the value of `π'`.
* `conditional`: take `V` = the value of a base policy `π`. Change `π` only on a class `C` of states where the
  new move is at least as good as `π`'s move when `π` is followed afterwards (`Q^π(s, alt s) ≥ V^π(s)`). The value
  then does not fall at any state.
* `stack`: two such changes against the same base can be applied together, so stacking cannot lower the value.
* `estimate_enough` (values in `Int`): an estimate of the advantage is enough if on `C` it is at least its error
  bound.

The same rule with the optimal values `Q*` in place of `Q^π` is not safe (MATH.md Lemma 149 has a tunnel
counterexample).
-/

namespace Cond

theorem improve {S A α : Type} (le : α → α → Prop) (le_trans : ∀ {a b c : α}, le a b → le b c → le a c)
    (rank : S → Nat) (N : Nat) (hN : ∀ s, rank s ≤ N) (E : S → A → (S → α) → α)
    (mono : ∀ s a (f g : S → α), (∀ s', rank s < rank s' → le (f s') (g s')) → le (E s a f) (E s a g))
    (π' : S → A) (V V' : S → α) (hV' : ∀ s, V' s = E s (π' s) V')
    (hstep : ∀ s, le (V s) (E s (π' s) V)) : ∀ s, le (V s) (V' s) := by
  have step : ∀ s, (∀ s', rank s < rank s' → le (V s') (V' s')) → le (V s) (V' s) := by
    intro s h
    have h1 := mono s (π' s) V V' h
    rw [← hV' s] at h1
    exact le_trans (hstep s) h1
  have key : ∀ k s, N - rank s ≤ k → le (V s) (V' s) := by
    intro k
    induction k with
    | zero => intro s hs; apply step; intro s' hlt; have := hN s'; exfalso; omega
    | succ k ih => intro s hs; apply step; intro s' hlt; apply ih; have := hN s'; omega
  intro s; exact key _ s (Nat.le_refl _)

/-- Change the base policy `π` to `alt` on the class `C` only. If on `C` the new move is at least as good as `π`'s
when `π` is played afterwards, the new policy is worth at least `V^π` at every state. -/
theorem conditional {S A α : Type} (le : α → α → Prop) (le_refl : ∀ a, le a a)
    (le_trans : ∀ {a b c : α}, le a b → le b c → le a c)
    (rank : S → Nat) (N : Nat) (hN : ∀ s, rank s ≤ N) (E : S → A → (S → α) → α)
    (mono : ∀ s a (f g : S → α), (∀ s', rank s < rank s' → le (f s') (g s')) → le (E s a f) (E s a g))
    (π alt : S → A) (C : S → Prop) [DecidablePred C] (V V' : S → α) (hV : ∀ s, V s = E s (π s) V)
    (hC : ∀ s, C s → le (V s) (E s (alt s) V))
    (hV' : ∀ s, V' s = E s (if C s then alt s else π s) V') : ∀ s, le (V s) (V' s) := by
  apply improve le le_trans rank N hN E mono (fun s => if C s then alt s else π s) V V' hV'
  intro s
  by_cases h : C s
  · simp only [h, ite_true]; exact hC s h
  · simp only [h, ite_false]; rw [← hV s]; exact le_refl _

/-- Two conditional changes, each safe against the same base `π`, applied together (the first wins where both
classes hold) are still safe. -/
theorem stack {S A α : Type} (le : α → α → Prop) (le_refl : ∀ a, le a a)
    (le_trans : ∀ {a b c : α}, le a b → le b c → le a c)
    (rank : S → Nat) (N : Nat) (hN : ∀ s, rank s ≤ N) (E : S → A → (S → α) → α)
    (mono : ∀ s a (f g : S → α), (∀ s', rank s < rank s' → le (f s') (g s')) → le (E s a f) (E s a g))
    (π alt1 alt2 : S → A) (C1 C2 : S → Prop) [DecidablePred C1] [DecidablePred C2] (V V' : S → α)
    (hV : ∀ s, V s = E s (π s) V)
    (h1 : ∀ s, C1 s → le (V s) (E s (alt1 s) V)) (h2 : ∀ s, C2 s → le (V s) (E s (alt2 s) V))
    (hV' : ∀ s, V' s = E s (if C1 s then alt1 s else if C2 s then alt2 s else π s) V') :
    ∀ s, le (V s) (V' s) := by
  apply improve le le_trans rank N hN E mono (fun s => if C1 s then alt1 s else if C2 s then alt2 s else π s) V V' hV'
  intro s
  by_cases c1 : C1 s
  · simp only [c1, ite_true]; exact h1 s c1
  · by_cases c2 : C2 s
    · simp only [c1, c2, ite_true, ite_false]; exact h2 s c2
    · simp only [c1, c2, ite_false]; rw [← hV s]; exact le_refl _

/-- An estimate `ahat` of the advantage `a = Q^π(s, alt s) - V^π(s)` with error at most `e` proves `a ≥ 0` when
`ahat ≥ e`. -/
theorem estimate_enough (a ahat e : Int) (herr : ahat - a ≤ e) (hm : e ≤ ahat) : 0 ≤ a := by omega

/-- The integer form used in practice: on the class, the estimated advantage is at least its error bound. -/
theorem conditional_estimate {S A : Type} (rank : S → Nat) (N : Nat) (hN : ∀ s, rank s ≤ N)
    (E : S → A → (S → Int) → Int)
    (mono : ∀ s a (f g : S → Int), (∀ s', rank s < rank s' → f s' ≤ g s') → E s a f ≤ E s a g)
    (π alt : S → A) (C : S → Prop) [DecidablePred C] (V V' : S → Int) (hV : ∀ s, V s = E s (π s) V)
    (ahat e : S → Int) (herr : ∀ s, C s → ahat s - (E s (alt s) V - V s) ≤ e s) (hm : ∀ s, C s → e s ≤ ahat s)
    (hV' : ∀ s, V' s = E s (if C s then alt s else π s) V') : ∀ s, V s ≤ V' s :=
  conditional (· ≤ ·) (fun a => Int.le_refl a) (fun h1 h2 => Int.le_trans h1 h2) rank N hN E mono π alt C V V' hV
    (fun s hs => by have := estimate_enough _ _ _ (herr s hs) (hm s hs); omega) hV'

end Cond

