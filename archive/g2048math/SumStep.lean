/-!
# A level step keyed on the tile sum cannot change a move of a fixed-depth search unless a branch ends early

In 2048 a move does not change the tile sum: merges keep it. The spawn after the move adds 2 or 4 with a law that
does not depend on the board. So at a fixed depth every move of a decision reaches leaves whose tile sums have the
same distribution. A leaf offset `f` that depends only on the tile sum then adds the same amount to the value of
every move, and the search picks the same move.

The model. `moves s` lists the legal moves of `s`, `aft s a` is the afterstate, and `E x v` is the expected value of
`v` over the spawns from afterstate `x`. Values live in any type `α` with an addition `add` and a maximum `mx`;
only the laws below are used.

* `E` is additive (`hlin`), which holds for an expectation.
* The spawn law depends only on the sum (`hspawn`): `E x (h ∘ σ)` is `K h (σ' x)` for one operator `K`.
* A move keeps the sum (`hsig`).
* `mx` commutes with adding a constant (`hmx`).
* No board in play is dead (`halive`). This is where a death inside the horizon breaks the result: a dead node is
  worth `dead` and does not receive the offset.

* `shift`: the depth-`k` value with leaves `g + f ∘ σ` is the value with leaves `g` plus `H k f (σ s)`.
* `qshift`: every move's value is shifted by the same `H k f (σ s)`, so the order of the moves is unchanged.
* `depth_matters`: two moves searched to different depths are shifted by `H k` and `H k'`, which differ in general.
  So a depth that depends on the move (more plies on emptier boards, probability pruning) lets the step change a
  move.

A step keyed on the largest tile is not of this form: a merge that creates the tile changes it for one move only.
-/

namespace SumStep

def best {A α : Type} (mx : α → α → α) (dead : α) : List A → (A → α) → α
  | [], _ => dead
  | [a], u => u a
  | a :: b :: r, u => mx (u a) (best mx dead (b :: r) u)

theorem best_shift {A α : Type} (add : α → α → α) (mx : α → α → α) (dead : α)
    (hmx : ∀ x y c, mx (add x c) (add y c) = add (mx x y) c) (u : A → α) (c : α) :
    ∀ l : List A, l ≠ [] → best mx dead l (fun a => add (u a) c) = add (best mx dead l u) c
  | [], h => absurd rfl h
  | [_], _ => rfl
  | a :: b :: r, _ => by
      have ih := best_shift add mx dead hmx u c (b :: r) (List.cons_ne_nil b r)
      simp only [best]
      rw [ih, hmx]

/-- The value of a depth-`k` expectimax with leaf values `g`. -/
def V {S S' A α : Type} (mx : α → α → α) (dead : α) (moves : S → List A) (aft : S → A → S')
    (E : S' → (S → α) → α) : Nat → (S → α) → S → α
  | 0, g, s => g s
  | k + 1, g, s => best mx dead (moves s) (fun a => E (aft s a) (V mx dead moves aft E k g))

/-- The shift after `k` plies: the offset pushed through `k` spawn laws. -/
def H {α : Type} (K : (Nat → α) → Nat → α) : Nat → (Nat → α) → Nat → α
  | 0, f, n => f n
  | k + 1, f, n => K (H K k f) n

theorem shift {S S' A α : Type} (add : α → α → α) (mx : α → α → α) (dead : α)
    (moves : S → List A) (aft : S → A → S') (E : S' → (S → α) → α)
    (σ : S → Nat) (σ' : S' → Nat) (K : (Nat → α) → Nat → α)
    (hlin : ∀ x (v w : S → α), E x (fun y => add (v y) (w y)) = add (E x v) (E x w))
    (hspawn : ∀ x (h : Nat → α), E x (fun y => h (σ y)) = K h (σ' x))
    (hsig : ∀ s a, σ' (aft s a) = σ s)
    (hmx : ∀ x y c, mx (add x c) (add y c) = add (mx x y) c)
    (halive : ∀ s, moves s ≠ []) (g : S → α) (f : Nat → α) :
    ∀ k s, V mx dead moves aft E k (fun y => add (g y) (f (σ y))) s
      = add (V mx dead moves aft E k g s) (H K k f (σ s)) := by
  intro k
  induction k with
  | zero => intro s; rfl
  | succ k ih =>
      intro s
      have hfun : V mx dead moves aft E k (fun y => add (g y) (f (σ y)))
          = fun y => add (V mx dead moves aft E k g y) (H K k f (σ y)) := funext ih
      have hq : (fun a => E (aft s a) (V mx dead moves aft E k (fun y => add (g y) (f (σ y)))))
          = fun a => add (E (aft s a) (V mx dead moves aft E k g)) (H K (k + 1) f (σ s)) := by
        funext a
        rw [hfun, hlin, hspawn, hsig]
        rfl
      show best mx dead (moves s) (fun a => E (aft s a) (V mx dead moves aft E k (fun y => add (g y) (f (σ y)))))
        = add (best mx dead (moves s) (fun a => E (aft s a) (V mx dead moves aft E k g))) (H K (k + 1) f (σ s))
      rw [hq]
      exact best_shift add mx dead hmx _ _ (moves s) (halive s)

/-- Every move of a decision is shifted by the same amount, whatever the move. -/
theorem qshift {S S' A α : Type} (add : α → α → α) (mx : α → α → α) (dead : α)
    (moves : S → List A) (aft : S → A → S') (E : S' → (S → α) → α)
    (σ : S → Nat) (σ' : S' → Nat) (K : (Nat → α) → Nat → α)
    (hlin : ∀ x (v w : S → α), E x (fun y => add (v y) (w y)) = add (E x v) (E x w))
    (hspawn : ∀ x (h : Nat → α), E x (fun y => h (σ y)) = K h (σ' x))
    (hsig : ∀ s a, σ' (aft s a) = σ s)
    (hmx : ∀ x y c, mx (add x c) (add y c) = add (mx x y) c)
    (halive : ∀ s, moves s ≠ []) (g : S → α) (f : Nat → α) (k : Nat) (s : S) (a : A) :
    E (aft s a) (V mx dead moves aft E k (fun y => add (g y) (f (σ y))))
      = add (E (aft s a) (V mx dead moves aft E k g)) (H K (k + 1) f (σ s)) := by
  have hfun : V mx dead moves aft E k (fun y => add (g y) (f (σ y)))
      = fun y => add (V mx dead moves aft E k g y) (H K k f (σ y)) :=
    funext (shift add mx dead moves aft E σ σ' K hlin hspawn hsig hmx halive g f k)
  rw [hfun, hlin, hspawn, hsig]
  rfl

/-- With a depth that differs by move, the shifts are `H` at two depths, and they differ. A witness in the integers:
    a step of `d` at sum `N + 2` and a spawn law that adds 2. At sum `N` one more ply sees the whole step. -/
theorem depth_matters (d N : Int) :
    let f : Nat → Int := fun n => if (n : Int) ≥ N + 2 then d else 0
    let K : (Nat → Int) → Nat → Int := fun h n => h (n + 2)
    ∀ n : Nat, (n : Int) = N → H K 1 f n - H K 0 f n = d := by
  intro f K n hn
  simp only [H, K, f]
  have h1 : ((n + 2 : Nat) : Int) ≥ N + 2 := by omega
  have h2 : ¬ ((n : Nat) : Int) ≥ N + 2 := by omega
  simp only [h1, h2, ite_true, ite_false]
  omega

end SumStep
