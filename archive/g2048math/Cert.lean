/-! Cert.lean: soundness of table certificates for a finite-horizon decision process with chance.

A game has states, a rank that drops at every step, a goal predicate and, for every state, a finite list of legal
moves. A legal move is a list of outcomes (weight, successor) with a positive total weight. The value `V s` is the
largest probability of reaching a goal state: 1 at a goal state, else the maximum over the legal moves of the
weighted mean of the values of the successors, and 0 when no move is legal.

`V` is built by recursion on a bound of the rank (`valN`, with `V s = valN (rk s) s`). `V_eq` proves that it
satisfies the equation above and `V_unique` proves that this equation has no other solution.

Main theorems.
`lower_cert`: a table f that passes one inequality per state is a lower bound of V.
`upper_cert`: a table g that passes one inequality per state and per legal move is an upper bound of V.
`lower_cert_nat`, `upper_cert_nat`: the same checks in natural numbers with a fixed scale D.
`lower_cert_floor`, `upper_cert_ceil`: a table that is at most the floor (at least the ceiling) of a backup over
its own stored values passes the check.
`lower_cert_nat_fin`, `upper_cert_nat_fin`: the checks for a game given by k move slots, `none` for an illegal move.
`Vpi_le_V`, `policy_cert`: the value of a policy is at most V, and a certificate that uses the move of the policy
bounds the value of the policy from below.
Core Lean only (`Rat` is in core). -/

namespace Cert

variable {S : Type}

/-! ## Outcome lists -/

/-- total weight of a list of outcomes -/
def tw : List (Nat × S) → Nat
  | [] => 0
  | (w, _) :: t => w + tw t

/-- weighted sum of a rational table over a list of outcomes -/
def wsum (v : S → Rat) : List (Nat × S) → Rat
  | [] => 0
  | (w, s) :: t => (w : Rat) * v s + wsum v t

/-- weighted sum of a table of natural numbers over a list of outcomes -/
def wsumN (q : S → Nat) : List (Nat × S) → Nat
  | [] => 0
  | (w, s) :: t => w * q s + wsumN q t

/-- maximum of a list, 0 for the empty list -/
def lmax : List Rat → Rat
  | [] => 0
  | [a] => a
  | a :: b :: t => max a (lmax (b :: t))

/-! ## Small facts on rationals -/

theorem le_div {a b c : Rat} (hc : 0 < c) (h : a * c ≤ b) : a ≤ b / c :=
  Rat.not_lt.mp (fun h' => Rat.not_lt.mpr h ((Rat.div_lt_iff hc).mp h'))

theorem div_le {a b c : Rat} (hc : 0 < c) (h : b ≤ a * c) : b / c ≤ a :=
  Rat.not_lt.mp (fun h' => Rat.not_lt.mpr h ((Rat.lt_div_iff hc).mp h'))

theorem mul_le_of_le_div {a b c : Rat} (hc : 0 < c) (h : a ≤ b / c) : a * c ≤ b :=
  Rat.not_lt.mp (fun h' => Rat.not_lt.mpr h ((Rat.div_lt_iff hc).mpr h'))

theorem le_mul_of_div_le {a b c : Rat} (hc : 0 < c) (h : b / c ≤ a) : b ≤ a * c :=
  Rat.not_lt.mp (fun h' => Rat.not_lt.mpr h ((Rat.lt_div_iff hc).mpr h'))

theorem add_le_add' {a b c d : Rat} (h1 : a ≤ b) (h2 : c ≤ d) : a + c ≤ b + d :=
  Rat.le_trans (Rat.add_le_add_right.mpr h1) (Rat.add_le_add_left.mpr h2)

/-! ## Weighted sums -/

/-- a weighted sum grows with the table -/
theorem wsum_mono (u v : S → Rat) : ∀ (m : List (Nat × S)), (∀ p, p ∈ m → u p.2 ≤ v p.2) → wsum u m ≤ wsum v m
  | [], _ => Rat.le_refl
  | (w, s) :: t, h => by
    have h1 : (w : Rat) * u s ≤ (w : Rat) * v s :=
      Rat.mul_le_mul_of_nonneg_left (h (w, s) (List.mem_cons_self ..)) Rat.natCast_nonneg
    have h2 := wsum_mono u v t (fun p hp => h p (List.mem_cons_of_mem _ hp))
    simp only [wsum]
    exact add_le_add' h1 h2

theorem wsum_congr (u v : S → Rat) : ∀ (m : List (Nat × S)), (∀ p, p ∈ m → u p.2 = v p.2) → wsum u m = wsum v m
  | [], _ => rfl
  | (w, s) :: t, h => by
    simp only [wsum]
    rw [h (w, s) (List.mem_cons_self ..), wsum_congr u v t (fun p hp => h p (List.mem_cons_of_mem _ hp))]

/-- the weighted sum of a constant table -/
theorem wsum_const (c : Rat) : ∀ (m : List (Nat × S)), wsum (fun _ => c) m = (tw m : Rat) * c
  | [] => by simp [wsum, tw]
  | (w, s) :: t => by
    simp only [wsum, tw]
    rw [wsum_const c t, Rat.natCast_add, Rat.add_mul]

/-- the weighted sum of a table of natural numbers, seen as rationals -/
theorem wsum_cast (q : S → Nat) : ∀ (m : List (Nat × S)), wsum (fun s => (q s : Rat)) m = (wsumN q m : Rat)
  | [] => by simp [wsum, wsumN]
  | (w, s) :: t => by
    simp only [wsum, wsumN]
    rw [wsum_cast q t, Rat.natCast_add, Rat.natCast_mul]

/-- a weighted sum commutes with a division by the scale -/
theorem wsum_div (v : S → Rat) (d : Rat) : ∀ (m : List (Nat × S)), wsum (fun s => v s / d) m = wsum v m / d
  | [] => by simp [wsum, Rat.div_def]
  | (w, s) :: t => by
    simp only [wsum]
    rw [wsum_div v d t]
    simp only [Rat.div_def]
    rw [Rat.add_mul, Rat.mul_assoc]

theorem tw_pos_ne_nil : ∀ (m : List (Nat × S)), 0 < tw m → m ≠ []
  | [], h => by simp [tw] at h
  | _ :: _, _ => by simp

/-! ## Maximum of a list -/

theorem le_lmax : ∀ (l : List Rat) (x : Rat), x ∈ l → x ≤ lmax l
  | [], x, h => by simp at h
  | [a], x, h => by
    have e : x = a := by simpa using h
    subst e
    exact Rat.le_refl
  | a :: b :: t, x, h => by
    have ih := le_lmax (b :: t)
    simp only [lmax, Rat.max_def]
    rcases List.mem_cons.mp h with h | h
    · subst h
      split
      · assumption
      · exact Rat.le_refl
    · split
      · exact ih x h
      · rename_i hn
        exact Rat.le_trans (ih x h) (Rat.le_of_lt (Rat.not_le.mp hn))

theorem lmax_le (b : Rat) (hb : 0 ≤ b) : ∀ (l : List Rat), (∀ x, x ∈ l → x ≤ b) → lmax l ≤ b
  | [], _ => hb
  | [a], h => h a (by simp)
  | a :: c :: t, h => by
    have ih := lmax_le b hb (c :: t) (fun x hx => h x (List.mem_cons_of_mem _ hx))
    simp only [lmax, Rat.max_def]
    split
    · exact ih
    · exact h a (List.mem_cons_self ..)

theorem lmax_nonneg : ∀ (l : List Rat), (∀ x, x ∈ l → 0 ≤ x) → 0 ≤ lmax l
  | [], _ => Rat.le_refl
  | [a], h => h a (by simp)
  | a :: c :: t, h => by
    have ih := lmax_nonneg (c :: t) (fun x hx => h x (List.mem_cons_of_mem _ hx))
    simp only [lmax, Rat.max_def]
    split
    · exact ih
    · exact h a (List.mem_cons_self ..)

/-! ## The game and its value -/

/-- A finite-horizon decision process with chance. `moves s` lists the legal moves of `s`. A legal move is its list
of outcomes (weight, successor). Every legal move has a positive total weight and every successor has a lower rank. -/
structure Game (S : Type) where
  rk : S → Nat
  goal : S → Bool
  moves : S → List (List (Nat × S))
  wpos : ∀ s m, m ∈ moves s → 0 < tw m
  desc : ∀ s m, m ∈ moves s → ∀ p, p ∈ m → rk p.2 < rk s

/-- induction over the rank: a property that holds at s when it holds at every successor of s holds everywhere -/
theorem Game.induct (G : Game S) (P : S → Prop)
    (step : ∀ s, (∀ m, m ∈ G.moves s → ∀ p, p ∈ m → P p.2) → P s) : ∀ s, P s := by
  have key : ∀ n s, G.rk s < n → P s := by
    intro n
    induction n with
    | zero => intro s h; omega
    | succ n ih =>
      intro s h
      exact step s (fun m hm p hp => ih p.2 (by have := G.desc s m hm p hp; omega))
  exact fun s => key (G.rk s + 1) s (Nat.lt_succ_self _)

theorem Game.moves_nil_of_rk_zero (G : Game S) (s : S) (h : G.rk s = 0) : G.moves s = [] := by
  cases hm : G.moves s with
  | nil => rfl
  | cons m t =>
    have hmem : m ∈ G.moves s := by rw [hm]; exact List.mem_cons_self ..
    cases m with
    | nil => have := G.wpos s [] hmem; simp [tw] at this
    | cons p r => have := G.desc s (p :: r) hmem p (List.mem_cons_self ..); omega

/-- the value with a bound n on the number of steps left -/
def valN (G : Game S) : Nat → S → Rat
  | 0, s => if G.goal s then 1 else 0
  | n + 1, s => if G.goal s then 1 else lmax ((G.moves s).map fun m => wsum (valN G n) m / (tw m : Rat))

/-- the optimal value: the largest probability of reaching a goal state -/
def V (G : Game S) (s : S) : Rat := valN G (G.rk s) s

theorem valN_step (G : Game S) (n : Nat) (s : S) : valN G (n + 1) s =
    if G.goal s then 1 else lmax ((G.moves s).map fun m => wsum (valN G n) m / (tw m : Rat)) := rfl

theorem valN_succ (G : Game S) : ∀ n s, G.rk s ≤ n → valN G (n + 1) s = valN G n s
  | 0, s, h => by
    have h0 : G.moves s = [] := G.moves_nil_of_rk_zero s (by omega)
    simp [valN, h0, lmax]
  | n + 1, s, h => by
    have ih := valN_succ G n
    have e : (G.moves s).map (fun m => wsum (valN G (n + 1)) m / (tw m : Rat)) =
        (G.moves s).map (fun m => wsum (valN G n) m / (tw m : Rat)) := by
      apply List.map_congr_left
      intro m hm
      rw [wsum_congr (valN G (n + 1)) (valN G n) m
        (fun p hp => ih p.2 (by have := G.desc s m hm p hp; omega))]
    rw [valN_step G (n + 1) s, valN_step G n s, e]

theorem valN_add (G : Game S) : ∀ k n s, G.rk s ≤ n → valN G (n + k) s = valN G n s
  | 0, _, _, _ => rfl
  | k + 1, n, s, h => by
    have h1 : valN G (n + k + 1) s = valN G (n + k) s := valN_succ G (n + k) s (by omega)
    have h2 := valN_add G k n s h
    show valN G (n + k + 1) s = valN G n s
    rw [h1, h2]

/-- a larger bound on the number of steps does not change the value -/
theorem valN_of_le (G : Game S) (n : Nat) (s : S) (h : G.rk s ≤ n) : valN G n s = V G s := by
  have e : n = G.rk s + (n - G.rk s) := by omega
  rw [e]
  exact valN_add G (n - G.rk s) (G.rk s) s (Nat.le_refl _)

/-- The equation of the value: 1 at a goal state, else the maximum over the legal moves of the weighted mean of the
values of the successors, and 0 when no move is legal. -/
theorem V_eq (G : Game S) (s : S) :
    V G s = if G.goal s then 1 else lmax ((G.moves s).map fun m => wsum (V G) m / (tw m : Rat)) := by
  have e : (G.moves s).map (fun m => wsum (valN G (G.rk s)) m / (tw m : Rat)) =
      (G.moves s).map (fun m => wsum (V G) m / (tw m : Rat)) := by
    apply List.map_congr_left
    intro m hm
    rw [wsum_congr (valN G (G.rk s)) (V G) m
      (fun p hp => valN_of_le G (G.rk s) p.2 (Nat.le_of_lt (G.desc s m hm p hp)))]
  have h1 : V G s = valN G (G.rk s + 1) s := (valN_of_le G (G.rk s + 1) s (by omega)).symm
  rw [h1, valN_step, e]

theorem V_goal (G : Game S) (s : S) (h : G.goal s = true) : V G s = 1 := by
  rw [V_eq, h]; rfl

theorem V_not_goal (G : Game S) (s : S) (h : G.goal s = false) :
    V G s = lmax ((G.moves s).map fun m => wsum (V G) m / (tw m : Rat)) := by
  rw [V_eq, h]; rfl

/-- the equation of the value has only one solution -/
theorem V_unique (G : Game S) (U : S → Rat)
    (hU : ∀ s, U s = if G.goal s then 1 else lmax ((G.moves s).map fun m => wsum U m / (tw m : Rat))) :
    ∀ s, U s = V G s := by
  apply G.induct
  intro s ih
  have e : (G.moves s).map (fun m => wsum U m / (tw m : Rat)) =
      (G.moves s).map (fun m => wsum (V G) m / (tw m : Rat)) := by
    apply List.map_congr_left
    intro m hm
    rw [wsum_congr U (V G) m (ih m hm)]
  rw [hU s, V_eq G s, e]

theorem twR_pos (G : Game S) {s : S} {m : List (Nat × S)} (hm : m ∈ G.moves s) : (0 : Rat) < (tw m : Rat) :=
  Rat.natCast_pos.mpr (G.wpos s m hm)

theorem wsum_nonneg (v : S → Rat) (m : List (Nat × S)) (h : ∀ p, p ∈ m → 0 ≤ v p.2) : 0 ≤ wsum v m := by
  have h1 := wsum_mono (fun _ => 0) v m h
  rw [wsum_const, Rat.mul_zero] at h1
  exact h1

/-- the value is not negative -/
theorem V_nonneg (G : Game S) : ∀ s, 0 ≤ V G s := by
  apply G.induct
  intro s ih
  cases hg : G.goal s with
  | true => rw [V_goal G s hg]; decide
  | false =>
    rw [V_not_goal G s hg]
    apply lmax_nonneg
    intro x hx
    obtain ⟨m, hm, rfl⟩ := List.mem_map.mp hx
    apply le_div (twR_pos G hm)
    rw [Rat.zero_mul]
    exact wsum_nonneg (V G) m (ih m hm)

/-- at a state that is not a goal, the value is at least the mean of every legal move -/
theorem mean_le_V (G : Game S) (s : S) (hg : G.goal s = false) (m : List (Nat × S)) (hm : m ∈ G.moves s) :
    wsum (V G) m / (tw m : Rat) ≤ V G s := by
  rw [V_not_goal G s hg]
  exact le_lmax _ _ (List.mem_map.mpr ⟨m, hm, rfl⟩)

/-! ## Theorem 2: the upper certificate -/

/-- Upper certificate. If g is not negative, at least 1 at every goal state, and at every state that is not a goal
g s W is at least the weighted sum of g over the outcomes of every legal move, then V ≤ g. -/
theorem upper_cert (G : Game S) (g : S → Rat)
    (h0 : ∀ s, 0 ≤ g s)
    (h1 : ∀ s, G.goal s = true → 1 ≤ g s)
    (h2 : ∀ s, G.goal s = false → ∀ m, m ∈ G.moves s → wsum g m ≤ g s * (tw m : Rat)) :
    ∀ s, V G s ≤ g s := by
  apply G.induct
  intro s ih
  cases hg : G.goal s with
  | true => rw [V_goal G s hg]; exact h1 s hg
  | false =>
    rw [V_not_goal G s hg]
    apply lmax_le _ (h0 s)
    intro x hx
    obtain ⟨m, hm, rfl⟩ := List.mem_map.mp hx
    apply div_le (twR_pos G hm)
    exact Rat.le_trans (wsum_mono (V G) g m (ih m hm)) (h2 s hg m hm)

/-- the value is at most 1 -/
theorem V_le_one (G : Game S) : ∀ s, V G s ≤ 1 := by
  apply upper_cert G (fun _ => 1)
  · intro _; decide
  · intro _ _; exact Rat.le_refl
  · intro s _ m _
    rw [wsum_const, Rat.mul_one, Rat.one_mul]
    exact Rat.le_refl

/-! ## Theorem 1: the lower certificate -/

/-- Lower certificate. If at every state f s ≤ 0, or s is a goal and f s ≤ 1, or some legal move has
f s W ≤ the weighted sum of f over its outcomes, then f ≤ V. -/
theorem lower_cert (G : Game S) (f : S → Rat)
    (h : ∀ s, f s ≤ 0 ∨ (G.goal s = true ∧ f s ≤ 1) ∨
      ∃ m, m ∈ G.moves s ∧ f s * (tw m : Rat) ≤ wsum f m) :
    ∀ s, f s ≤ V G s := by
  apply G.induct
  intro s ih
  rcases h s with h | ⟨hg, h⟩ | ⟨m, hm, h⟩
  · exact Rat.le_trans h (V_nonneg G s)
  · rw [V_goal G s hg]; exact h
  · have hW := twR_pos G hm
    have hmean : f s ≤ wsum (V G) m / (tw m : Rat) :=
      le_div hW (Rat.le_trans h (wsum_mono f (V G) m (ih m hm)))
    cases hg : G.goal s with
    | false => exact Rat.le_trans hmean (mean_le_V G s hg m hm)
    | true =>
      rw [V_goal G s hg]
      apply Rat.le_trans hmean
      apply div_le hW
      have h1 := wsum_mono (V G) (fun _ => 1) m (fun p _ => V_le_one G p.2)
      rw [wsum_const, Rat.mul_one] at h1
      rw [Rat.one_mul]
      exact h1

/-! ## Theorem 3: the checks in natural numbers -/

theorem cast_div_le_div {a b d : Nat} (hd : 0 < d) (h : a ≤ b) : (a : Rat) / (d : Rat) ≤ (b : Rat) / (d : Rat) := by
  have hd' : (0 : Rat) < (d : Rat) := Rat.natCast_pos.mpr hd
  apply le_div hd'
  rw [Rat.div_mul_cancel (Rat.ne_of_lt hd').symm]
  exact Rat.natCast_le_natCast.mpr h

/-- Lower certificate in natural numbers. The stored value q s stands for q s / D. The check uses only natural
numbers: q s = 0, or s is a goal and q s ≤ D, or some legal move has q s W ≤ the weighted sum of q. -/
theorem lower_cert_nat (G : Game S) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (G.goal s = true ∧ q s ≤ D) ∨
      ∃ m, m ∈ G.moves s ∧ q s * tw m ≤ wsumN q m) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ V G s := by
  have hD' : (0 : Rat) < (D : Rat) := Rat.natCast_pos.mpr hD
  have hDne : (D : Rat) ≠ 0 := (Rat.ne_of_lt hD').symm
  apply lower_cert G (fun s => (q s : Rat) / (D : Rat))
  intro s
  rcases h s with h | ⟨hg, h⟩ | ⟨m, hm, h⟩
  · left
    apply div_le hD'
    rw [h, Rat.zero_mul]
    exact Rat.le_refl
  · right; left
    refine ⟨hg, div_le hD' ?_⟩
    rw [Rat.one_mul]
    exact Rat.natCast_le_natCast.mpr h
  · right; right
    refine ⟨m, hm, ?_⟩
    show (q s : Rat) / (D : Rat) * (tw m : Rat) ≤ wsum (fun s => (q s : Rat) / (D : Rat)) m
    rw [wsum_div, wsum_cast]
    have e : (q s : Rat) / (D : Rat) * (tw m : Rat) = ((q s * tw m : Nat) : Rat) / (D : Rat) := by
      rw [Rat.natCast_mul]
      simp only [Rat.div_def]
      rw [Rat.mul_assoc, Rat.mul_comm (D : Rat)⁻¹, Rat.mul_assoc]
    rw [e]
    exact cast_div_le_div hD h

/-- Rounding down. A table whose value at s is at most the floor of the backup of some legal move, computed from
the stored values of the successors, passes the check of `lower_cert_nat`. -/
theorem lower_cert_floor (G : Game S) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (G.goal s = true ∧ q s ≤ D) ∨
      ∃ m, m ∈ G.moves s ∧ q s ≤ wsumN q m / tw m) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ V G s := by
  apply lower_cert_nat G q D hD
  intro s
  rcases h s with h | h | ⟨m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl h)
  · exact Or.inr (Or.inr ⟨m, hm, (Nat.le_div_iff_mul_le (G.wpos s m hm)).mp h⟩)

/-- Upper certificate in natural numbers. The stored value q s stands for q s / D. The check: q s ≥ D at every goal
state, and at every state that is not a goal q s W ≥ the weighted sum of q for every legal move. -/
theorem upper_cert_nat (G : Game S) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h1 : ∀ s, G.goal s = true → D ≤ q s)
    (h2 : ∀ s, G.goal s = false → ∀ m, m ∈ G.moves s → wsumN q m ≤ q s * tw m) :
    ∀ s, V G s ≤ (q s : Rat) / (D : Rat) := by
  have hD' : (0 : Rat) < (D : Rat) := Rat.natCast_pos.mpr hD
  apply upper_cert G (fun s => (q s : Rat) / (D : Rat))
  · intro s
    apply le_div hD'
    rw [Rat.zero_mul]
    exact Rat.natCast_nonneg
  · intro s hg
    apply le_div hD'
    rw [Rat.one_mul]
    exact Rat.natCast_le_natCast.mpr (h1 s hg)
  · intro s hg m hm
    show wsum (fun s => (q s : Rat) / (D : Rat)) m ≤ (q s : Rat) / (D : Rat) * (tw m : Rat)
    rw [wsum_div, wsum_cast]
    have e : (q s : Rat) / (D : Rat) * (tw m : Rat) = ((q s * tw m : Nat) : Rat) / (D : Rat) := by
      rw [Rat.natCast_mul]
      simp only [Rat.div_def]
      rw [Rat.mul_assoc, Rat.mul_comm (D : Rat)⁻¹, Rat.mul_assoc]
    rw [e]
    exact cast_div_le_div hD (h2 s hg m hm)

/-- Rounding up. A table whose value at s is at least the ceiling of the backup of every legal move, computed from
the stored values of the successors, passes the check of `upper_cert_nat`. -/
theorem upper_cert_ceil (G : Game S) (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h1 : ∀ s, G.goal s = true → D ≤ q s)
    (h2 : ∀ s, G.goal s = false → ∀ m, m ∈ G.moves s → (wsumN q m + (tw m - 1)) / tw m ≤ q s) :
    ∀ s, V G s ≤ (q s : Rat) / (D : Rat) := by
  apply upper_cert_nat G q D hD h1
  intro s hg m hm
  have h := (Nat.div_le_iff_le_mul_add_pred (G.wpos s m hm)).mp (h2 s hg m hm)
  rw [Nat.mul_comm] at h
  omega

/-! ## The same checks for a game given by k move slots (k = 4 in 2048) -/

/-- A game given by k move slots: `move s a = none` when the move a is illegal at s. -/
def Game.ofFin (k : Nat) (rk : S → Nat) (goal : S → Bool) (move : S → Fin k → Option (List (Nat × S)))
    (wpos : ∀ s a m, move s a = some m → 0 < tw m)
    (desc : ∀ s a m, move s a = some m → ∀ p, p ∈ m → rk p.2 < rk s) : Game S where
  rk := rk
  goal := goal
  moves s := (List.finRange k).filterMap (move s)
  wpos s m hm := by
    obtain ⟨a, _, ha⟩ := List.mem_filterMap.mp hm
    exact wpos s a m ha
  desc s m hm := by
    obtain ⟨a, _, ha⟩ := List.mem_filterMap.mp hm
    exact desc s a m ha

theorem Game.mem_ofFin (k : Nat) (rk : S → Nat) (goal : S → Bool) (move : S → Fin k → Option (List (Nat × S)))
    (wpos : ∀ s a m, move s a = some m → 0 < tw m)
    (desc : ∀ s a m, move s a = some m → ∀ p, p ∈ m → rk p.2 < rk s) (s : S) (m : List (Nat × S)) :
    m ∈ (Game.ofFin k rk goal move wpos desc).moves s ↔ ∃ a, move s a = some m := by
  show m ∈ (List.finRange k).filterMap (move s) ↔ _
  rw [List.mem_filterMap]
  exact ⟨fun ⟨a, _, ha⟩ => ⟨a, ha⟩, fun ⟨a, ha⟩ => ⟨a, List.mem_finRange a, ha⟩⟩

/-- the lower check in natural numbers for a game given by move slots -/
theorem lower_cert_nat_fin (k : Nat) (rk : S → Nat) (goal : S → Bool) (move : S → Fin k → Option (List (Nat × S)))
    (wpos : ∀ s a m, move s a = some m → 0 < tw m)
    (desc : ∀ s a m, move s a = some m → ∀ p, p ∈ m → rk p.2 < rk s)
    (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h : ∀ s, q s = 0 ∨ (goal s = true ∧ q s ≤ D) ∨
      ∃ a m, move s a = some m ∧ q s * tw m ≤ wsumN q m) :
    ∀ s, (q s : Rat) / (D : Rat) ≤ V (Game.ofFin k rk goal move wpos desc) s := by
  apply lower_cert_nat _ q D hD
  intro s
  rcases h s with h | h | ⟨a, m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl h)
  · exact Or.inr (Or.inr ⟨m, (Game.mem_ofFin k rk goal move wpos desc s m).mpr ⟨a, hm⟩, h⟩)

/-- the upper check in natural numbers for a game given by move slots -/
theorem upper_cert_nat_fin (k : Nat) (rk : S → Nat) (goal : S → Bool) (move : S → Fin k → Option (List (Nat × S)))
    (wpos : ∀ s a m, move s a = some m → 0 < tw m)
    (desc : ∀ s a m, move s a = some m → ∀ p, p ∈ m → rk p.2 < rk s)
    (q : S → Nat) (D : Nat) (hD : 0 < D)
    (h1 : ∀ s, goal s = true → D ≤ q s)
    (h2 : ∀ s, goal s = false → ∀ a m, move s a = some m → wsumN q m ≤ q s * tw m) :
    ∀ s, V (Game.ofFin k rk goal move wpos desc) s ≤ (q s : Rat) / (D : Rat) := by
  apply upper_cert_nat _ q D hD h1
  intro s hg m hm
  obtain ⟨a, ha⟩ := (Game.mem_ofFin k rk goal move wpos desc s m).mp hm
  exact h2 s hg a m ha

/-! ## Theorem 4: policies -/

/-- A policy picks at most one move per state, and the move it picks is legal. `none` means that the policy stops. -/
structure Policy (G : Game S) where
  pick : S → Option (List (Nat × S))
  legal : ∀ s m, pick s = some m → m ∈ G.moves s

/-- the game in which the only legal move is the move of the policy -/
def Game.follow (G : Game S) (π : Policy G) : Game S where
  rk := G.rk
  goal := G.goal
  moves s := (π.pick s).toList
  wpos s m hm := G.wpos s m (π.legal s m (by simpa using hm))
  desc s m hm := G.desc s m (π.legal s m (by simpa using hm))

/-- the value of following the policy: the probability of reaching a goal state -/
def Vpi (G : Game S) (π : Policy G) (s : S) : Rat := V (G.follow π) s

/-- The equation of the value of a policy: 1 at a goal state, else the weighted mean over the outcomes of the move
of the policy, and 0 when the policy stops. -/
theorem Vpi_eq (G : Game S) (π : Policy G) (s : S) :
    Vpi G π s = if G.goal s then 1 else
      match π.pick s with
      | none => 0
      | some m => wsum (Vpi G π) m / (tw m : Rat) := by
  show V (G.follow π) s = _
  rw [V_eq]
  show (if G.goal s then (1 : Rat) else
    lmax (((π.pick s).toList).map fun m => wsum (V (G.follow π)) m / (tw m : Rat))) = _
  cases π.pick s with
  | none => rfl
  | some m => rfl

/-- the value of a policy is at most the optimal value -/
theorem Vpi_le_V (G : Game S) (π : Policy G) : ∀ s, Vpi G π s ≤ V G s := by
  apply upper_cert (G.follow π) (V G)
  · exact V_nonneg G
  · intro s hg
    rw [V_goal G s hg]
    exact Rat.le_refl
  · intro s hg m hm
    have hm' : m ∈ G.moves s := π.legal s m (by simpa [Game.follow] using hm)
    exact le_mul_of_div_le (twR_pos G hm') (mean_le_V G s hg m hm')

/-- Policy certificate. If at every state f s ≤ 0, or s is a goal and f s ≤ 1, or the move m of the policy has
f s W ≤ the weighted sum of f over the outcomes of m, then f is a lower bound of the value of the policy. -/
theorem policy_cert (G : Game S) (π : Policy G) (f : S → Rat)
    (h : ∀ s, f s ≤ 0 ∨ (G.goal s = true ∧ f s ≤ 1) ∨
      ∃ m, π.pick s = some m ∧ f s * (tw m : Rat) ≤ wsum f m) :
    ∀ s, f s ≤ Vpi G π s := by
  apply lower_cert (G.follow π) f
  intro s
  rcases h s with h | h | ⟨m, hm, h⟩
  · exact Or.inl h
  · exact Or.inr (Or.inl h)
  · exact Or.inr (Or.inr ⟨m, by simp [Game.follow, hm], h⟩)

/-- a policy certificate is also a lower bound of the optimal value -/
theorem policy_cert_V (G : Game S) (π : Policy G) (f : S → Rat)
    (h : ∀ s, f s ≤ 0 ∨ (G.goal s = true ∧ f s ≤ 1) ∨
      ∃ m, π.pick s = some m ∧ f s * (tw m : Rat) ≤ wsum f m) :
    ∀ s, f s ≤ V G s :=
  fun s => Rat.le_trans (policy_cert G π f h s) (Vpi_le_V G π s)

end Cert

#print axioms Cert.V_eq
#print axioms Cert.V_unique
#print axioms Cert.lower_cert
#print axioms Cert.upper_cert
#print axioms Cert.lower_cert_nat
#print axioms Cert.lower_cert_floor
#print axioms Cert.upper_cert_nat
#print axioms Cert.upper_cert_ceil
#print axioms Cert.lower_cert_nat_fin
#print axioms Cert.upper_cert_nat_fin
#print axioms Cert.Vpi_eq
#print axioms Cert.Vpi_le_V
#print axioms Cert.policy_cert
#print axioms Cert.policy_cert_V
