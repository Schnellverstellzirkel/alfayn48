/-! Counting facts used by the solver and the search (MATH.md Lemmas 41 to 46). Core Lean only. -/

/-- Empty cells: a move never lowers the count, a spawn lowers it by one. So after `n` turns at most `n` are gone. -/
theorem death_horizon (e : Nat → Nat) (h : ∀ k, e k ≤ e (k + 1) + 1) : ∀ n, e 0 ≤ e n + n := by
  intro n
  induction n with
  | zero => omega
  | succ n ih => have := h n; omega

/-- A board that is full after `n` turns had at most `n` empty cells. -/
theorem death_needs (e : Nat → Nat) (h : ∀ k, e k ≤ e (k + 1) + 1) (n : Nat) (hn : e n = 0) : e 0 ≤ n := by
  have := death_horizon e h n; omega

/-- The sum of the tiles: a move keeps it, a spawn adds 2 or 4. -/
theorem rung_len (s : Nat → Nat) (h : ∀ k, s (k + 1) = s k + 2 ∨ s (k + 1) = s k + 4) :
    ∀ n, s 0 + 2 * n ≤ s n ∧ s n ≤ s 0 + 4 * n := by
  intro n
  induction n with
  | zero => omega
  | succ n ih => rcases h n with h1 | h1 <;> omega

/-- with `f` fours among `n` spawns the sum is exact -/
theorem rung_exact (s f : Nat → Nat)
    (h : ∀ k, (s (k + 1) = s k + 2 ∧ f (k + 1) = f k) ∨ (s (k + 1) = s k + 4 ∧ f (k + 1) = f k + 1)) (h0 : f 0 = 0) :
    ∀ n, s n = s 0 + 2 * n + 2 * f n := by
  intro n
  induction n with
  | zero => omega
  | succ n ih => rcases h n with h1 | h1 <;> omega

/-- Rounding drift: each layer of the solve adds at most `d` to the error. -/
theorem drift (err : Nat → Int) (d : Int) (h : ∀ k, err (k + 1) ≤ err k + d) : ∀ n, err n ≤ err 0 + n * d := by
  intro n
  induction n with
  | zero => simp
  | succ n ih =>
    have := h n
    have e : ((n + 1 : Nat) : Int) * d = n * d + d := by
      rw [Int.natCast_succ, Int.add_mul, Int.one_mul]
    omega

/-- Chance node with one error bound per child: (weight, value a, value b, bound). -/
def sA : List (Nat × Int × Int × Int) → Int
  | [] => 0
  | (w, a, _, _) :: t => w * a + sA t
def sB : List (Nat × Int × Int × Int) → Int
  | [] => 0
  | (w, _, b, _) :: t => w * b + sB t
def sE : List (Nat × Int × Int × Int) → Int
  | [] => 0
  | (w, _, _, e) :: t => w * e + sE t

theorem wsum_item : ∀ l : List (Nat × Int × Int × Int),
    (∀ x ∈ l, x.2.1 - x.2.2.1 ≤ x.2.2.2 ∧ x.2.2.1 - x.2.1 ≤ x.2.2.2) →
    sA l - sB l ≤ sE l ∧ sB l - sA l ≤ sE l
  | [], _ => by simp [sA, sB, sE]
  | (w, a, b, e) :: t, h => by
    have hx := h (w, a, b, e) (by simp)
    have ih := wsum_item t (fun x hx => h x (List.mem_cons_of_mem _ hx))
    have w0 : (0 : Int) ≤ w := Int.natCast_nonneg w
    have h1 := Int.mul_le_mul_of_nonneg_left hx.1 w0
    have h2 := Int.mul_le_mul_of_nonneg_left hx.2 w0
    rw [Int.mul_sub] at h1 h2
    simp only [sA, sB, sE]
    simp only at h1 h2
    omega

#print axioms death_needs
#print axioms rung_exact
#print axioms drift
#print axioms wsum_item
