/-
Lemma 118 (MATH.md): a game cut at a level.

A cut is a set of boards that a game enters before it can win and never leaves. The boards with a tile sum of S or
more are a cut, because the tile sum never goes down. Player 1 plays before the cut and player 2 from the cut on.
`step1 s` and `step2 s` list the next boards of board s with integer weights (a chance times a common denominator D,
the same D at every board, so a value with n moves left is a chance times D^n). Core Lean only.
-/

/-- the weighted sum of f over a list of next boards -/
def esum {σ : Type} (f : σ → Int) : List (Int × σ) → Int
  | [] => 0
  | (w, t) :: l => w * f t + esum f l

/-- a player alone: the chance to stand on a won board after n moves (won boards stay won) -/
def val {σ : Type} (step : σ → List (Int × σ)) (win : σ → Int) : Nat → σ → Int
  | 0, s => win s
  | n + 1, s => esum (val step win n) (step s)

/-- the composite player: player 1 off the cut, player 2 on it -/
def comp {σ : Type} (step1 step2 : σ → List (Int × σ)) (cut : σ → Bool) (win : σ → Int) : Nat → σ → Int
  | 0, s => win s
  | n + 1, s => esum (comp step1 step2 cut win n) (if cut s = true then step2 s else step1 s)

/-- the first stage alone: player 1 plays until the cut, and a board of the cut pays `pay m s` when m moves are left -/
def stage {σ : Type} (step1 : σ → List (Int × σ)) (cut : σ → Bool) (pay : Nat → σ → Int) : Nat → σ → Int
  | 0, s => if cut s = true then pay 0 s else 0
  | n + 1, s => if cut s = true then pay (n + 1) s else esum (stage step1 cut pay n) (step1 s)

theorem esum_congr {σ : Type} (f g : σ → Int) (l : List (Int × σ)) (h : ∀ p, p ∈ l → f p.2 = g p.2) :
    esum f l = esum g l := by
  induction l with
  | nil => rfl
  | cons p l ih =>
    obtain ⟨w, t⟩ := p
    have h1 : f t = g t := h (w, t) List.mem_cons_self
    have h2 : esum f l = esum g l := ih (fun q hq => h q (List.mem_cons_of_mem _ hq))
    simp only [esum, h1, h2]

theorem esum_linear {σ : Type} (a b : Int) (f g : σ → Int) (l : List (Int × σ)) :
    esum (fun t => a * f t + b * g t) l = a * esum f l + b * esum g l := by
  induction l with
  | nil => simp [esum]
  | cons p l ih =>
    obtain ⟨w, t⟩ := p
    simp only [esum, ih]
    grind

theorem esum_mono {σ : Type} (f g : σ → Int) (l : List (Int × σ)) (hw : ∀ p, p ∈ l → 0 ≤ p.1)
    (h : ∀ p, p ∈ l → f p.2 ≤ g p.2) : esum f l ≤ esum g l := by
  induction l with
  | nil => exact Int.le_refl _
  | cons p l ih =>
    obtain ⟨w, t⟩ := p
    have h0 : 0 ≤ w := hw (w, t) List.mem_cons_self
    have h1 : f t ≤ g t := h (w, t) List.mem_cons_self
    have h2 : esum f l ≤ esum g l :=
      ih (fun q hq => hw q (List.mem_cons_of_mem _ hq)) (fun q hq => h q (List.mem_cons_of_mem _ hq))
    simp only [esum]
    exact Int.add_le_add (Int.mul_le_mul_of_nonneg_left h1 h0) h2

/-- On the cut the composite player is player 2. `closed`: a move of player 2 never leaves the cut. -/
theorem comp_cut {σ : Type} (step1 step2 : σ → List (Int × σ)) (cut : σ → Bool) (win : σ → Int)
    (closed : ∀ s, cut s = true → ∀ p, p ∈ step2 s → cut p.2 = true) :
    ∀ n s, cut s = true → comp step1 step2 cut win n s = val step2 win n s
  | 0, _, _ => rfl
  | n + 1, s, hs => by
    simp only [comp, val, hs, ite_true]
    exact esum_congr _ _ _ (fun p hp => comp_cut step1 step2 cut win closed n p.2 (closed s hs p hp))

/-- The splitting identity. The chance of the composite player is the first stage of player 1 paid, at the board of
arrival, with the chance of player 2 from that board. `hwin`: no won board outside the cut. -/
theorem comp_split {σ : Type} (step1 step2 : σ → List (Int × σ)) (cut : σ → Bool) (win : σ → Int)
    (closed : ∀ s, cut s = true → ∀ p, p ∈ step2 s → cut p.2 = true)
    (hwin : ∀ s, cut s = false → win s = 0) :
    ∀ n s, comp step1 step2 cut win n s = stage step1 cut (val step2 win) n s
  | 0, s => by
    cases hs : cut s with
    | true => simp [comp, stage, val, hs]
    | false => simp [comp, stage, hs, hwin s hs]
  | n + 1, s => by
    cases hs : cut s with
    | true =>
      have h := comp_cut step1 step2 cut win closed (n + 1) s hs
      simp only [stage, hs, ite_true]; exact h
    | false =>
      simp only [comp, stage, hs]
      exact esum_congr _ _ _ (fun p _ => comp_split step1 step2 cut win closed hwin n p.2)

/-- The first stage is linear in what the cut pays. -/
theorem stage_linear {σ : Type} (step1 : σ → List (Int × σ)) (cut : σ → Bool) (a b : Int) (p q : Nat → σ → Int) :
    ∀ n s, stage step1 cut (fun m s => a * p m s + b * q m s) n s
      = a * stage step1 cut p n s + b * stage step1 cut q n s
  | 0, s => by
    cases hs : cut s with
    | true => simp [stage, hs]
    | false => simp [stage, hs]
  | n + 1, s => by
    cases hs : cut s with
    | true => simp [stage, hs]
    | false =>
      simp only [stage, hs]
      rw [esum_congr _ (fun t => a * stage step1 cut p n t + b * stage step1 cut q n t) _
        (fun r _ => stage_linear step1 cut a b p q n r.2)]
      exact esum_linear a b _ _ _

/-- The first stage keeps the order of what the cut pays (weights of player 1 at least 0). -/
theorem stage_mono {σ : Type} (step1 : σ → List (Int × σ)) (cut : σ → Bool) (p q : Nat → σ → Int)
    (hw : ∀ s r, r ∈ step1 s → 0 ≤ r.1) (h : ∀ m s, cut s = true → p m s ≤ q m s) :
    ∀ n s, stage step1 cut p n s ≤ stage step1 cut q n s
  | 0, s => by
    cases hs : cut s with
    | true => simp only [stage, hs, ite_true]; exact h 0 s hs
    | false => simp [stage, hs]
  | n + 1, s => by
    cases hs : cut s with
    | true => simp only [stage, hs, ite_true]; exact h (n + 1) s hs
    | false =>
      simp only [stage, hs]
      exact esum_mono _ _ _ (hw s) (fun r _ => stage_mono step1 cut p q hw h n r.2)

/-- Two second players behind the same first player: the difference of the two composite chances is the first
stage paid with the difference of the two chances at the board of arrival. A comparison of two ways to play the
last part of the road needs games from the boards of arrival only. -/
theorem split_compare {σ : Type} (step1 step2 step2' : σ → List (Int × σ)) (cut : σ → Bool) (win : σ → Int)
    (closed : ∀ s, cut s = true → ∀ p, p ∈ step2 s → cut p.2 = true)
    (closed' : ∀ s, cut s = true → ∀ p, p ∈ step2' s → cut p.2 = true)
    (hwin : ∀ s, cut s = false → win s = 0) (n : Nat) (s : σ) :
    comp step1 step2 cut win n s - comp step1 step2' cut win n s
      = stage step1 cut (fun m s => 1 * val step2 win m s + (-1) * val step2' win m s) n s := by
  rw [comp_split step1 step2 cut win closed hwin, comp_split step1 step2' cut win closed' hwin, stage_linear]
  omega

/-- A second player that is at least as good at every board of the cut gives a composite player that is at least
as good from every board. The first stage does not have to be played again to know it. -/
theorem split_improve {σ : Type} (step1 step2 step2' : σ → List (Int × σ)) (cut : σ → Bool) (win : σ → Int)
    (closed : ∀ s, cut s = true → ∀ p, p ∈ step2 s → cut p.2 = true)
    (closed' : ∀ s, cut s = true → ∀ p, p ∈ step2' s → cut p.2 = true)
    (hwin : ∀ s, cut s = false → win s = 0) (hw : ∀ s r, r ∈ step1 s → 0 ≤ r.1)
    (h : ∀ m s, cut s = true → val step2 win m s ≤ val step2' win m s) (n : Nat) (s : σ) :
    comp step1 step2 cut win n s ≤ comp step1 step2' cut win n s := by
  rw [comp_split step1 step2 cut win closed hwin, comp_split step1 step2' cut win closed' hwin]
  exact stage_mono step1 cut _ _ hw h n s

/-- The ceiling of a first player. `one m s` is the pay "arrived" (the scale D^m). If no second player wins more
than num / den from any board of the cut, the composite player wins at most num / den times the chance to arrive. -/
theorem split_ceiling {σ : Type} (step1 step2 : σ → List (Int × σ)) (cut : σ → Bool) (win : σ → Int)
    (one : Nat → σ → Int) (num den : Int)
    (closed : ∀ s, cut s = true → ∀ p, p ∈ step2 s → cut p.2 = true)
    (hwin : ∀ s, cut s = false → win s = 0) (hw : ∀ s r, r ∈ step1 s → 0 ≤ r.1)
    (h : ∀ m s, cut s = true → den * val step2 win m s ≤ num * one m s) (n : Nat) (s : σ) :
    den * comp step1 step2 cut win n s ≤ num * stage step1 cut one n s := by
  rw [comp_split step1 step2 cut win closed hwin]
  have h1 := stage_linear step1 cut den 0 (val step2 win) (val step2 win) n s
  have h2 := stage_linear step1 cut num 0 one one n s
  have h3 := stage_mono step1 cut (fun m s => den * val step2 win m s + 0 * val step2 win m s)
    (fun m s => num * one m s + 0 * one m s) hw (fun m s hs => by have := h m s hs; simp only [Int.zero_mul, Int.add_zero]; exact this) n s
  rw [h1, h2] at h3
  simp only [Int.zero_mul, Int.add_zero] at h3
  exact h3

/-
Lemma 119 (MATH.md): how to share a budget of games between two levels.
Level k has a variance term x_k^2 / n_k (n_k games) and a cost y_k^2 per game. For any numbers of games n1, n2 the
product (variance) x (cost), with the denominators cleared, is the bound n1 n2 (x1 y1 + x2 y2)^2 plus a square.
The square is zero exactly when x1 y2 n2 = x2 y1 n1, that is n1 / n2 = (x1 / y1) / (x2 / y2).
-/
theorem alloc_two (x1 x2 y1 y2 n1 n2 : Int) :
    (x1 * x1 * n2 + x2 * x2 * n1) * (y1 * y1 * n1 + y2 * y2 * n2)
      = n1 * n2 * ((x1 * y1 + x2 * y2) * (x1 * y1 + x2 * y2))
        + (x1 * y2 * n2 - x2 * y1 * n1) * (x1 * y2 * n2 - x2 * y1 * n1) := by
  grind

/-- So no split of the games does better than the bound. -/
theorem alloc_bound (x1 x2 y1 y2 n1 n2 : Int) :
    n1 * n2 * ((x1 * y1 + x2 * y2) * (x1 * y1 + x2 * y2))
      ≤ (x1 * x1 * n2 + x2 * x2 * n1) * (y1 * y1 * n1 + y2 * y2 * n2) := by
  have h := alloc_two x1 x2 y1 y2 n1 n2
  have hs : ∀ z : Int, 0 ≤ z * z := fun z => by
    rcases Int.le_total 0 z with hz | hz
    · exact Int.mul_nonneg hz hz
    · have := Int.mul_nonneg (Int.neg_nonneg_of_nonpos hz) (Int.neg_nonneg_of_nonpos hz)
      rw [Int.neg_mul_neg] at this; exact this
  have h0 := hs (x1 * y2 * n2 - x2 * y1 * n1)
  omega

/-- The split n1 = x1 y2, n2 = x2 y1 reaches the bound. -/
theorem alloc_opt (x1 x2 y1 y2 : Int) :
    (x1 * x1 * (x2 * y1) + x2 * x2 * (x1 * y2)) * (y1 * y1 * (x1 * y2) + y2 * y2 * (x2 * y1))
      = (x1 * y2) * (x2 * y1) * ((x1 * y1 + x2 * y2) * (x1 * y1 + x2 * y2)) := by
  grind
